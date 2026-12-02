// Playable demo layer (staging plan step D/E): the REAL simulation (sim/bridge.js) drives the HD-2D island and an
// editorial UI (Art Bible §19). Every number, pose, portrait expression and chronicle line shown here comes from sim
// state; the only invented things are presentation choices (which 18 villagers are on screen, which cast sprite a
// person wears) and they are labelled as such in docs/VIEW_BRIDGE.md.
import { SIM_SPEEDS } from '../sim/bridge.js';

const SEASON_NAMES = ['spring', 'summer', 'autumn', 'winter'];
const MONTHS = ['Thaw', 'Seedtime', 'Bloom', 'Highsun', 'Longday', 'Haying', 'Harvest', 'Gleaning', 'Leaffall', 'Frost', 'Deepwinter', 'Lastsnow'];
// a person's weekly verb -> what their villager does on screen (sprite state) and whether they are out walking
const POSE = { socialize: 'socializing', quarrel: 'arguing', spend: 'eating', help: 'carrying', work: 'carrying', play: 'celebrating', chore: 'carrying' };
const OUT = new Set(['work', 'spend', 'socialize', 'help', 'quarrel', 'play', 'chore']);
const VERB_TEXT = { work: 'working the fields', thrift: 'saving every coin', rest: 'resting at home', loaf: 'idling about',
  socialize: 'out with neighbours', help: 'helping a neighbour', spend: 'spending at the market', pray: 'at prayer',
  study: 'studying', quarrel: 'picking a quarrel', play: 'playing', learn: 'learning a trade', chore: 'doing chores' };
const $ = (id) => document.getElementById(id);
const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]);
const dateOf = (tick) => {
  const year = Math.floor(tick / 8064), month = Math.floor((tick % 8064) / 672), day = Math.floor((tick % 672) / 24);
  return `Y${year + 1} ${MONTHS[month]} ${day + 1}`;
};

/** expression from real state (mood 0-255, hunger 0-100, this week's verb) -> one of the portrait sheet's 8 */
export function expressionOf(p) {
  if (!p.alive && p.alive !== undefined) return 'grieving';
  if (p.hunger >= 50) return 'grieving';
  if (p.hunger >= 20) return 'worried';
  if (p.verb === 'quarrel') return 'angry';
  if (p.verb === 'study') return 'curious';
  if (p.mood < 50) return 'tired';
  if (p.mood > 170) return 'content';
  if (p.verb === 'work' && p.mood > 120) return 'confident';
  return 'neutral';
}

export class Demo {
  constructor({ bridge, world, manifest, packed, setSeason, setTime, onSelect }) {
    Object.assign(this, { bridge, world, manifest, packed, setSeason, setTime, onSelect });
    this.slots = [];                       // on-screen villagers -> sim person ids
    this.focusId = null; this.lastSeason = -1; this.lastYear = -1; this.card = null; this.names = new Map();
    this.assets = new Map(manifest.assets.map((a) => [a.id, a]));
    this.cast = [...new Set(manifest.assets.filter((a) => a.category === 'portrait').map((a) => a.id.split('_').slice(0, 4).join('_')))];
  }

  async init() {
    this.sheets = Object.fromEntries(await Promise.all(['ui.png', 'portraits.png'].map((f) => new Promise((res, rej) => {
      const im = new Image(); im.onload = () => res([f, im]); im.onerror = rej; im.src = this.packed + f;
    }))));
    this.frame($('demoTown'), 'world-overlay'); this.frame($('demoLife'), 'life-ledger');
    this.frame($('demoChron'), 'causal-chronicle'); this.frame($('demoCard'), 'decision-card');
    document.querySelectorAll('#demoSpeed button').forEach((b) => b.addEventListener('click', () => this.speed(b.dataset.v)));
    $('demoChron').addEventListener('click', (e) => {
      const w = e.target.closest('[data-why]'); if (w) return this.showWhy(+w.dataset.why, w);
      const p = e.target.closest('[data-person]'); if (p) this.follow(+p.dataset.person);
    });
    $('demoLife').addEventListener('click', (e) => { const b = e.target.closest('[data-person]'); if (b) this.follow(+b.dataset.person); });
    this.bridge.on((v) => this.onView(v));
    $('demo').style.display = 'block';
    this.speed('live');
    if (!new URLSearchParams(location.search).has('nointro')) this.welcome();
  }

  // ------------------------------------------------------------ Art Bible §19 frames straight from ui.png (9-slice)
  crop(sheet, a) {
    const c = document.createElement('canvas'); c.width = a.w; c.height = a.h;
    c.getContext('2d').drawImage(this.sheets[sheet], a.x, a.y, a.w, a.h, 0, 0, a.w, a.h);
    return c.toDataURL();
  }
  frame(el, panel) {
    const a = this.assets.get(`ui_system_origins_${panel}-frame_base`);
    if (!a) return;
    el.style.borderImage = `url(${this.crop('ui.png', a)}) 8 fill / 16px round`;
    el.classList.toggle('dark', a.details?.mode === 'dark');             // dark frames (world overlay, chronicle) take light ink
    el.style.imageRendering = 'pixelated';
  }
  portrait(personId, expr) {
    const castId = this.castOf(personId);
    const a = this.assets.get(`${castId}_${expr}`) ?? this.assets.get(`${castId}_neutral`);
    return a ? this.crop('portraits.png', a) : '';
  }
  /** presentation only: which cast character a person wears (their slot's sprite when on screen, else a stable hash) */
  castOf(id) {
    const sprite = this.spriteOfSlot(this.slots.indexOf(id));
    // character_<culture>_<era>_<who>-adult_<state>  ->  portrait_<culture>_<era>_<who>-adult
    if (sprite?.startsWith('character_')) return `portrait_${sprite.split('_').slice(1, 4).join('_')}`;
    return this.cast[id % this.cast.length];
  }
  spriteOfSlot(k) {
    const L = this.world.life;
    if (k < 0) return null;
    if (k < L.walkers.length) return this.world.layout.villagers.find((x) => x.id === L.walkers[k].id)?.sprite ?? null;
    return L.people[k - L.walkers.length]?.v.sprite ?? null;
  }

  // ------------------------------------------------------------ pacing
  speed(v) {
    if (this.card) return;                                   // a decision card holds time until it is answered
    this.bridge.setSpeed(v);
    document.querySelectorAll('#demoSpeed button').forEach((b) => b.classList.toggle('on', b.dataset.v === v));
  }

  // ------------------------------------------------------------ sim view -> island + panels
  onView(v) {
    if (!v) return;
    this.v = v;
    // season and sky follow the sim calendar (the sky only at "live" speed: faster runs would strobe day/night)
    if (v.cal.season !== this.lastSeason) { this.lastSeason = v.cal.season; this.setSeason(SEASON_NAMES[v.cal.season]); }
    if (this.bridge.speed === 'live' && skyOf(v.cal.hour) !== this.lastSky) { this.lastSky = skyOf(v.cal.hour); this.setTime(this.lastSky); }
    this.assignSlots(v);
    if (v.game && this.focusId != null && v.game.followed !== this.focusId && this.toldFollow !== this.focusId) {
      this.toldFollow = this.focusId; this.bridge.call('follow', { id: this.focusId }).catch(() => {});   // Game's life log
    }
    this.poseSlots(v);
    this.renderTown(v);
    this.renderChronicle(v);
    this.refreshFocus();
    if (v.cal.year !== this.lastYear) { const first = this.lastYear < 0; this.lastYear = v.cal.year; if (!first) this.omenCard(v); }
  }
  assignSlots(v) {
    const L = this.world.life, n = L.walkers.length + Math.min(8, L.people.length);
    const alive = new Set(v.people.map((p) => p.id));
    // the life you follow ended: an obituary, then you choose whom to follow (heir, newborn, elder)
    if (this.focusId != null && !alive.has(this.focusId) && this.lastPerson?.id === this.focusId && this.lastPerson.alive && v.game) {
      const gone = this.lastPerson;
      this.lastPerson = { ...gone, alive: false };
      this.obituary(gone, v);
    }
    if (this.focusId == null || !alive.has(this.focusId)) this.focusId = v.people[0]?.id ?? null;
    // keep living people in their slots; refill empty/dead slots with the next unseen villagers (deterministic order)
    const used = new Set(this.slots.filter((id) => alive.has(id)));
    let next = 0;
    for (let k = 0; k < n; k++) {
      if (alive.has(this.slots[k])) continue;
      while (next < v.people.length && used.has(v.people[next].id)) next++;
      this.slots[k] = v.people[next]?.id ?? null;
      if (this.slots[k] != null) used.add(this.slots[k]);
    }
    if (!this.slots.includes(this.focusId)) this.slots[0] = this.focusId;      // the life you follow is always on screen
  }
  poseSlots(v) {
    const L = this.world.life, byId = new Map(v.people.map((p) => [p.id, p]));
    this.slots.forEach((id, k) => {
      const p = byId.get(id);
      if (k < L.walkers.length) {                            // walkers: out and about only when their week says so
        L.walkers[k].hold = !p || !OUT.has(p.verb) || p.hunger >= 50;
        L.walkers[k].personId = id;
      } else {
        const action = !p ? null : p.hunger >= 50 ? 'illness' : p.mood < 40 ? 'grieving' : POSE[p.verb] ?? 'idle';
        L.setVillagerAction(k - L.walkers.length, action);
      }
    });
  }

  // ------------------------------------------------------------ panels
  renderTown(v) {
    const t = v.towns[v.focus], c = v.cal;
    const prev = this.prevPrice ?? t.price; this.prevPrice = t.price;
    const trend = t.price > prev ? '▲' : t.price < prev ? '▼' : '·';
    $('demoDate').textContent = `Year ${c.year + 1} · ${SEASON_NAMES[c.season]} · ${MONTHS[c.month]} ${c.dayOfMonth + 1} · ${String(c.hour).padStart(2, '0')}:00`;
    $('demoTownBody').innerHTML =
      `<b>${esc(t.name)}</b> · ${t.population} people · ${t.workers} at work<br>` +
      `grain <b class="${t.price > 30 ? 'warn' : ''}">${t.price}</b> coins ${trend} · granary <b class="${t.granaryDays < 60 ? 'warn' : ''}">${t.granaryDays}</b> days` +
      (t.lever !== 1000 ? ` · <span class="warn">fields ${Math.round(t.lever / 10)}%</span>` : '') +
      `<br><span class="dim">island ${v.world.population} people · ${v.world.starved} starved · mood ${Math.round(v.mind.meanMood / 2.55)}% · ` +
      `${v.mind.friendships} friendships · ${v.mind.rivalries} rivalries</span>` + this.gameLine(v);
    if (v.game?.over && !this.ended) this.endCard(v);
  }
  /** M5 game (the sim line's own rules): year of the century, providence, the four goals */
  gameLine(v) {
    const g = v.game;
    if (!g) return '';
    const dots = '●'.repeat(g.providence) + '○'.repeat(Math.max(0, 5 - g.providence));
    const goals = g.goals.map((x) => `<span class="${x.done ? '' : 'dim'}" title="${esc(x.detail)}">${x.done ? '✔' : '◇'} ${esc(x.label)} ${x.value}/${x.target}</span>`).join(' · ');
    return `<br>Year <b>${g.year}</b> of ${this.bridge.meta.goalYears} · providence <b title="decrees cost or earn providence">${dots}</b> · ` +
      `medicine: ${esc(g.medicine)} · score ${g.score}<br><span style="font-size:11px">${goals}</span>`;
  }
  endCard(v) {
    this.ended = true;
    const g = v.game;
    this.openCard(g.over === 'won' ? 'A century endures' : 'The island falls silent',
      `${g.over === 'won' ? `Your people reached year ${this.bridge.meta.goalYears}.` : 'No one is left.'} Final score <b>${g.score}</b>.<br>` +
      g.goals.map((x) => `${x.done ? '✔' : '✗'} ${esc(x.label)}: ${esc(x.detail)}`).join('<br>'),
      [{ label: 'Keep watching' }]);
  }
  renderChronicle(v) {
    // everyday kindness is only news when it touches the life you follow (Art Bible §07: restraint)
    const mine = (e) => e.actors.includes(this.focusId) || (this.lastPerson && e.actors.some((a) => this.lastPerson.members?.includes(a)));
    const items = [...v.feed].reverse().filter((e) => e.type !== 'mind.gift' || mine(e)).slice(0, 14);
    const key = items.map((e) => e.id).join(',');
    if (key === this.chronKey) return;
    this.chronKey = key;
    const people = (t) => esc(t).replace(/#(\d+)/g, (_, id) => `<button data-person="${id}">${esc(this.nameOf(+id))}</button>`);   // click a name to follow that life
    $('demoChronBody').innerHTML = items.map((e) => `<div class="ev ${e.town === v.focus ? '' : 'dim'}"><span class="d">${dateOf(e.tick)}</span> ${people(e.text)}` +
      (e.causes.length ? ` <button class="why" data-why="${e.id}">Why?</button>` : '') + '</div>').join('');
  }
  async showWhy(id, btn) {
    const chain = await this.bridge.why(id);
    const box = document.createElement('div'); box.className = 'chain';
    box.innerHTML = chain.map((e, i) => `${i ? '<span class="arrow">↳</span> ' : ''}<span class="d">${dateOf(e.tick)}</span> ${esc(e.text)}`).join('<br>');
    btn.replaceWith(box);
  }
  nameOf(id) { return this.v?.who?.[id] ?? this.names.get(id) ?? `#${id}`; }
  follow(id) {
    this.focusId = id; this.assignSlots(this.v); this.poseSlots(this.v); this.refreshFocus(true); this.onSelect?.(this.slots.indexOf(id));
    this.bridge.call('follow', { id }).catch(() => {});        // the Game's own life log follows them too
  }
  async refreshFocus(force) {
    if (this.focusId == null || (!force && this.loadingFocus)) return;
    this.loadingFocus = true;
    try { this.renderLife(await this.bridge.person(this.focusId)); } finally { this.loadingFocus = false; }
  }
  renderLife(p) {
    this.lastPerson = p;
    const t = this.v?.towns[this.v.focus];
    if (!p.alive) { $('demoLifeBody').innerHTML = `<i>This life has ended.</i>`; return; }
    const bar = (label, val, max = 255) => `<div class="bar"><span>${label}</span><i style="width:${Math.round((val / max) * 100)}%"></i></div>`;
    const traits = Object.entries(p.traits).map(([k, val]) => bar(k.replace(/([A-Z])/g, ' $1').toLowerCase(), val, 100)).join('');
    if (p.name) this.names.set(p.id, p.name);
    for (const k of [p.spouse, ...(p.children ?? []), ...(p.parents ?? [])]) if (k) this.names.set(k.id, k.name);
    for (const [k, n] of Object.entries(p.kinNames ?? {})) this.names.set(+k, n);
    const link = (id, extra = '', cls = '') => `<button data-person="${id}" class="${cls}">${esc(this.nameOf(id))}${extra}</button>`;
    const friends = p.opinions.filter((o) => o.alive).sort((a, b) => b.value - a.value)
      .map((o) => link(o.who, ` ${o.value > 0 ? '+' : ''}${o.value}`, o.value >= 0 ? 'pos' : 'neg')).join(' ');
    const family = p.name
      ? [p.spouse && `spouse ${link(p.spouse.id)}`, p.parents?.length && `parents ${p.parents.map((q) => link(q.id)).join(' ')}`,
        p.children?.length && `children ${p.children.map((c) => link(c.id, ` (${c.age})`)).join(' ')}`].filter(Boolean).join('<br>')
      : p.members.filter((m) => m !== p.id).map((m) => link(m)).join(' ');
    const story = (this.v?.game?.lifeLog ?? []).filter(() => this.v.game.followed === p.id).slice(-6).reverse()
      .map((e) => `<div class="${e.kind === 'bad' ? 'warn' : ''}"><span class="dim">${dateOf(e.tick)}</span> ${esc(e.text)}</div>`).join('');
    $('demoLifeBody').innerHTML =
      `<div class="who"><img src="${this.portrait(p.id, expressionOf(p))}" alt="portrait"><div>` +
      `<b>${esc(p.name ?? `Villager #${p.id}`)}</b>${p.age != null ? `, ${p.age}` : ''}<br>` +
      `<span class="dim">${p.stage ? `${esc(p.stage)} · ` : ''}${esc(t?.name ?? '')} · ${p.coins} coins</span><br>` +
      `This week: <b>${esc(p.verbText ?? VERB_TEXT[p.verb] ?? 'not yet decided')}</b>${p.hunger ? ` · <span class="warn">hunger ${p.hunger}</span>` : ''}` +
      `${p.illness ? `<br><span class="warn">ill: ${esc(p.illness)}</span>` : ''}${p.pregnant ? '<br>expecting a child' : ''}` +
      `${p.quirks.length ? `<br><span class="dim">quirks: ${p.quirks.map(esc).join(', ')}</span>` : ''}</div></div>` +
      `<h3>Needs</h3>${bar('mood', p.mood)}${bar('energy', p.needs.energy)}${bar('social', p.needs.social)}${bar('comfort', p.needs.comfort)}${bar('meaning', p.needs.meaning)}` +
      `<h3>Character</h3>${traits}` +
      (family ? `<h3>${p.name ? 'Family' : 'Household'}</h3>${family}` : '') + (friends ? `<h3>Feelings</h3>${friends}` : '') +
      (story ? `<h3>Their story</h3>${story}` : '') +
      `<h3>Choices</h3><span class="dim">${this.bridge.has('life.choose') ? 'Their weekly choice is yours: a card appears on their decision day.'
        : 'Personal choices arrive with the sim\'s <code>life.choose</code> command (Milestone 7). Until then you shape the year itself.'}</span>`;
    if (p.name && this.v) for (const sp of this.v.people) if (sp.id === p.id) sp.name = p.name;
    this.maybeLifeCard(p);
  }

  // ------------------------------------------------------------ decision cards (pause, emphasise, then choose: Art Bible §07)
  openCard(title, text, options) {
    this.resume = this.bridge.speed; this.bridge.setSpeed('paused');
    this.card = { title };
    $('demoCardTitle').textContent = title; $('demoCardText').innerHTML = text;
    const box = $('demoCardOptions'); box.innerHTML = '';
    for (const o of options) {
      const b = document.createElement('button'); b.textContent = o.label; b.title = o.hint ?? ''; b.disabled = !!o.disabled;
      b.onclick = async () => {
        try {
          if (o.command) await this.bridge.submit(o.command.type, o.command.payload);
          if (o.run) await o.run();
        } catch (e) { console.warn(e); }
        $('demoCard').style.display = 'none'; this.card = null; this.speed(this.resume === 'paused' ? 'live' : this.resume);
      };
      box.appendChild(b);
    }
    $('demoCard').style.display = 'block';
  }
  /** Observer agency with a command the sim really has: world.setHarvest for the focus town (lever, per-mille). */
  omenCard(v) {
    if (v.game) return this.decreeCard(v);
    if (!this.bridge.has('world.setHarvest')) return;
    const t = v.towns[v.focus], cmd = (permille) => ({ type: 'world.setHarvest', payload: { permille, town: t.index } });
    this.openCard(`A new year in ${t.name}`,
      `The granary holds <b>${t.granaryDays}</b> days of grain and bread costs <b>${t.price}</b> coins. ` +
      `The elders ask what the fields shall bring this year.<br><span class="dim">Your order becomes a command in the replay log; ` +
      `the harvest, prices and hunger that follow are the simulation's own.</span>`,
      [{ label: 'Bless the fields (125%)', command: cmd(1250), hint: 'more grain, falling prices' },
        { label: 'Let nature decide', command: cmd(1000) },
        { label: 'Send a blight (40%)', command: cmd(400), hint: 'scarcity, rationing, maybe famine' }]);
  }
  /** a followed life ended: their story from what we last knew + the Game's life log, then who to follow next */
  async obituary(p, v) {
    const log = (v.game?.lifeLog ?? []).slice(-6);
    const death = log.find((e) => /^Died /.test(e.text));
    const kids = p.children?.length ?? 0;
    const [heir, baby, elder] = await Promise.all([
      p.lin ? this.bridge.call('heir', { lin: p.lin }).catch(() => null) : null,
      this.bridge.call('suggest', { kind: 'baby' }).catch(() => null),
      this.bridge.call('suggest', { kind: 'elder' }).catch(() => null)]);
    const opt = (label, who) => ({ label, run: async () => { if (who) { this.follow(who.id); } } });
    this.openCard(`${p.name ?? `Villager #${p.id}`} (${p.age ?? '?'})`,
      `<b>${esc(death ? death.text : 'Their life has ended.')}</b><br>` +
      `${esc(p.stage ?? '')}${p.spouse ? ` · married to ${esc(p.spouse.name)}` : ''} · ${kids} ${kids === 1 ? 'child' : 'children'}` +
      `${p.children?.length ? ` (${p.children.map((c) => esc(c.name)).join(', ')})` : ''}<br>` +
      (log.length ? `<span class="dim">${log.map((e) => `${dateOf(e.tick)} ${esc(e.text)}`).join('<br>')}</span>` : ''),
      [...(heir ? [opt(`Continue as their heir: ${heir.name}, ${heir.age}`, heir)] : []),
        ...(baby ? [opt(`Follow a newborn: ${baby.name}`, baby)] : []),
        ...(elder ? [opt(`Follow an elder: ${elder.name}, ${elder.age}`, elder)] : []),
        { label: 'Keep watching the town' }]);
  }
  welcome() {
    const g = this.bridge.view?.game;
    this.openCard('Strata', `An island, a few towns, and every person in them living a life of their own: they work, love, ` +
      `quarrel, fall ill and die, and the harvest decides how many go hungry. Nothing on screen is scripted.<br><br>` +
      `<b>Follow a life.</b> The camera stays with one villager; the ledger on the right is theirs. Click anyone to follow them.<br>` +
      `<b>Choose their week.</b> At 1 h/s or 1 d/s a card asks what they do with the coming week.<br>` +
      (g ? `<b>Shape the year.</b> Each new year you may bless the fields (costs providence) or withhold the rain (earns it). ` +
        `Goal: carry your people through ${this.bridge.meta.goalYears} years.<br>` : `<b>Shape the year.</b> Each new year you may bless or blight the fields.<br>`) +
      `<b>Ask why.</b> Every line in the chronicle can show the chain of causes behind it.`,
      [{ label: 'Begin' }]);
  }
  /** M5 game: the sim line's own decree rules (bless +45% costs 1 providence; withholding rain -50% earns 2; one year) */
  decreeCard(v) {
    const t = v.towns[v.focus], g = v.game;
    const decree = (kind) => async () => { const r = await this.bridge.call('decree', { town: t.index, kind }); if (!r.ok) console.warn('not enough providence'); };
    this.openCard(`Year ${g.year} in ${t.name}`,
      `The granary holds <b>${t.granaryDays}</b> days of grain and bread costs <b>${t.price}</b> coins. ` +
      `You hold <b>${g.providence}</b> providence.<br><span class="dim">A decree is a command in the replay log; the harvest, prices, ` +
      `hunger, births and deaths that follow are the simulation's own.</span>`,
      [{ label: `Bless the fields: +45% this year (costs 1 providence)`, run: decree('bless'), disabled: g.providence < 1 },
        { label: 'Leave the year to the weather' },
        { label: 'Withhold the rains: -50% this year (+2 providence)', run: decree('drought') }]);
  }
  /** Life mode (M7): on the day before the followed person's decision day, their week is yours. Only at <= 1 day/s:
   *  at faster speeds the AI lives the life (a card a second would be unplayable). */
  async maybeLifeCard(p) {
    if (!this.bridge.has('life.choose') || this.card || !this.v || !p.alive) return;
    if (!['live', 'normal'].includes(this.bridge.speed)) return;
    const day = this.v.cal.dayIndex, week = Math.floor((day + 1 - p.dayOffset) / 7);
    if ((day + 1) % 7 !== p.dayOffset || this.lastLifeWeek === `${p.id}:${week}`) return;
    this.lastLifeWeek = `${p.id}:${week}`;
    let verbs;
    try { verbs = await this.bridge.call('choices', { id: p.id }); } catch { verbs = this.bridge.meta.verbIds.map((id) => ({ id, name: VERB_TEXT[id] ?? id })); }
    if (this.card) return;
    const who = p.name ?? `Villager #${p.id}`;
    this.openCard(`${who}'s week`,
      `Mood ${Math.round(p.mood / 2.55)}% · ${p.coins} coins${p.hunger ? ` · <span class="warn">hunger ${p.hunger}</span>` : ''}. ` +
      `Last week: ${esc(p.verbText ?? VERB_TEXT[p.verb] ?? 'nothing yet')}.<br><span class="dim">Tomorrow ${esc(who)} decides how to spend the week. ` +
      `Your choice is a command in the replay log; the chronicle will say it was yours.</span>`,
      [...verbs.map((v) => ({ label: v.name, command: { type: 'life.choose', payload: { person: p.id, verb: v.id } } })),
        { label: 'Let them decide' }]);
  }
}

/** sim hour -> viewer sky position (0 dawn, 0.333 noon, 0.667 sunset, 1 night), stepped so the cel lighting stays calm */
export function skyOf(hour) {
  if (hour < 5 || hour >= 21) return 1;
  if (hour < 7) return 0;
  if (hour < 16) return 0.333;
  if (hour < 19) return 0.667;
  return 0.85;
}
export { SIM_SPEEDS };

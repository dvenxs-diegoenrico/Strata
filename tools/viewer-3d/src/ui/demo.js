// Playable demo layer (staging plan step D/E): the REAL simulation (sim/bridge.js) drives the HD-2D island and an
// editorial UI (Art Bible §19). Every number, pose, portrait expression and chronicle line shown here comes from sim
// state; the only invented things are presentation choices (which 18 villagers are on screen, which cast sprite a
// person wears) and they are labelled as such in docs/VIEW_BRIDGE.md.
import { SIM_SPEEDS } from '../sim/bridge.js';

const SEASON_NAMES = ['spring', 'summer', 'autumn', 'winter'];
const MONTHS = ['Thaw', 'Seedtime', 'Bloom', 'Highsun', 'Longday', 'Haying', 'Harvest', 'Gleaning', 'Leaffall', 'Frost', 'Deepwinter', 'Lastsnow'];
// a person's weekly verb -> what their villager does on screen (sprite state) and whether they are out walking
const POSE = { socialize: 'socializing', quarrel: 'arguing', spend: 'eating', help: 'carrying', work: 'carrying' };
const OUT = new Set(['work', 'spend', 'socialize', 'help', 'quarrel']);
const VERB_TEXT = { work: 'working the fields', thrift: 'saving every coin', rest: 'resting at home', loaf: 'idling about',
  socialize: 'out with neighbours', help: 'helping a neighbour', spend: 'spending at the market', pray: 'at prayer',
  study: 'studying', quarrel: 'picking a quarrel' };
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
    this.focusId = null; this.lastSeason = -1; this.lastYear = -1; this.card = null;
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
    this.poseSlots(v);
    this.renderTown(v);
    this.renderChronicle(v);
    this.refreshFocus();
    if (v.cal.year !== this.lastYear) { const first = this.lastYear < 0; this.lastYear = v.cal.year; if (!first) this.omenCard(v); }
  }
  assignSlots(v) {
    const L = this.world.life, n = L.walkers.length + Math.min(8, L.people.length);
    const alive = new Set(v.people.map((p) => p.id));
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
      `${v.mind.friendships} friendships · ${v.mind.rivalries} rivalries</span>`;
  }
  renderChronicle(v) {
    // everyday kindness is only news when it touches the life you follow (Art Bible §07: restraint)
    const mine = (e) => e.actors.includes(this.focusId) || (this.lastPerson && e.actors.some((a) => this.lastPerson.members?.includes(a)));
    const items = [...v.feed].reverse().filter((e) => e.type !== 'mind.gift' || mine(e)).slice(0, 14);
    const key = items.map((e) => e.id).join(',');
    if (key === this.chronKey) return;
    this.chronKey = key;
    const people = (t) => esc(t).replace(/#(\d+)/g, '<button data-person="$1">#$1</button>');   // click a name to follow that life
    $('demoChronBody').innerHTML = items.map((e) => `<div class="ev ${e.town === v.focus ? '' : 'dim'}"><span class="d">${dateOf(e.tick)}</span> ${people(e.text)}` +
      (e.causes.length ? ` <button class="why" data-why="${e.id}">Why?</button>` : '') + '</div>').join('');
  }
  async showWhy(id, btn) {
    const chain = await this.bridge.why(id);
    const box = document.createElement('div'); box.className = 'chain';
    box.innerHTML = chain.map((e, i) => `${i ? '<span class="arrow">↳</span> ' : ''}<span class="d">${dateOf(e.tick)}</span> ${esc(e.text)}`).join('<br>');
    btn.replaceWith(box);
  }
  follow(id) { this.focusId = id; this.assignSlots(this.v); this.poseSlots(this.v); this.refreshFocus(true); this.onSelect?.(this.slots.indexOf(id)); }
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
    const friends = p.opinions.filter((o) => o.alive).sort((a, b) => b.value - a.value)
      .map((o) => `<button data-person="${o.who}" class="${o.value >= 0 ? 'pos' : 'neg'}">#${o.who} ${o.value > 0 ? '+' : ''}${o.value}</button>`).join(' ');
    const family = p.members.filter((m) => m !== p.id).map((m) => `<button data-person="${m}">#${m}</button>`).join(' ');
    $('demoLifeBody').innerHTML =
      `<div class="who"><img src="${this.portrait(p.id, expressionOf(p))}" alt="portrait"><div>` +
      `<b>Villager #${p.id}</b><br><span class="dim">${esc(t?.name ?? '')} · household ${p.household} · ${p.coins} coins</span><br>` +
      `This week: <b>${esc(VERB_TEXT[p.verb] ?? 'not yet decided')}</b>${p.hunger ? ` · <span class="warn">hunger ${p.hunger}</span>` : ''}` +
      `${p.quirks.length ? `<br><span class="dim">quirks: ${p.quirks.map(esc).join(', ')}</span>` : ''}</div></div>` +
      `<h3>Needs</h3>${bar('mood', p.mood)}${bar('energy', p.needs.energy)}${bar('social', p.needs.social)}${bar('comfort', p.needs.comfort)}${bar('meaning', p.needs.meaning)}` +
      `<h3>Character</h3>${traits}` +
      (family ? `<h3>Household</h3>${family}` : '') + (friends ? `<h3>Feelings</h3>${friends}` : '') +
      `<h3>Choices</h3><span class="dim">${this.bridge.has('life.choose') ? 'Their weekly choice is yours: a card appears on their decision day.'
        : 'Personal choices arrive with the sim\'s <code>life.choose</code> command (Milestone 7). Until then you shape the year itself.'}</span>`;
    this.maybeLifeCard(p);
  }

  // ------------------------------------------------------------ decision cards (pause, emphasise, then choose: Art Bible §07)
  openCard(title, text, options) {
    this.resume = this.bridge.speed; this.bridge.setSpeed('paused');
    this.card = { title };
    $('demoCardTitle').textContent = title; $('demoCardText').innerHTML = text;
    const box = $('demoCardOptions'); box.innerHTML = '';
    for (const o of options) {
      const b = document.createElement('button'); b.textContent = o.label; b.title = o.hint ?? '';
      b.onclick = async () => {
        try { if (o.command) await this.bridge.submit(o.command.type, o.command.payload); } catch (e) { console.warn(e); }
        $('demoCard').style.display = 'none'; this.card = null; this.speed(this.resume === 'paused' ? 'live' : this.resume);
      };
      box.appendChild(b);
    }
    $('demoCard').style.display = 'block';
  }
  /** Observer agency with a command the sim really has: world.setHarvest for the focus town (lever, per-mille). */
  omenCard(v) {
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
  maybeLifeCard(p) {
    if (!this.bridge.has('life.choose') || this.card || !this.v) return;
    const due = (this.v.cal.dayIndex % 7) === p.dayOffset && this.v.cal.hour < 2;
    if (!due || this.lastLifeCard === this.v.cal.dayIndex) return;
    this.lastLifeCard = this.v.cal.dayIndex;
    const verbs = this.bridge.meta.verbIds;
    this.openCard(`Villager #${p.id}'s week`, `Mood ${Math.round(p.mood / 2.55)}%, ${p.coins} coins. What will they do?`,
      verbs.map((verb) => ({ label: VERB_TEXT[verb] ?? verb, command: { type: 'life.choose', payload: { person: p.id, verb } } })));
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

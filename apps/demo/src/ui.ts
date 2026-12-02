import type { Game, PersonInfo } from './game';
import { GOAL_YEARS } from './game';
import { hash } from './names';
import type { Sprites } from './sprites';

export const SPEEDS = [
  { label: '⏸', ticks: 0, title: 'Pause (space)' },
  { label: '▶', ticks: 24, title: '1 day per second (1)' },
  { label: '▶▶', ticks: 168, title: '1 week per second (2)' },
  { label: '▶▶▶', ticks: 672, title: '1 month per second (3)' },
  { label: '⏩', ticks: 2016, title: '1 season per second (4)' },
  { label: '⏭', ticks: 8064, title: '1 year per second (5)' },
] as const;

export const esc = (s: string): string =>
  s.replace(
    /[&<>"']/g,
    (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c] ?? c,
  );

const TRAIT_WORDS: Record<string, [string, string]> = {
  openness: ['traditional', 'curious'],
  conscientiousness: ['careless', 'diligent'],
  extraversion: ['reserved', 'sociable'],
  agreeableness: ['prickly', 'kind'],
  neuroticism: ['calm', 'anxious'],
  riskAppetite: ['cautious', 'daring'],
  timePreference: ['impulsive', 'patient'],
};
const NEED_LABEL: Record<string, string> = {
  hunger: 'Hunger',
  energy: 'Energy',
  social: 'Company',
  comfort: 'Comfort',
  meaning: 'Purpose',
  mood: 'Mood',
};

function bar(label: string, pct: number, kind: 'good' | 'bad' = 'good', note = ''): string {
  const w = Math.max(0, Math.min(100, Math.round(pct)));
  const tone =
    kind === 'bad'
      ? w > 66
        ? 'low'
        : w > 33
          ? 'mid'
          : 'high'
      : w < 25
        ? 'low'
        : w < 50
          ? 'mid'
          : 'high';
  return `<div class="bar"><span>${esc(label)}</span><i><b class="${tone}" style="width:${w}%"></b></i><em>${esc(note)}</em></div>`;
}

export function topBar(game: Game, speed: number): string {
  const c = game.clock();
  const speeds = SPEEDS.map(
    (s, i) =>
      `<button class="spd${i === speed ? ' on' : ''}" data-act="speed" data-v="${i}" title="${esc(s.title)}">${s.label}</button>`,
  ).join('');
  return `<div class="brand">STRATA</div>
    <div class="date"><b>Year ${c.year}</b> / ${GOAL_YEARS} · ${c.season} · day ${c.day}<small>${String(c.hour).padStart(2, '0')}:00</small></div>
    <div class="speeds">${speeds}</div>
    <div class="stat" title="People alive">👥 <b>${game.population}</b></div>
    <div class="stat" title="Medicine of your people">⚕ <b>${esc(game.tierLabel)}</b></div>
    <div class="stat prov" title="Providence: spend it to bless a harvest. Withholding rain earns more. Regrows over time.">✦ ${'●'.repeat(game.providence)}${'○'.repeat(5 - game.providence)}</div>`;
}

export function townCard(game: Game, selected: number | undefined): string {
  const towns = game.towns();
  const chips = towns
    .map(
      (t) =>
        `<button class="chip${t.index === selected ? ' on' : ''}" data-act="town" data-v="${t.index}">${esc(t.name)} <small>${t.population}</small></button>`,
    )
    .join('');
  const t = towns.find((x) => x.index === selected);
  if (t === undefined)
    return `<h3>Towns</h3><div class="chips">${chips}</div><p class="hint">Click a town on the map, or pick one above. Your decrees work on a town's harvest.</p>
      <div class="row"><button data-act="bless" data-v="-1" ${game.providence < 3 ? 'disabled' : ''}>Bless every harvest <small>✦3</small></button></div>`;
  const people = game.townPeople(t.index);
  const sample = people
    .map((id) => ({ id, age: game.ageOf(id) }))
    .sort((a, b) => b.age - a.age)
    .slice(0, 6);
  const harvest = t.yieldPct;
  const list = sample
    .map((s) => {
      const info = game.describe(s.id);
      return `<li><button class="link" data-act="person" data-v="${s.id}">${esc(info?.name ?? '?')}</button> <small>${s.age} · ${esc(info?.verb ?? '')}</small></li>`;
    })
    .join('');
  return `<h3>${esc(t.name)}</h3><div class="chips">${chips}</div>
    <div class="kv"><span>People</span><b>${t.population}</b><span>Workers</span><b>${t.workers}</b>
    <span>Grain price</span><b>${t.price}</b><span>Granary</span><b>${t.stock}</b>
    <span>Harvest now</span><b class="${harvest >= 120 ? 'good' : harvest < 70 ? 'bad' : ''}">${harvest}%</b></div>
    <div class="row">
      <button data-act="bless" data-v="${t.index}" ${game.providence < 1 ? 'disabled' : ''} title="+45% harvest here for a year">Bless harvest <small>✦1</small></button>
      <button data-act="drought" data-v="${t.index}" class="dark" title="-50% harvest here for a year, but you gain providence">Withhold rain <small>+✦2</small></button>
    </div>
    <h4>Eldest here</h4><ul class="plain">${list}</ul>
    <div class="row"><button data-act="suggest" data-v="baby">Follow a newborn</button><button data-act="suggest" data-v="elder">Follow an elder</button></div>`;
}

function portraitUrl(game: Game, sprites: Sprites, p: PersonInfo): string {
  const names = sprites.cast[p.sex === 0 ? 0 : 1];
  const base = names[hash(p.lin) % Math.max(1, names.length)] ?? 'mara';
  const stage = p.age < 13 ? 'youth' : p.age >= 55 ? 'elder' : 'adult';
  const m = p.needs.mood;
  const expr =
    p.illness !== '' || p.needs.hunger > 40
      ? 'tired'
      : m >= 190
        ? 'content'
        : m >= 140
          ? 'neutral'
          : m >= 90
            ? 'worried'
            : 'tired';
  const id =
    (stage === 'adult'
      ? sprites.find('portrait_', `${base}-adult_${expr}`)
      : sprites.find('portrait_', `${base}-${stage}_neutral`)) ??
    sprites.find('portrait_', `${base}-adult_neutral`) ??
    '';
  return sprites.url(id, 3);
}

export function personCard(game: Game, sprites: Sprites): string {
  const f = game.followed;
  if (f === 0) {
    if (game.followedLin !== 0) {
      const heir = game.heirOf(game.followedLin);
      return `<h3>${esc(game.nameOfLineage(game.followedLin))}</h3><p class="bad">Their story has ended.</p>
        ${heir !== 0 ? `<div class="row"><button data-act="person" data-v="${heir}">Follow their heir</button></div>` : ''}
        <div class="row"><button data-act="suggest" data-v="baby">Follow a newborn</button><button data-act="suggest" data-v="elder">Follow an elder</button></div>
        ${logList(game.life_log)}`;
    }
    return `<h3>A life</h3><p class="hint">Click a villager on the map to follow their life: their needs, family, health and the events that touch them.</p>
      <div class="row"><button data-act="suggest" data-v="founder">Follow a founder</button><button data-act="suggest" data-v="baby">Follow a newborn</button></div>`;
  }
  const p = game.describe(f);
  if (p === undefined) return '<h3>…</h3>';
  const traits = [...p.traits]
    .sort((a, b) => Math.abs(b.value - 50) - Math.abs(a.value - 50))
    .slice(0, 3)
    .map((t) => (TRAIT_WORDS[t.id] ?? ['', ''])[t.value >= 50 ? 1 : 0])
    .join(', ');
  const values = [...p.values]
    .sort((a, b) => b.value - a.value)
    .slice(0, 3)
    .map((v) => v.id)
    .join(', ');
  const n = p.needs;
  const kin = [
    p.spouse
      ? `<li>spouse: <button class="link" data-act="person" data-v="${p.spouse.id}">${esc(p.spouse.name)}</button></li>`
      : '',
    ...p.parents.map(
      (x) =>
        `<li>parent: <button class="link" data-act="person" data-v="${x.id}">${esc(x.name)}</button></li>`,
    ),
    ...p.children.map(
      (x) =>
        `<li>child: <button class="link" data-act="person" data-v="${x.id}">${esc(x.name)}</button> <small>${x.age}</small></li>`,
    ),
  ].join('');
  const ill = game.life.mortality.illnesses.find((i) => i.id === p.illness)?.label;
  return `<div class="who"><img class="portrait" alt="" src="${portraitUrl(game, sprites, p)}"><div>
      <h3>${esc(p.name)}</h3><div class="sub">${esc(p.stageLabel)}, ${p.age} · ${esc(p.townName)}${p.practice ? ` · ${esc(p.practice)}` : ''}</div>
      <div class="sub">now: <b>${esc(p.verb)}</b>${p.pregnant ? ' · expecting' : ''}</div></div></div>
    ${ill ? `<p class="bad">Ill with ${esc(ill)}</p>` : ''}${p.impairment > 0 ? '<p class="bad">Lasting injury</p>' : ''}
    ${bar(NEED_LABEL.hunger ?? '', (n.hunger / 100) * 100, 'bad', n.hunger === 0 ? 'fed' : 'hungry')}
    ${bar(NEED_LABEL.energy ?? '', (n.energy / 255) * 100)}${bar(NEED_LABEL.social ?? '', (n.social / 255) * 100)}
    ${bar(NEED_LABEL.comfort ?? '', (n.comfort / 255) * 100)}${bar(NEED_LABEL.meaning ?? '', (n.meaning / 255) * 100)}
    ${bar(NEED_LABEL.mood ?? '', (n.mood / 255) * 100)}
    <div class="kv"><span>Character</span><b>${esc(traits)}</b><span>Values</span><b>${esc(values)}</b>
    <span>Household purse</span><b>${p.wealth}</b>
    <span>Mind · Body · Health</span><b>${p.genes.intelligence} · ${p.genes.athleticism} · ${p.genes.constitution}</b></div>
    <h4>Family</h4><ul class="plain">${kin || '<li><small>no kin nearby</small></li>'}</ul>
    <div class="row"><button data-act="unfollow">Stop following</button></div>
    <h4>Their story</h4>${logList(game.life_log)}`;
}

function logList(entries: readonly { tick: number; text: string; kind: string }[]): string {
  const rows = entries
    .slice(-14)
    .reverse()
    .map(
      (e) =>
        `<li class="${e.kind}"><small>Y${Math.floor(e.tick / 8064) + 1}</small> ${esc(e.text)}</li>`,
    )
    .join('');
  return `<ul class="log">${rows || '<li><small>nothing yet</small></li>'}</ul>`;
}

export function chronicle(game: Game): string {
  return `<h3>Chronicle</h3>${logList(game.log)}`;
}

export function goals(game: Game): string {
  const items = game
    .goals()
    .map((g) => {
      const pct = Math.min(100, Math.round((g.value / g.target) * 100));
      return `<div class="goal${g.done ? ' done' : ''}" title="${esc(g.detail)}"><b>${g.done ? '✔ ' : ''}${esc(g.label)}</b><i><u style="width:${pct}%"></u></i><small>${esc(g.detail)}</small></div>`;
    })
    .join('');
  return `${items}<div class="goal score"><b>Score</b><span class="big">${game.score()}</span></div>`;
}

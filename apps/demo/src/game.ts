import {
  EPOCH_TICKS,
  Simulation,
  TRAIT_IDS,
  VALUE_IDS,
  createPlayableDefinition,
  generateMap,
  longestDescent,
  parseLifeData,
  parseMindData,
  parseWorldData,
  summarizeWorld,
  toCalendar,
  townName,
  walletStore,
} from '@strata/sim';
import type { EntityId, GameEvent, LifeData, PlayableTokens, WorldData } from '@strata/sim';
import genes from '../../../data/people/genes.json';
import lifecycle from '../../../data/people/lifecycle.json';
import medicine from '../../../data/people/medicine.json';
import mind from '../../../data/people/mind.json';
import mortality from '../../../data/people/mortality.json';
import quirks from '../../../data/people/quirks.json';
import surnames from '../../../data/people/surnames.json';
import verbs from '../../../data/people/verbs.lineage.json';
import goods from '../../../data/world/goods.json';
import names from '../../../data/world/names.json';
import terrain from '../../../data/world/terrain.json';
import world from '../../../data/world/world.json';
import { givenName } from './names';

export const YEAR = 8064;
export const DAY = 24;
export const GOAL_YEARS = 100;
export type Preset = 'gentle' | 'historical';
export const SEASONS = ['Spring', 'Summer', 'Autumn', 'Winter'] as const;
export const STAGES = ['infant', 'child', 'youth', 'young', 'prime', 'elder', 'twilight'] as const;
const STAGE_LABEL = ['Infant', 'Child', 'Youth', 'Young adult', 'Adult', 'Elder', 'Twilight years'];

export interface LogEntry {
  readonly tick: number;
  readonly text: string;
  readonly kind: 'world' | 'good' | 'bad' | 'life';
}

export interface Goal {
  readonly id: string;
  readonly label: string;
  readonly value: number;
  readonly target: number;
  readonly done: boolean;
  readonly detail: string;
}

export interface PersonInfo {
  readonly id: EntityId;
  readonly lin: number;
  readonly name: string;
  readonly sex: number;
  readonly age: number;
  readonly stage: number;
  readonly stageLabel: string;
  readonly town: number;
  readonly townName: string;
  readonly surname: string;
  readonly verb: string;
  readonly needs: Record<'hunger' | 'energy' | 'social' | 'comfort' | 'meaning' | 'mood', number>;
  readonly traits: readonly { id: string; value: number }[];
  readonly values: readonly { id: string; value: number }[];
  readonly illness: string;
  readonly impairment: number;
  readonly practice: string;
  readonly wealth: number;
  readonly spouse: { id: EntityId; name: string } | undefined;
  readonly children: readonly { id: EntityId; name: string; age: number }[];
  readonly parents: readonly { id: EntityId; name: string }[];
  readonly genes: Record<string, number>;
  readonly pregnant: boolean;
}

/** Everything the player-facing game needs, on top of one lineage simulation. */
export class Game {
  readonly sim: Simulation<PlayableTokens>;
  readonly t: PlayableTokens;
  readonly worldData: WorldData;
  readonly life: LifeData;
  readonly townNames: string[];
  /** Biome glyph index per tile (0 = ocean), straight from the generated map. */
  readonly biomeNames: string[];
  providence = 3;
  followed: EntityId | 0 = 0;
  followedLin = 0;
  readonly log: LogEntry[] = [];
  readonly life_log: LogEntry[] = [];
  famineYears = 0;
  bestFamineStreak = 0;
  maxDescent = 1;
  private cursor = 1;
  /** Decrees end after a year. The command log only accepts non-decreasing ticks, so the "back to normal" order is
   *  submitted when its tick comes round (not a year in advance, which used to block every later command). */
  private readonly resets: { tick: number; town: number }[] = [];
  /** Optional observer of every event, called before the log is trimmed (the HD-2D viewer indexes them for "Why?"). */
  onEvents: ((events: readonly GameEvent[]) => void) | undefined;
  private lastYear = 0;
  private lastStarved = 0;
  private lastDeaths = 0;
  private lastBirths = 0;
  private peakPop = 0;
  private minPop = Infinity;

  constructor(
    readonly seed: number,
    readonly preset: Preset,
  ) {
    this.worldData = parseWorldData(goods, terrain, world, names);
    const mort = structuredClone(mortality);
    const lc = lifecycle;
    if (preset === 'gentle') {
      // The shipped data starves infants and the very old a little faster than adults; Gentle removes that edge so a
      // hundred-year run is winnable with a few decrees. Historical keeps the data as the simulation tests pin it.
      for (const stage of Object.keys(
        mort.modifiers.hunger.stageScalePermille,
      ) as (keyof typeof mort.modifiers.hunger.stageScalePermille)[])
        mort.modifiers.hunger.stageScalePermille[stage] = 1000;
    }
    this.life = parseLifeData({ lifecycle: lc, genes, surnames, mortality: mort, medicine });
    // the playable world = the lineage world + the player's hand (life.choose, harvest orders that "Why?" can cite)
    const def = createPlayableDefinition(
      this.worldData,
      parseMindData(mind, verbs, quirks),
      this.life,
    );
    this.sim = Simulation.create(def, { seed, maxEntities: 65_536, keepEventLog: true });
    this.t = this.sim.def.tokens;
    const map = generateMap(seed, this.worldData);
    this.townNames = map.towns.map((s) => townName(seed, s.index, this.worldData.names));
    this.biomeNames = ['Ocean', ...this.worldData.terrain.biomes.map((b) => b.name)];
    this.peakPop = this.population;
    this.push('world', 'good', 'Your people wake on a new island. Guide them for a hundred years.');
    this.cursor = this.sim.world.events.nextId;
  }

  get tick(): number {
    return this.sim.tick;
  }
  get year(): number {
    return Math.floor(this.sim.tick / YEAR) + 1;
  }
  get population(): number {
    return this.sim.world.store(this.t.person).count;
  }
  get tier(): number {
    return this.sim.world.resource(this.t.medicine).get('techTier');
  }
  get tierLabel(): string {
    return this.life.medicine.tiers[this.tier]?.label ?? '';
  }
  get over(): 'won' | 'lost' | undefined {
    if (this.population === 0) return 'lost';
    return this.sim.tick >= GOAL_YEARS * YEAR ? 'won' : undefined;
  }

  clock(): { year: number; season: string; month: number; day: number; hour: number } {
    const c = toCalendar(this.sim.tick);
    return {
      year: c.year + 1,
      season: SEASONS[Math.floor(c.month / 3) % 4] ?? 'Spring',
      month: c.month + 1,
      day: c.dayOfMonth + 1,
      hour: c.hour,
    };
  }

  /** Runs whole days of simulation until `budgetMs` of wall time is spent or `ticks` are done. Returns ticks run. */
  advance(ticks: number, budgetMs: number, now: () => number): number {
    const start = now();
    let done = 0;
    while (done < ticks && this.over === undefined) {
      this.flushResets();
      let n = Math.min(DAY, ticks - done);
      const due = this.resets.reduce((m, r) => Math.min(m, r.tick), Infinity);
      if (due < this.sim.tick + n) n = due - this.sim.tick; // land exactly on a decree's end
      this.sim.advanceTicks(n);
      done += n;
      if (now() - start > budgetMs) break;
    }
    this.afterTick();
    return done;
  }

  private afterTick(): void {
    this.readEvents();
    if (this.year !== this.lastYear) {
      if (this.lastYear > 0) this.yearEnd();
      this.lastYear = this.year;
    }
    if (this.log.length > 400) this.log.splice(0, this.log.length - 300);
    if (this.life_log.length > 400) this.life_log.splice(0, this.life_log.length - 300);
    this.sim.world.events.trimBefore(this.cursor);
  }

  private yearEnd(): void {
    const w = this.sim.world;
    const tally = w.resource(this.t.lifeTally);
    const econ = w.resource(this.t.economy);
    const starved = econ.get('starved') - this.lastStarved;
    const births = tally.get('births') - this.lastBirths;
    const deaths = tally.get('deaths') - this.lastDeaths;
    this.lastStarved = econ.get('starved');
    this.lastBirths = tally.get('births');
    this.lastDeaths = tally.get('deaths');
    const pop = this.population;
    this.peakPop = Math.max(this.peakPop, pop);
    this.minPop = Math.min(this.minPop, pop);
    const hard = starved >= Math.max(12, Math.floor(pop / 25));
    this.famineYears = hard ? this.famineYears + 1 : 0;
    this.bestFamineStreak = Math.max(this.bestFamineStreak, 0);
    const calm = !hard;
    this.calmStreak = calm ? this.calmStreak + 1 : 0;
    this.bestCalm = Math.max(this.bestCalm, this.calmStreak);
    if (this.lastYear % 5 === 0 || hard)
      this.push(
        'world',
        hard ? 'bad' : 'world',
        `Year ${this.lastYear}: ${pop} alive, ${births} born, ${deaths} died${starved > 0 ? `, ${starved} starved` : ''}.`,
      );
    if (this.year % 4 === 1 && this.providence < 5) this.providence++;
    this.maxDescent = Math.max(
      this.maxDescent,
      longestDescent(w.store(this.t.lineage)).generations,
    );
  }
  calmStreak = 0;
  bestCalm = 0;

  private push(list: 'world' | 'life', kind: LogEntry['kind'], text: string): void {
    (list === 'world' ? this.log : this.life_log).push({ tick: this.sim.tick, text, kind });
  }

  /** Name of a lineage record (alive or dead), e.g. "Mara Thorne". */
  nameOfLineage(lin: number): string {
    const l = this.sim.world.store(this.t.lineage);
    if (lin === 0 || !l.has(lin)) return 'someone';
    const sex = l.get(lin as EntityId, 'sex');
    const house = l.get(lin as EntityId, 'house') as EntityId;
    const houses = this.sim.world.store(this.t.house);
    const surname = houses.has(house) ? (this.life.surnames[houses.get(house, 'name')] ?? '') : '';
    return `${givenName(sex, lin)} ${surname}`.trim();
  }

  private readEvents(): void {
    const events = this.sim.world.events.sinceId(this.cursor);
    this.onEvents?.(events);
    for (const e of events) this.handle(e);
    this.cursor = this.sim.world.events.nextId;
  }

  private handle(e: GameEvent): void {
    const p = e.payload;
    const town = (i: unknown): string => this.townNames[Number(i)] ?? 'a town';
    switch (e.type) {
      case 'life.techTier': {
        const to = Number(p.to);
        const up = to > Number(p.from);
        this.push(
          'world',
          up ? 'good' : 'bad',
          `Medicine ${up ? 'advances' : 'slips back'}: ${this.life.medicine.tiers[to]?.label ?? `tier ${to}`}.`,
        );
        break;
      }
      case 'life.houseExtinct':
        // Single founders vanish constantly; only a house that grew to a real family is worth a line.
        if (Number(p.peak) >= 6)
          this.push('world', 'bad', `${e.label} (it once counted ${String(p.peak)}).`);
        break;
      case 'market.price_spike':
        this.push('world', 'bad', `${town(p.town)}: grain price soars to ${String(p.price)}.`);
        break;
      case 'weather.year':
        if (p.frost === true)
          this.push('world', 'bad', `${town(p.town)}: a late frost hits the fields.`);
        break;
      case 'world.harvest_changed':
        break;
      case 'person.died': {
        if (this.followedLin !== 0 && p.lineage === this.followedLin) {
          this.push('life', 'bad', `Died aged ${String(p.age)} of ${String(p.cause)}.`);
          this.followed = 0;
        }
        break;
      }
      default:
        break;
    }
    if (this.followed === 0 && this.followedLin === 0) return;
    const me = this.followed;
    const mine = e.actors.includes(me as EntityId) && me !== 0;
    if (!mine) return;
    switch (e.type) {
      case 'life.birth': {
        const child = this.nameOfLineage(Number(p.lineage));
        this.push('life', 'good', `${child} is born.`);
        break;
      }
      case 'life.marriage':
        this.push('life', 'good', 'Married.');
        break;
      case 'life.sick':
        this.push('life', 'bad', `Falls ill with ${String(p.illness)}.`);
        break;
      case 'life.recovered':
        this.push('life', 'good', `Recovers from ${String(p.illness)}.`);
        break;
      case 'life.impaired':
        this.push('life', 'bad', 'Is left with a lasting injury.');
        break;
      case 'life.stage':
        this.push('life', 'world', `Enters the ${String(p.stage)} stage of life.`);
        break;
      case 'person.hungry':
        this.push('life', 'bad', 'Goes hungry.');
        break;
      case 'life.bereaved': {
        const cause = e.causes[0];
        const died = cause === undefined ? undefined : this.sim.world.events.get(cause);
        const who =
          died === undefined ? 'a loved one' : this.nameOfLineage(Number(died.payload.lineage));
        this.push('life', 'bad', `Mourns ${who}.`);
        break;
      }
      default:
        break;
    }
  }

  // ---------------------------------------------------------------- the player's hand

  /** Bless (+45% for a year) or withhold the rains (-50% for a year, +2 providence). One year, then back to normal. */
  decree(town: number, kind: 'bless' | 'drought'): boolean {
    const cost = kind === 'bless' ? 1 : 0;
    if (this.providence < cost) return false;
    const permille = kind === 'bless' ? 1450 : 500;
    this.order('world.setHarvest', { permille, town });
    this.resets.push({ tick: this.sim.tick + YEAR, town });
    this.providence += kind === 'bless' ? -1 : 2;
    this.providence = Math.min(5, this.providence);
    const where = town < 0 ? 'every town' : (this.townNames[town] ?? 'a town');
    this.push(
      'world',
      kind === 'bless' ? 'good' : 'bad',
      kind === 'bless'
        ? `A bountiful year is decreed for ${where}.`
        : `The rains are withheld from ${where}.`,
    );
    return true;
  }

  // ---------------------------------------------------------------- reading the world

  towns(): {
    index: number;
    name: string;
    population: number;
    workers: number;
    price: number;
    stock: number;
    yieldPct: number;
    entity: EntityId;
    tile: number;
  }[] {
    const s = summarizeWorld(this.sim.world, this.t);
    const store = this.sim.world.store(this.t.town);
    const byOrdinal = new Map<number, { entity: EntityId; tile: number }>();
    store.forEach((id, i) =>
      byOrdinal.set(store.columns.ordinal[i]!, { entity: id, tile: store.columns.tile[i]! }),
    );
    return s.towns.map((r) => ({
      index: r.index,
      name: this.townNames[r.index] ?? `Town ${r.index}`,
      population: r.population,
      workers: r.workers,
      price: r.price,
      stock: Math.round(r.stock),
      yieldPct: Math.round((r.yield * r.lever) / 10_000),
      entity: byOrdinal.get(r.index)?.entity ?? (0 as EntityId),
      tile: byOrdinal.get(r.index)?.tile ?? 0,
    }));
  }

  /** Living persons of a town, ascending entity id (stable). */
  townPeople(town: number): EntityId[] {
    const w = this.sim.world;
    const persons = w.store(this.t.person);
    const res = w.store(this.t.residence);
    const target = this.townEntity(town);
    const out: EntityId[] = [];
    persons.forEach((id, i) => {
      const hh = persons.columns.household[i]! as EntityId;
      if (res.has(hh) && res.get(hh, 'town') === target) out.push(id);
    });
    return out;
  }

  private townEntity(index: number): number {
    const store = this.sim.world.store(this.t.town);
    let found = 0;
    store.forEach((id, i) => {
      if (store.columns.ordinal[i] === index) found = id;
    });
    return found;
  }

  ageOf(person: EntityId): number {
    const w = this.sim.world;
    const lin = w.store(this.t.vita).get(person, 'lineage') as EntityId;
    return Math.floor(
      (this.sim.tick + EPOCH_TICKS - w.store(this.t.lineage).get(lin, 'birthTick')) / YEAR,
    );
  }

  sexOf(person: EntityId): number {
    const w = this.sim.world;
    return w
      .store(this.t.lineage)
      .get(w.store(this.t.vita).get(person, 'lineage') as EntityId, 'sex');
  }

  linOf(person: EntityId): number {
    return this.sim.world.store(this.t.vita).get(person, 'lineage');
  }

  /** Full description of a living person, or undefined if they are gone. */
  describe(person: EntityId): PersonInfo | undefined {
    const w = this.sim.world;
    const t = this.t;
    const persons = w.store(t.person);
    if (!persons.has(person) || !w.store(t.vita).has(person)) return undefined;
    const vita = w.store(t.vita);
    const lin = vita.get(person, 'lineage');
    const lineage = w.store(t.lineage);
    const age = this.ageOf(person);
    const stage = t.tables.stageOfAge[Math.min(130, age)] ?? 0;
    const hh = persons.get(person, 'household') as EntityId;
    const townEntity = w.store(t.residence).get(hh, 'town');
    const townIdx = w.store(t.town).get(townEntity as EntityId, 'ordinal');
    const minds = w.store(t.mind);
    const psyche = w.store(t.psyche);
    const kin = w.store(t.kin);
    const verbId = t.compiled.verbIds[psyche.get(person, 'lastVerb') - 1];
    const cond = w.store(t.condition);
    const ill = cond.has(person) ? cond.get(person, 'illness') : 0;
    const houses = w.store(t.house);
    const house = lineage.get(lin as EntityId, 'house') as EntityId;
    const surname = houses.has(house) ? (this.life.surnames[houses.get(house, 'name')] ?? '') : '';
    const spouseId = kin.get(person, 'spouse') as EntityId;
    const myMother = lineage.get(lin as EntityId, 'mother');
    const myFather = lineage.get(lin as EntityId, 'father');
    const children: { id: EntityId; name: string; age: number }[] = [];
    const parents: { id: EntityId; name: string }[] = [];
    vita.forEach((id, i) => {
      const l = vita.columns.lineage[i]!;
      if (id === person) return;
      if (l === myMother || l === myFather) parents.push({ id, name: this.nameOfLineage(l) });
      else if (
        lineage.get(l as EntityId, 'mother') === lin ||
        lineage.get(l as EntityId, 'father') === lin
      )
        children.push({ id, name: this.nameOfLineage(l), age: this.ageOf(id) });
    });
    const ledgerBalance = w.store(walletStore).has(hh)
      ? w.store(walletStore).get(hh, 'balance')
      : 0;
    const traits = TRAIT_IDS.map((id) => ({ id: id, value: minds.get(person, id) }));
    const values = VALUE_IDS.map((id) => ({
      id: id,
      value: minds.get(person, `v_${id}`),
    }));
    const geneRow: Record<string, number> = {};
    for (const g of ['intelligence', 'athleticism', 'constitution'])
      geneRow[g] = lineage.get(lin as EntityId, g);
    const practice = ['', 'midwife', 'healer', 'physician'][vita.get(person, 'practice')] ?? '';
    return {
      id: person,
      lin,
      name: this.nameOfLineage(lin),
      sex: lineage.get(lin as EntityId, 'sex'),
      age,
      stage,
      stageLabel: STAGE_LABEL[stage] ?? '',
      town: townIdx,
      townName: this.townNames[townIdx] ?? '',
      surname,
      verb: verbId === undefined ? 'resting' : this.verbName(verbId),
      needs: {
        hunger: persons.get(person, 'hunger'),
        energy: psyche.get(person, 'energy'),
        social: psyche.get(person, 'social'),
        comfort: psyche.get(person, 'comfort'),
        meaning: psyche.get(person, 'meaning'),
        mood: psyche.get(person, 'mood'),
      },
      traits,
      values,
      illness: ill === 0 ? '' : (t.tables.illnessIds[ill - 1] ?? ''),
      impairment: vita.get(person, 'impairment'),
      practice,
      wealth: ledgerBalance,
      spouse:
        spouseId !== 0 && persons.has(spouseId)
          ? { id: spouseId, name: this.nameOfLineage(vita.get(spouseId, 'lineage')) }
          : undefined,
      children: children.sort((a, b) => b.age - a.age).slice(0, 8),
      parents,
      genes: geneRow,
      pregnant: kin.get(person, 'pregnantUntil') > this.sim.tick,
    };
  }

  private verbName(id: string): string {
    const v = this.worldVerbs.get(id);
    return v ?? id;
  }
  private readonly worldVerbs = new Map<string, string>(
    verbs.map((v) => [v.id, v.name.toLowerCase()]),
  );

  // ---------------------------------------------------------------- Life mode (M7): the followed person's week

  /** Verbs open to this person's life stage right now, with their display names (for a choice card). */
  choices(person: EntityId): { id: string; name: string }[] {
    const c = this.t.compiled;
    const stage = this.stageOf(person);
    const bit = 1 << stage;
    return c.verbIds
      .map((id, v) => ({ id, v }))
      .filter(({ v }) => (c.stageMask[v]! & bit) !== 0)
      .map(({ id }) => ({ id, name: this.verbName(id) }));
  }

  /** The person's next weekly decision is the player's (a command: replayable, and the chronicle can say why). */
  choose(person: EntityId, verb: string): void {
    this.order('life.choose', { person, verb });
  }

  /** Every player order goes through here: at the current tick, or right after the last logged one (never earlier). */
  order(type: string, payload: unknown): void {
    const last = this.sim.commandLog().all().at(-1)?.tick ?? 0;
    this.sim.submit(type, payload, Math.max(this.sim.tick, last));
  }

  /** Submits the "back to normal" order of every decree whose year is up. */
  private flushResets(): void {
    for (let k = this.resets.length - 1; k >= 0; k--) {
      const r = this.resets[k]!;
      if (r.tick > this.sim.tick) continue;
      this.order('world.setHarvest', { permille: 1000, town: r.town });
      this.resets.splice(k, 1);
    }
  }

  private stageOf(person: EntityId): number {
    const d = this.describe(person);
    return d === undefined ? 0 : d.stage;
  }

  follow(person: EntityId | 0): void {
    this.followed = person;
    this.followedLin = person === 0 ? 0 : this.linOf(person);
    this.life_log.length = 0;
    if (person !== 0)
      this.push('life', 'world', `You begin to follow ${this.nameOfLineage(this.followedLin)}.`);
  }

  /** The eldest living child of the followed (or last followed) person, if any. */
  heirOf(lin: number): EntityId | 0 {
    const w = this.sim.world;
    const vita = w.store(this.t.vita);
    const lineage = w.store(this.t.lineage);
    let best: EntityId | 0 = 0;
    let bestBirth = Infinity;
    vita.forEach((id, i) => {
      const l = vita.columns.lineage[i]! as EntityId;
      if (lineage.get(l, 'mother') !== lin && lineage.get(l, 'father') !== lin) return;
      const b = lineage.get(l, 'birthTick');
      if (b < bestBirth) {
        bestBirth = b;
        best = id;
      }
    });
    return best;
  }

  /** Random-ish interesting people to follow: a founder, a baby, an elder (deterministic by tick). */
  suggest(kind: 'baby' | 'elder' | 'founder'): EntityId | 0 {
    const w = this.sim.world;
    const vita = w.store(this.t.vita);
    let best: EntityId | 0 = 0;
    let bestScore = -Infinity;
    vita.forEach((id) => {
      const age = this.ageOf(id);
      const score =
        kind === 'baby' ? -age : kind === 'elder' ? age : -Math.abs(age - 30) - id * 1e-6;
      if (score > bestScore) {
        bestScore = score;
        best = id;
      }
    });
    return best;
  }

  goals(): Goal[] {
    const pop = this.population;
    const calm = this.bestCalm;
    return [
      {
        id: 'people',
        label: 'A people that endures',
        value: pop,
        target: 500,
        done: this.year >= GOAL_YEARS ? pop >= 500 : false,
        detail: `${pop} alive (keep at least 500 by year ${GOAL_YEARS})`,
      },
      {
        id: 'medicine',
        label: 'Medicine and clean water',
        value: this.tier,
        target: 3,
        done: this.tier >= 3,
        detail: `${this.tierLabel} (reach "public health")`,
      },
      {
        id: 'dynasty',
        label: 'A long line',
        value: this.maxDescent,
        target: 7,
        done: this.maxDescent >= 7,
        detail: `${this.maxDescent} generations in one family tree (reach 7)`,
      },
      {
        id: 'calm',
        label: 'Years without famine',
        value: calm,
        target: 25,
        done: calm >= 25,
        detail: `longest run without a famine year: ${calm} (reach 25)`,
      },
    ];
  }

  score(): number {
    const done = this.goals().filter((g) => g.done).length;
    return (
      this.population + done * 400 + this.tier * 60 + this.maxDescent * 40 + this.bestCalm * 10
    );
  }

  /** Grain stock per town entity, for the map. */
  biomeAt(tile: number): number {
    return this.sim.world.grid(this.t.tiles).columns.biome[tile] ?? 0;
  }
}

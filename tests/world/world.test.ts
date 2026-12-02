import { Simulation, buildChronicle, generateMap, parseCommandLog, townName } from '@strata/sim';
import { describe, expect, it } from 'vitest';
import { DAY, YEAR, eachDay, loadWorldData, worldCfg, worldDef, worldSim, wsum } from './helpers';

const data = loadWorldData();
describe('world data files', () => {
  it('data/world/*.json validate against the Zod schemas', () => {
    expect(data.terrain.biomes.length).toBeGreaterThan(5);
  });
  it('real terrain yields varied biomes and enough town sites on every tested seed', () => {
    for (let seed = 1; seed <= 12; seed++) {
      const m = generateMap(seed, data);
      expect(new Set(m.biome).size, `seed ${seed} biomes`).toBeGreaterThanOrEqual(5);
      expect(m.towns.length, `seed ${seed} towns`).toBe(data.world.map.towns.count);
    }
  });
});

describe('Milestone 3: initial world', () => {
  it('stores the generated map in the tile grid and founds one town + market per site', () => {
    const s = worldSim(42);
    const map = generateMap(42, data);
    const grid = s.world.grid(s.def.tokens.tiles);
    expect(Array.from(grid.columns.biome)).toEqual(Array.from(map.biome));
    expect(Array.from(grid.columns.fertility)).toEqual(Array.from(map.fertility));
    const m = wsum(s);
    expect(m.towns).toHaveLength(map.towns.length);
    const expected = map.towns.reduce(
      (n, t) =>
        n +
        Math.max(
          data.world.population.minHouseholds,
          Math.floor((t.landPoints * data.world.population.householdsPer1000LandPoints) / 1000),
        ) *
          data.world.population.householdSize,
      0,
    );
    expect(m.population).toBe(expected);
    expect(m.money).toBe(m.created);
    s.world.assertConsistent();
    expect(townName(42, 0, data.names)).toMatch(/^[A-Z]/);
  });
  it('different seeds make different worlds', () => {
    expect(worldSim(1).stateHash()).not.toBe(worldSim(2).stateHash());
  });
});

describe('Milestone 3: seasons and markets', () => {
  it('grain is produced only inside the harvest window and the granary only shrinks otherwise', () => {
    const s = worldSim(42);
    const t = s.def.tokens;
    const stockCol = () => s.world.store(t.inventory).columns.grain!;
    let i = -1;
    s.world.store(t.town).forEachIndex((k) => {
      if (i < 0) i = k;
    });
    let prev = stockCol()[i]!;
    let risesOutside = 0;
    let risesInside = 0;
    eachDay(s, 336 * 3, (d) => {
      const month = Math.floor((d % 336) / 28);
      const cur = stockCol()[i]!;
      if (cur > prev) {
        if (
          month >= data.world.season.harvestStartMonth &&
          month < data.world.season.harvestStartMonth + data.world.season.harvestMonths
        )
          risesInside++;
        else risesOutside++;
      }
      prev = cur;
    });
    expect(risesInside).toBeGreaterThan(30);
    expect(risesOutside).toBe(0);
  });

  it('SEC 15.9: a forced 50% harvest loss still multiplies prices over the following weeks', () => {
    const s = worldSim(42);
    s.advanceUntil(YEAR * 2); // let prices settle
    const base = wsum(s).towns.map((t) => t.price);
    const start = s.tick;
    const winStart = start + data.world.season.harvestStartMonth * 28 * DAY;
    const winEnd = winStart + data.world.season.harvestMonths * 28 * DAY;
    s.submit('world.setHarvest', { permille: 500, town: -1 }, winStart);
    s.submit('world.setHarvest', { permille: 1000, town: -1 }, winEnd);
    s.advanceUntil(winEnd);
    const peaks = base.map((p) => p);
    let weeksTo2x: number[] = base.map(() => -1);
    for (let w = 1; w <= 52; w++) {
      s.advanceTicks(168);
      wsum(s).towns.forEach((t, k) => {
        peaks[k] = Math.max(peaks[k]!, t.price);
        if (weeksTo2x[k] === -1 && t.price >= base[k]! * 2) weeksTo2x[k] = w;
      });
    }
    s.world.assertConsistent();
    const spiked = peaks.filter((p, k) => p >= base[k]! * 3).length;
    expect(spiked).toBeGreaterThanOrEqual(Math.ceil(base.length / 2)); // most towns see a >=3x price spike
    for (const w of weeksTo2x.filter((x) => x !== -1)) expect(w).toBeLessThanOrEqual(40); // within weeks/months, not instantly
    weeksTo2x = [];
  });
});

/** One shared 200-year pass: daily price moves, monthly invariants, climate samples, event log. */
const history = (() => {
  let cache: ReturnType<typeof compute> | undefined;
  function compute() {
    const s = worldSim(42, { log: true });
    const t = s.def.tokens;
    const start = wsum(s);
    const towns = s.world.store(t.town);
    const idx: number[] = [];
    towns.forEachIndex((i) => idx.push(i));
    const price = towns.columns.price;
    const prev = idx.map((i) => price[i]!);
    let worstMove = 0;
    let moneyOk = true;
    let popOk = true;
    let enso = { lo: 2000, hi: 0 };
    for (let day = 1; day <= 336 * 200; day++) {
      s.advanceTicks(DAY);
      for (let k = 0; k < idx.length; k++) {
        const p = price[idx[k]!]!;
        worstMove = Math.max(worstMove, Math.abs(p - prev[k]!) / prev[k]!);
        prev[k] = p;
      }
      if (day % 28 === 0) {
        s.world.assertConsistent();
        const now = wsum(s);
        if (now.money !== start.money) moneyOk = false;
        if (now.population + now.starved !== start.population) popOk = false;
        const e = s.world.resource(t.climate).get('enso');
        enso = { lo: Math.min(enso.lo, e), hi: Math.max(enso.hi, e) };
      }
    }
    const names = wsum(s).towns.map((x) => townName(42, x.index, data.names));
    return {
      s,
      start,
      end: wsum(s),
      worstMove,
      moneyOk,
      popOk,
      enso,
      events: s.world.events.since(0),
      names,
    };
  }
  return () => (cache ??= compute());
})();

describe('Milestone 3: 200 years of history (one shared run)', () => {
  it('SEC 15.9: daily price moves stay within +/-15% in every town for 200 years of normal weather', () => {
    expect(history().worstMove).toBeLessThanOrEqual(0.15);
  });

  it('money is conserved every month, every person is accounted for, and the world does not collapse', () => {
    const h = history();
    expect(h.moneyOk).toBe(true);
    expect(h.popOk).toBe(true);
    expect(h.end.population).toBeGreaterThan(h.start.population * 0.5);
  });

  it('weather: one event per town-year, late frosts at about the configured rate, harvest results chain to weather', () => {
    const { events, end } = history();
    const weather = events.filter((e) => e.type === 'weather.year');
    const results = events.filter((e) => e.type === 'harvest.result');
    const towns = end.towns.length;
    expect(weather).toHaveLength(towns * 200);
    expect(results.length).toBeGreaterThanOrEqual(towns * 199);
    const frosts = weather.filter((e) => e.payload.frost === true).length;
    const expected = (towns * 200 * data.world.weather.frostChancePermille) / 1000;
    expect(frosts).toBeGreaterThan(expected * 0.4);
    expect(frosts).toBeLessThan(expected * 1.8);
    const byId = new Map(weather.map((e) => [e.id, e] as const));
    for (const r of results) {
      const w = byId.get(r.causes[0]!)!;
      expect(w, 'harvest.result must be caused by a weather.year').toBeDefined();
      expect(w.payload.town).toBe(r.payload.town);
    }
    const factors = weather.map((e) => e.payload.permille as number);
    expect(Math.min(...factors)).toBeGreaterThanOrEqual(380);
    expect(Math.max(...factors)).toBeLessThanOrEqual(1400);
  });

  it('ENSO-like cycle: the factor stays within the amplitude, really oscillates, and cycles last 3-7 years', () => {
    const { enso, events } = history();
    const amp = data.world.climate.amplitudePermille;
    expect(enso.lo).toBeGreaterThanOrEqual(1000 - amp);
    expect(enso.hi).toBeLessThanOrEqual(1000 + amp);
    expect(enso.hi - enso.lo).toBeGreaterThan(amp);
    const cycles = events.filter((e) => e.type === 'climate.cycle');
    expect(cycles.length).toBeGreaterThanOrEqual(200 / data.world.climate.maxCycleYears - 1);
    expect(cycles.length).toBeLessThanOrEqual(200 / data.world.climate.minCycleYears + 2);
    for (const c of cycles) {
      expect(c.payload.years as number).toBeGreaterThanOrEqual(data.world.climate.minCycleYears);
      expect(c.payload.years as number).toBeLessThanOrEqual(data.world.climate.maxCycleYears);
    }
  });

  it('every starvation is explained: person.hungry -> person.starved with the same person', () => {
    const { events } = history();
    const byId = new Map(
      events.filter((e) => e.type === 'person.hungry').map((e) => [e.id, e] as const),
    );
    const starved = events.filter((e) => e.type === 'person.starved');
    for (const d of starved) {
      const why = byId.get(d.causes[0]!);
      expect(why?.actors).toEqual(d.actors);
    }
  });

  it('the chronicle is deterministic and tells harvests, frosts and price swings by town name', () => {
    const { events, names } = history();
    const a = buildChronicle(events, names);
    const s2 = worldSim(42, { log: true });
    s2.advanceYears(200);
    expect(buildChronicle(s2.world.events.since(0), names)).toEqual(a);
    const text = a.join('\n');
    expect(a.length).toBeGreaterThan(200);
    expect(text).toContain('Year 1');
    expect(text).toContain('Year 200');
    expect(text).toMatch(/Harvests:/);
    expect(text).toMatch(/late frost/);
    expect(text).toMatch(/grain price climbs/);
    for (const n of names) expect(text).toContain(n);
  });
});

describe('Milestone 3: checks that need their own run', () => {
  it('verify mode (undeclared writes + invariants every tick) passes for 3 years', () => {
    const s = worldSim(42, { verify: true });
    s.advanceYears(3);
    expect(s.tick).toBe(3 * YEAR);
  });
});

describe('Milestone 3: determinism, snapshot, replay', () => {
  const shock = (s: ReturnType<typeof worldSim>): void => {
    s.submit('world.setHarvest', { permille: 500, town: -1 }, YEAR * 2 + 6 * 28 * DAY);
    s.submit('world.setHarvest', { permille: 1000, town: -1 }, YEAR * 2 + 9 * 28 * DAY);
    s.submit('world.setHarvest', { permille: 300, town: 1 }, YEAR * 4 + 6 * 28 * DAY);
    s.submit('world.setHarvest', { permille: 1000, town: 1 }, YEAR * 4 + 9 * 28 * DAY);
  };
  const horizon = YEAR * 8;
  it('same seed + commands -> same hash; snapshot->load->continue and replay agree', () => {
    const a = worldSim(7);
    shock(a);
    a.advanceUntil(horizon);
    const b = worldSim(7);
    shock(b);
    b.advanceUntil(horizon);
    expect(b.stateHash()).toBe(a.stateHash());

    const c = worldSim(7);
    shock(c);
    c.advanceUntil(YEAR * 2 + 7 * 28 * DAY); // mid bad harvest
    const loaded = Simulation.loadSnapshot(worldDef(), c.saveSnapshot(), {
      commands: c.commandLog(),
    });
    expect(loaded.stateHash()).toBe(c.stateHash());
    loaded.advanceUntil(horizon);
    expect(loaded.stateHash()).toBe(a.stateHash());

    const log = parseCommandLog(a.commandLog().toJSON(), worldDef().schema.commands);
    const re = Simulation.replay(worldDef(), worldCfg(7), log.all(), horizon);
    expect(re.stateHash()).toBe(a.stateHash());
  });
  it('rejects invalid harvest commands at submit time', () => {
    const s = worldSim();
    expect(() => s.submit('world.setHarvest', { permille: -1, town: -1 })).toThrow();
    expect(() => s.submit('world.setHarvest', { permille: 500, town: 1.5 })).toThrow();
  });
  it('a command naming a town that does not exist is rejected (logged, nothing changes)', () => {
    const s = worldSim(42, { log: true });
    s.submit('world.setHarvest', { permille: 500, town: 99 }, 1);
    s.advanceTicks(3);
    expect(s.world.events.since(0).some((e) => e.type === 'command.rejected')).toBe(true);
  });
});

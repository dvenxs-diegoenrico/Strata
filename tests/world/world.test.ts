import {
  Simulation,
  buildChronicle,
  generateMap,
  idIndex,
  parseCommandLog,
  townName,
} from '@strata/sim';
import { describe, expect, it } from 'vitest';
import { DAY, YEAR, eachDay, loadWorldData, worldCfg, worldDef, worldSim, wsum } from './helpers';

const data = loadWorldData();
const pop =
  data.world.map.towns.count *
  data.world.population.householdsPerTown *
  data.world.population.householdSize;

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

  it('SEC 15.9: daily price moves stay within +/-15% for 200 years of normal weather (every town)', () => {
    const s = worldSim(42);
    let worst = 0;
    let prev = wsum(s).towns.map((x) => x.price);
    eachDay(s, 336 * 200, () => {
      const cur = wsum(s).towns.map((x) => x.price);
      for (let k = 0; k < cur.length; k++)
        worst = Math.max(worst, Math.abs(cur[k]! - prev[k]!) / prev[k]!);
      prev = cur;
    });
    expect(worst).toBeLessThanOrEqual(0.15);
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

  it('weather: yearly events per town, late frosts happen at about the configured rate, harvest results chain to weather', () => {
    const s = worldSim(42, { log: true });
    s.advanceYears(200);
    const ev = s.world.events.since(0);
    const weather = ev.filter((e) => e.type === 'weather.year');
    const results = ev.filter((e) => e.type === 'harvest.result');
    const towns = wsum(s).towns.length;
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

  it('ENSO-like cycle: factor stays within the amplitude and cycles last 3-7 years', () => {
    const s = worldSim(42, { log: true });
    const amp = data.world.climate.amplitudePermille;
    let lo = 2000;
    let hi = 0;
    for (let m = 0; m < 12 * 100; m++) {
      s.advanceTicks(672);
      const e = s.world.resource(s.def.tokens.climate).get('enso');
      lo = Math.min(lo, e);
      hi = Math.max(hi, e);
    }
    expect(lo).toBeGreaterThanOrEqual(1000 - amp);
    expect(hi).toBeLessThanOrEqual(1000 + amp);
    expect(hi - lo).toBeGreaterThan(amp); // it actually oscillates
    const cycles = s.world.events.since(0).filter((e) => e.type === 'climate.cycle');
    expect(cycles.length).toBeGreaterThanOrEqual(100 / data.world.climate.maxCycleYears - 1);
    expect(cycles.length).toBeLessThanOrEqual(100 / data.world.climate.minCycleYears + 1);
    for (const c of cycles) {
      expect(c.payload.years as number).toBeGreaterThanOrEqual(data.world.climate.minCycleYears);
      expect(c.payload.years as number).toBeLessThanOrEqual(data.world.climate.maxCycleYears);
    }
  });
});

describe('Milestone 3: 200-year history', () => {
  it('money is conserved every month for 200 years and the economy does not collapse', () => {
    const s = worldSim(42);
    const start = wsum(s);
    for (let m = 0; m < 12 * 200; m++) {
      s.advanceTicks(672);
      s.world.assertConsistent();
      const now = wsum(s);
      expect(now.money).toBe(start.money);
      expect(now.population + now.starved).toBe(start.population);
    }
    const end = wsum(s);
    expect(end.population).toBeGreaterThan(start.population * 0.5);
  });

  it('verify mode (undeclared writes + invariants every tick) passes for 3 years', () => {
    const s = worldSim(42, { verify: true });
    s.advanceYears(3);
    expect(s.tick).toBe(3 * YEAR);
  });

  it('the chronicle is deterministic and tells harvests, famines and price swings with causes', () => {
    const run = () => {
      const s = worldSim(42, { log: true });
      s.advanceYears(200);
      const names = wsum(s).towns.map((t) => townName(42, t.index, data.names));
      return buildChronicle(s.world.events.since(0), names);
    };
    const a = run();
    expect(run()).toEqual(a);
    const text = a.join('\n');
    expect(a.length).toBeGreaterThan(200);
    expect(text).toContain('Year 1');
    expect(text).toContain('Year 200');
    expect(text).toMatch(/harvest/i);
    expect(text).toMatch(/late frost/i);
    expect(text).toMatch(/price/i);
    for (const n of [0, 1, 2, 3, 4].map((i) => townName(42, i, data.names)))
      expect(text).toContain(n);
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

import { Simulation, parseCommandLog } from '@strata/sim';
import { describe, expect, it } from 'vitest';
import { econDef, econSim, loadEconomyData, runChecked, summary } from './helpers';

describe('economy data files', () => {
  it('data/economy/*.json validate against the Zod schemas', () => {
    const d = loadEconomyData();
    expect(d.goods.map((g) => g.id)).toContain(d.economy.staple);
  });
});

describe('Milestone 2: initial world', () => {
  it('creates households, persons, a firm and a treasury; money exists only via mint events', () => {
    const s = econSim(42, { log: true });
    const d = loadEconomyData().economy;
    const sum = summary(s);
    expect(sum.population).toBe(d.scenario.households * d.scenario.householdSize);
    expect(sum.households).toBe(d.scenario.households);
    expect(sum.money).toBe(
      d.scenario.households * d.endowment.householdCoins + d.endowment.firmCoins,
    );
    expect(sum.created).toBe(sum.money);
    expect(sum.destroyed).toBe(0);
    expect(sum.price).toBe(d.pricing.initialPrice);
    const minted = s.world.events.since(0).filter((e) => e.type === 'ledger.minted');
    expect(minted.length).toBe(d.scenario.households + 1);
    expect(minted.every((e) => e.label === 'initial endowment')).toBe(true);
    s.world.assertConsistent();
  });
});

describe('Milestone 2: default world is stable (people eat, work, buy)', () => {
  it('500 years: nobody starves, population constant, money conserved every month', () => {
    const s = econSim(42);
    const start = summary(s);
    let minPrice = Infinity;
    let maxPrice = 0;
    runChecked(s, 500, () => {
      const m = summary(s);
      expect(m.starved).toBe(0);
      expect(m.population).toBe(start.population);
      expect(m.money).toBe(start.money); // nothing minted or burned after genesis
      minPrice = Math.min(minPrice, m.price);
      maxPrice = Math.max(maxPrice, m.price);
    });
    const end = summary(s);
    expect(end.created - end.destroyed).toBe(end.money);
    expect(s.tick).toBe(500 * 8064);
    expect(minPrice).toBeGreaterThanOrEqual(1);
    expect(maxPrice).toBeLessThanOrEqual(loadEconomyData().economy.pricing.maxPrice);
    // grain actually moved: the market was used every day
    expect(end.totalUnitsSold).toBeGreaterThan(start.population * 336 * 400);
  });
  it('verify mode (undeclared writes + invariants every tick) passes for 2 years', () => {
    const s = econSim(42, { verify: true });
    s.advanceYears(2);
    expect(summary(s).starved).toBe(0);
  });
  it('different seeds give the same macro outcome here (no randomness yet) but the hash covers seed', () => {
    expect(econSim(1).advanceYears(1).stateHash()).not.toBe(econSim(2).advanceYears(1).stateHash());
  });
});

describe('Milestone 2: determinism, snapshot, replay', () => {
  const shock = (s: ReturnType<typeof econSim>): void => {
    s.submit('economy.setHarvest', { permille: 500 }, 336 * 24 * 2);
    s.submit('economy.setHarvest', { permille: 1000 }, 336 * 24 * 3);
  };
  const horizon = 8064 * 8;
  it('same seed + commands -> same hash; snapshot->load->continue and replay agree', () => {
    const a = econSim(7);
    shock(a);
    a.advanceUntil(horizon);
    const b = econSim(7);
    shock(b);
    b.advanceUntil(horizon);
    expect(b.stateHash()).toBe(a.stateHash());

    const c = econSim(7);
    shock(c);
    c.advanceUntil(8064 * 2 + 3000); // mid-famine
    const loaded = Simulation.loadSnapshot(econDef(), c.saveSnapshot(), {
      commands: c.commandLog(),
    });
    expect(loaded.stateHash()).toBe(c.stateHash());
    loaded.advanceUntil(horizon);
    expect(loaded.stateHash()).toBe(a.stateHash());

    const json = a.commandLog().toJSON();
    const log = parseCommandLog(json, econDef().schema.commands);
    const re = Simulation.replay(
      econDef(),
      { seed: 7, maxEntities: 1024, keepEventLog: false },
      log.all(),
      horizon,
    );
    expect(re.stateHash()).toBe(a.stateHash());
  });
});

describe('Milestone 2: shocks (forced harvest failure)', () => {
  const years = (n: number) => n * 8064;
  const SEASON = 84 * 24;

  it('default world: price settles at the cost-of-production floor once supply is ample', () => {
    const s = econSim(42);
    s.advanceYears(2);
    expect(summary(s).price).toBe(loadEconomyData().economy.pricing.minPrice);
  });

  it('a bad season (50% harvest for 84 days) spikes the price without killing anyone, then recovers', () => {
    const s = econSim(42);
    s.advanceUntil(years(2));
    const floor = summary(s).price;
    s.submit('economy.setHarvest', { permille: 500 }, years(2));
    s.submit('economy.setHarvest', { permille: 1000 }, years(2) + SEASON);
    let peak = floor;
    // The granary refills at only the ~10% surplus (~20 grain/day), so full recovery takes years.
    for (let w = 0; w < 52 * 6; w++) {
      s.advanceTicks(168);
      peak = Math.max(peak, summary(s).price);
    }
    s.world.assertConsistent();
    const end = summary(s);
    expect(peak).toBeGreaterThanOrEqual(Math.ceil(floor * 1.5)); // visible price signal
    expect(end.starved).toBe(0);
    expect(end.price).toBe(floor); // fully recovered
  });

  it('a lost year (50% harvest for a year): price multiplies, people starve, money conserved, history explainable', () => {
    const s = econSim(42, { log: true });
    s.advanceUntil(years(3));
    const before = summary(s);
    s.submit('economy.setHarvest', { permille: 500 }, years(3));
    s.submit('economy.setHarvest', { permille: 1000 }, years(4));
    let peak = before.price;
    let prev = before.price;
    for (let w = 0; w < 52 * 3; w++) {
      s.advanceTicks(168);
      const p = summary(s).price;
      peak = Math.max(peak, p);
      // sticky quotes: weekly move bounded by the step (or 1 unit at low prices)
      expect(Math.abs(p - prev)).toBeLessThanOrEqual(Math.max(1, Math.floor((prev * 8) / 100)));
      prev = p;
    }
    const after = summary(s);
    s.world.assertConsistent();
    expect(peak).toBeGreaterThanOrEqual(before.price * 4); // famine is readable in the price
    expect(after.starved).toBeGreaterThan(0);
    expect(after.population).toBe(before.population - after.starved);
    expect(after.population).toBeGreaterThan(0);
    expect(after.money).toBe(before.money); // estates swept to the treasury, nothing vanished
    expect(after.price).toBeLessThan(peak); // and it eases once the granary refills

    const ev = s.world.events.since(0);
    const starved = ev.find((e) => e.type === 'person.starved')!;
    const hungry = ev.find((e) => e.id === starved.causes[0])!;
    expect(hungry.type).toBe('person.hungry');
    expect(hungry.actors).toEqual(starved.actors);
    expect(hungry.tick).toBeLessThan(starved.tick);
    expect(ev.some((e) => e.type === 'economy.harvest_changed')).toBe(true);
  });

  it('after the harvest returns, survivors stay fed for 30 more years', () => {
    const s = econSim(42);
    s.submit('economy.setHarvest', { permille: 500 }, years(1));
    s.submit('economy.setHarvest', { permille: 1000 }, years(2));
    s.advanceUntil(years(4)); // let the dust settle
    const settled = summary(s);
    runChecked(s, 30);
    const end = summary(s);
    expect(end.starved).toBe(settled.starved);
    expect(end.population).toBe(settled.population);
    expect(end.population).toBeGreaterThan(0);
  });

  it('rejects an invalid shock command at submit time', () => {
    const s = econSim();
    expect(() => s.submit('economy.setHarvest', { permille: -1 })).toThrow();
    expect(() => s.submit('economy.setHarvest', { permille: 1.5 })).toThrow();
  });
});

import { describe, expect, it } from 'vitest';
import { Game, YEAR } from './game';

const lever = (g: Game, town: number): number => {
  const towns = g.sim.world.store(g.t.town);
  let v = -1;
  towns.forEach((_, i) => {
    if (towns.columns.ordinal[i] === town) v = towns.columns.lever[i]!;
  });
  return v;
};
const now = () => 0;

describe('demo Game: player orders', () => {
  it('a decree lasts exactly one year, and other orders still work meanwhile', () => {
    const g = new Game(42, 'gentle');
    g.advance(10 * 24, 1e12, now);
    const start = g.tick;
    expect(g.decree(0, 'drought')).toBe(true);
    g.advance(24, 1e12, now);
    expect(lever(g, 0)).toBe(500);
    // used to throw: the decree's reset was logged a year ahead, so any later command "preceded" it
    const person = g.townPeople(0)[0]!;
    expect(() => g.choose(person, 'rest')).not.toThrow();
    expect(g.decree(1, 'bless')).toBe(true);
    g.advance(YEAR - 24 - 1, 1e12, now);
    expect(g.tick).toBe(start + YEAR - 1);
    expect(lever(g, 0)).toBe(500); // still in force one tick before its year is up
    g.advance(2, 1e12, now);
    expect(lever(g, 0)).toBe(1000); // back to normal exactly at start + YEAR
    const log = g.sim.commandLog().all();
    for (let k = 1; k < log.length; k++)
      expect(log[k]!.tick).toBeGreaterThanOrEqual(log[k - 1]!.tick);
  });

  it('choices follow the life stage and choose() reaches the sim', () => {
    const g = new Game(7, 'gentle');
    g.advance(3 * 24, 1e12, now);
    const person = g.townPeople(0)[0]!;
    const ids = g.choices(person).map((c) => c.id);
    expect(ids.length).toBeGreaterThan(3);
    expect(ids).not.toContain('play'); // an adult founder: play is for infants and children
    const seen: string[] = [];
    g.onEvents = (evs) => {
      for (const e of evs) if (e.actors[0] === person) seen.push(e.type);
    };
    g.choose(person, ids.includes('pray') ? 'pray' : ids[0]!);
    g.advance(8 * 24, 1e12, now);
    expect(seen).toContain('mind.chosen');
  });
});

import { describe, expect, it } from 'vitest';
import { idIndex } from '../kernel/entity/entityId';
import { houseOfChild } from './houses';
import { col, genesisTestWorld } from './testWorld';

const w = genesisTestWorld(42);
const lin = w.world.store(w.lt.lineage);
const house = w.world.store(w.lt.house);

describe('houses', () => {
  it('houseOfChild follows the line rule and falls back to the known parent', () => {
    let hit = 0;
    lin.forEach((_id, i) => {
      const m = col(lin, 'mother')[i]!;
      const f = col(lin, 'father')[i]!;
      if (m === 0) return;
      hit++;
      expect(houseOfChild(lin, m, f, 'patrilineal')).toBe(col(lin, 'house')[idIndex(f)]);
      expect(houseOfChild(lin, m, f, 'matrilineal')).toBe(col(lin, 'house')[idIndex(m)]);
      expect(houseOfChild(lin, m, 0, 'patrilineal')).toBe(col(lin, 'house')[idIndex(m)]);
      expect(houseOfChild(lin, 0, f, 'matrilineal')).toBe(col(lin, 'house')[idIndex(f)]);
      expect(col(lin, 'house')[i]).toBe(col(lin, 'house')[idIndex(f)]);
    });
    expect(hit).toBeGreaterThan(0);
    expect(houseOfChild(lin, 0, 0, 'patrilineal')).toBe(0);
  });
  it('every house has a live founder record that names it', () => {
    house.forEach((hid, i) => {
      const f = col(house, 'founder')[i]!;
      expect(lin.has(f)).toBe(true);
      expect(col(lin, 'house')[idIndex(f)]).toBe(hid);
    });
  });
});

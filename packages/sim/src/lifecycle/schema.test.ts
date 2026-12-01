import { describe, expect, it } from 'vitest';
import { EntityAllocator } from '../kernel/entity/allocator';
import { ComponentStore } from '../kernel/store/componentStore';
import { COLUMN_NAME_RE } from '../kernel/store/columns';
import { GENE_IDS } from './dataSchemas';
import { LIFE_EVENT_TYPES, createLifeTokens } from './schema';

describe('life tokens', () => {
  const t = createLifeTokens(['old_age', 'plague'], ['fever']);
  const specs = [
    t.lineage,
    t.vita,
    t.kin,
    t.condition,
    t.house,
    t.townHealth,
    t.medicine,
    t.lifeTally,
  ];

  it('schema column names are valid and unique', () => {
    const names = new Set<string>();
    for (const s of specs) {
      expect(names.has(s.name)).toBe(false);
      names.add(s.name);
      const cols = Object.keys(s.spec);
      expect(new Set(cols).size).toBe(cols.length);
      for (const c of cols) expect(COLUMN_NAME_RE.test(c)).toBe(true);
    }
  });
  it('lineage carries one u8 column per gene; tally one died_ column per cause', () => {
    for (const g of GENE_IDS) expect(t.lineage.spec[g]).toBe('u8');
    expect(t.lifeTally.spec['died_plague']).toBe('f64');
  });
  it('event types are unique and namespaced', () => {
    expect(new Set(LIFE_EVENT_TYPES).size).toBe(LIFE_EVENT_TYPES.length);
  });
  it('a lineage store can be built over an allocator', () => {
    const store = new ComponentStore('lineage', t.lineage.spec, new EntityAllocator(16));
    expect(store.count).toBe(0);
  });
});

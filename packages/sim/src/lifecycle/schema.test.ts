import { describe, expect, it } from 'vitest';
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
  it('lineage carries one u8 column per gene; tally one died_/sick_ column per id', () => {
    for (const g of GENE_IDS) expect(t.lineage.spec[g]).toBe('u8');
    for (const c of ['died_old_age', 'died_plague', 'sick_fever'])
      expect(t.lifeTally.spec[c]).toBe('f64');
  });
  it('pins overflow-sensitive dtypes', () => {
    expect(t.lineage.spec['cause']).toBe('u8');
    expect(t.lineage.spec['sex']).toBe('u8');
    expect(t.house.spec['name']).toBe('u16');
    expect(t.house.spec['members']).toBe('u16');
    expect(t.house.spec['peakMembers']).toBe('u16');
    expect(t.townHealth.spec['careCapacity']).toBe('u16');
    expect(t.condition.spec['onset']).toBe('f64');
    expect(t.condition.spec['since']).toBe('f64');
  });
  it('event types are exactly the brief list', () => {
    expect([...LIFE_EVENT_TYPES]).toEqual([
      'person.died',
      'life.birth',
      'life.marriage',
      'life.stage',
      'life.sick',
      'life.recovered',
      'life.impaired',
      'life.houseExtinct',
      'life.techTier',
      'life.capBlocked',
      'life.bereaved',
    ]);
  });
});

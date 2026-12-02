import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { describe, expect, it } from 'vitest';
import { lifeDef, loadWorldData } from '../mind/helpers';
import { lineageDef } from './helpers';
import {
  createWorldDefinition,
  DEATH_EVENT_TYPES,
  LIFE_EVENT_TYPES,
  lineageSchema,
} from '@strata/sim';

/**
 * Pipeline of spec 5.8. Deviation, deliberate: the lineage world swaps three shared M3 systems for lineage variants
 * so dependants are fed (commit 8f6ed3b): `life.census` for `world.census`, `life.wages` for `world.wages`,
 * `life.market` for `world.market`, and adds `life.hunger` (kills through killPerson). The spec names
 * are the same stages in the same slots.
 */
const SPEC_ORDER = [
  'world.climate',
  'world.weather',
  'life.aging',
  'mind.needs',
  'mind.decide',
  'life.census',
  'world.production',
  'life.wages',
  'life.market',
  'life.hunger',
  'life.medicine',
  'life.conditions',
  'life.mortality',
  'life.courtship',
  'life.births',
  'world.prices',
  'mind.opinions',
  'life.houses',
];

describe('lineage definition (M5 task 15)', () => {
  const def = lineageDef();

  it('builds, with the systems in the spec order', () => {
    expect(def.systems.map((s) => s.name)).toEqual(SPEC_ORDER);
  });

  it('registers every event type the lifecycle code emits', () => {
    const registered = new Set(lineageSchema(def.tokens).eventTypes);
    for (const t of [...LIFE_EVENT_TYPES, ...DEATH_EVENT_TYPES])
      expect(registered.has(t)).toBe(true);
    const root = join(import.meta.dirname, '..', '..', 'packages', 'sim', 'src', 'lifecycle');
    const dir = join(root, 'systems');
    const files = [
      ...readdirSync(dir).map((f) => join(dir, f)),
      ...readdirSync(root).map((f) => join(root, f)),
    ].filter((f) => f.endsWith('.ts') && !f.endsWith('.test.ts'));
    const emitted = new Set<string>();
    for (const f of files)
      for (const m of readFileSync(f, 'utf8').matchAll(/type: '([a-z]+\.[A-Za-z]+)'/g))
        emitted.add(m[1]!);
    expect(emitted.size).toBeGreaterThan(10);
    for (const t of emitted) expect(registered.has(t), t).toBe(true);
  });

  it('the schema built by the lineage definition has the same stores, resources and events as lineageSchema', () => {
    const s = lineageSchema(def.tokens);
    expect(def.schema.stores?.map((x) => x.name)).toEqual(s.stores.map((x) => x.name));
    expect(def.schema.resources?.map((x) => x.name)).toEqual(s.resources.map((x) => x.name));
    expect(def.schema.eventTypes).toEqual(s.eventTypes);
  });

  it('leaves the M3 and M4 definitions without any lifecycle system or store', () => {
    for (const d of [lifeDef(), createWorldDefinition(loadWorldData())]) {
      expect(d.systems.some((s) => s.name.startsWith('life.'))).toBe(false);
      expect(d.schema.stores?.some((x) => x.name.startsWith('life.'))).toBe(false);
    }
    expect(lifeDef().systems.map((s) => s.name)).toContain('mind.decide');
  });
});

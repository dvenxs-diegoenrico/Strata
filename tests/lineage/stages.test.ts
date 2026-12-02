import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import type { EntityId } from '@strata/sim';
import { describe, expect, it } from 'vitest';
import { YEAR, lineageSim } from './helpers';

const people = join(import.meta.dirname, '..', '..', 'data', 'people');
const read = (f: string) =>
  JSON.parse(readFileSync(join(people, f), 'utf8')) as Record<string, unknown>[];

describe('life-stage verbs', () => {
  it('verbs.lineage.json is verbs.json plus stage filters and the child verbs', () => {
    const base = read('verbs.json');
    const lin = read('verbs.lineage.json');
    for (const v of base) {
      const copy = { ...(lin.find((x) => x.id === v.id) ?? {}) };
      delete copy.stages;
      expect(copy).toEqual(v);
    }
    expect(lin.map((v) => v.id)).toEqual(expect.arrayContaining(['play', 'learn', 'chore']));
  });

  it('no person of a non-working stage is ever employed, on any day (decide, census, wages, mortality)', () => {
    const s = lineageSim(42);
    const t = s.def.tokens;
    const works = s.def.tokens.life.lifecycle.stages.map((st) => st.works);
    const persons = s.world.store(t.person);
    const vita = s.world.store(t.vita);
    const lin = s.world.store(t.lineage);
    const psyche = s.world.store(t.psyche);
    const workVerb = t.compiled.works;
    let checked = 0;
    let workingVerbChildren = 0;
    for (let day = 0; day < 336 * 4; day++) {
      s.advanceDays(1);
      vita.forEach((id, i) => {
        const age = Math.floor(
          (s.tick + 100 * YEAR - lin.get(vita.columns.lineage[i]! as EntityId, 'birthTick')) / YEAR,
        );
        const stage = t.tables.stageOfAge[Math.min(age, t.tables.stageOfAge.length - 1)]!;
        if (works[stage]) return;
        checked++;
        const last = psyche.get(id, 'lastVerb');
        if (last > 0 && workVerb[last - 1] === 1) workingVerbChildren++;
        expect(persons.get(id, 'employed'), `stage ${stage} age ${age} tick ${s.tick}`).toBe(0);
      });
    }
    expect(checked).toBeGreaterThan(10_000);
    // a child may still choose a working verb (help, pray); it just never makes them a worker
    expect(workingVerbChildren).toBeGreaterThan(0);
  }, 300_000);

  it('children never work or quarrel; adults never play', () => {
    const s = lineageSim(4);
    s.advanceYears(8);
    const t = s.def.tokens;
    const ids = t.compiled.verbIds;
    const work = ids.indexOf('work') + 1;
    const quarrel = ids.indexOf('quarrel') + 1;
    const play = ids.indexOf('play') + 1;
    const psyche = s.world.store(t.psyche);
    const vita = s.world.store(t.vita);
    const lin = s.world.store(t.lineage);
    let kids = 0;
    vita.forEach((id, i) => {
      const age = Math.floor(
        (s.tick + 100 * YEAR - lin.get(vita.columns.lineage[i]! as EntityId, 'birthTick')) / YEAR,
      );
      const v = psyche.get(id, 'lastVerb');
      if (age < 13) {
        kids++;
        expect(v).not.toBe(work);
        expect(v).not.toBe(quarrel);
      } else if (age >= 18) expect(v).not.toBe(play);
    });
    expect(kids).toBeGreaterThan(50);
  }, 120_000);
});

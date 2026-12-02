import { idIndex } from '../../kernel/entity/entityId';
import type { System } from '../../kernel/pipeline/system';
import type { WorldTokens } from '../schema';

/** Daily head count per town (workers and population), used by production, wages and prices. */
export function censusSystem(t: WorldTokens): System {
  return {
    name: 'world.census',
    cadence: 'day',
    reads: [t.person, t.residence],
    writes: [t.town],
    streams: [],
    run(ctx) {
      const towns = ctx.store(t.town);
      const persons = ctx.store(t.person);
      const { workers, population } = towns.columns;
      const { household, employed } = persons.columns;
      const { town: home } = ctx.store(t.residence).columns;
      towns.forEachIndex((i) => {
        workers[i] = 0;
        population[i] = 0;
      });
      persons.forEachIndex((i) => {
        const ti = idIndex(home[idIndex(household[i]!)]!);
        population[ti]!++;
        if (employed[i] === 1) workers[ti]!++;
      });
    },
  };
}

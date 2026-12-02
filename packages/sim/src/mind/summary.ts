import type { World } from '../kernel/world/world';
import type { LifeTokens } from './definition';

export interface MindSummary {
  readonly population: number;
  readonly decisions: number;
  readonly candidatesMax: number;
  readonly verbs: readonly { readonly id: string; readonly name: string; readonly count: number }[];
  readonly gifts: number;
  readonly giftCoins: number;
  readonly refused: number;
  readonly friendships: number;
  readonly rivalries: number;
  readonly meanMood: number;
  readonly employedShare: number;
}

/** Read-only dashboard numbers for CLI and tests (integer arithmetic; counts are cumulative since tick 0). */
export function summarizeMind(world: World, t: LifeTokens): MindSummary {
  const tally = world.resource(t.tally);
  const psyche = world.store(t.psyche);
  const employed = world.store(t.person).columns.employed;
  let mood = 0;
  let working = 0;
  psyche.forEachIndex((i) => {
    mood += psyche.columns.mood![i]!;
    working += employed[i]!;
  });
  const n = psyche.count;
  return {
    population: n,
    decisions: tally.get('decisions'),
    candidatesMax: tally.get('candidatesMax'),
    verbs: t.compiled.data.verbs.map((v) => ({
      id: v.id,
      name: v.name,
      count: tally.get(`chose_${v.id}`),
    })),
    gifts: tally.get('gifts'),
    giftCoins: tally.get('giftCoins'),
    refused: tally.get('refused'),
    friendships: tally.get('friendships'),
    rivalries: tally.get('rivalries'),
    meanMood: n === 0 ? 0 : Math.trunc(mood / n),
    employedShare: n === 0 ? 0 : Math.trunc((working * 1000) / n),
  };
}

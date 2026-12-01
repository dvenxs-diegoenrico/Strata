import type { System } from '../../kernel/pipeline/system';
import type { CompiledMind } from '../compiled';
import { fadeOpinions } from '../opinions';
import type { MindTokens } from '../schema';

/** Weekly: feelings about others fade toward neutral and forget people who are gone. */
export function opinionsSystem(c: CompiledMind, t: MindTokens): System {
  return {
    name: 'mind.opinions',
    cadence: 'week',
    reads: [],
    writes: [t.psyche],
    streams: [],
    run(ctx) {
      const psyche = ctx.store(t.psyche);
      const fade = c.data.params.opinion.fadePerWeek;
      psyche.forEachIndex((i) => fadeOpinions(psyche.columns, i, fade, (id) => psyche.has(id)));
    },
  };
}

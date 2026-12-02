import { z } from 'zod';
import { defineCommand } from '../kernel/commands/command';
import type { WorldTokens } from './schema';

/** Forces the harvest factor (per-mille of normal) for one town (index) or all towns (-1): famine / bumper-crop lever. */
export const setHarvestCommand = (t: WorldTokens) =>
  defineCommand({
    type: 'world.setHarvest',
    schema: z.object({
      permille: z.number().int().min(0).max(2000),
      town: z.number().int().min(-1).max(255),
    }),
    apply(world, p, cause) {
      const towns = world.store(t.town);
      const { lever, ordinal } = towns.columns;
      let hit = 0;
      towns.forEachIndex((i) => {
        if (p.town === -1 || ordinal[i] === p.town) {
          lever[i] = p.permille;
          hit++;
        }
      });
      if (hit === 0) return { ok: false, reason: `no town with index ${p.town}` };
      world.events.emit({
        type: 'world.harvest_changed',
        causes: [cause],
        payload: { town: p.town, permille: p.permille },
      });
      return { ok: true };
    },
  });

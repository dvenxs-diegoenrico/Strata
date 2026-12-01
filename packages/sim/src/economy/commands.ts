import { z } from 'zod';
import { defineCommand } from '../kernel/commands/command';
import type { EconomyTokens } from './schema';

/** Forces the harvest factor (per-mille of normal) — the famine / bumper-crop lever for tests and Lab mutators. */
export const setHarvestCommand = (t: EconomyTokens) =>
  defineCommand({
    type: 'economy.setHarvest',
    schema: z.object({ permille: z.number().int().min(0).max(2000) }),
    apply(world, p, cause) {
      const econ = world.resource(t.economy);
      const previous = econ.get('harvestPermille');
      econ.set('harvestPermille', p.permille);
      world.events.emit({
        type: 'economy.harvest_changed',
        causes: [cause],
        payload: { permille: p.permille, previous },
      });
      return { ok: true };
    },
  });

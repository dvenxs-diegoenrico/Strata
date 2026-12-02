import { z } from 'zod';
import { defineCommand } from '../kernel/commands/command';
import type { EntityId } from '../kernel/entity/entityId';
import type { EventId } from '../kernel/events/event';
import type { SimDefinition } from '../kernel/simulation';
import { defineResource } from '../kernel/world/tokens';
import type { MindData } from '../mind/dataSchemas';
import type { DecideOverride } from '../mind/systems/decide';
import type { WorldData } from '../world/dataSchemas';
import type { HarvestCauses } from '../world/systems/production';
import { lineageInit, lineageSystems } from './definition';
import type { LifeData } from './lifeData';
import { createLineageTokens, lineageSchema } from './tokens';
import type { LineageTokens } from './tokens';

/** Town ordinals that can carry a harvest order (the map makes at most this many towns; extra towns get no link). */
export const ORDER_SLOTS = 16;
const orderCol = (ordinal: number): string => `o${ordinal}`;
const orderTickCol = (ordinal: number): string => `t${ordinal}`;
/** An order explains the harvests reported within a year of it (one growing season), not every harvest after. */
const ORDER_REACH_TICKS = 8064;

/**
 * Milestone 7 groundwork: the lineage world plus the player's hand.
 *
 * - `life.choose { person, verb }`: the next weekly decision of that person is the verb the player picked (one pending
 *   order at a time, the life being lived). The AI still rolls its own choice first (randomness shifts only through
 *   the ordered verb's own effects); the decision emits `mind.chosen` (or `mind.choice_refused` when the verb is not open to their life stage),
 *   caused by the command.
 * - `world.setHarvest` here also remembers the order per town, and that town's next harvest report lists it as a
 *   cause, so a chronicle can say "your order -> a poor harvest -> grain prices -> hunger".
 *
 * Own schema and pipeline signature: the lineage world, its snapshots and goldens are untouched.
 */
export function createPlayerTokens() {
  const orders: Record<string, 'f64'> = {};
  for (let k = 0; k < ORDER_SLOTS; k++) {
    orders[orderCol(k)] = 'f64';
    orders[orderTickCol(k)] = 'f64';
  }
  return {
    /** One pending life order: who (entity id, 0 = none), which verb (index + 1) and the command event behind it. */
    choice: defineResource('player_choice', { person: 'f64', verb: 'u8', cause: 'f64' } as const),
    /** Per town ordinal: the latest harvest order event id (0 = none) and its tick; cited by harvests within a year. */
    orders: defineResource('player_orders', orders),
  };
}
export type PlayerTokens = ReturnType<typeof createPlayerTokens>;
export type PlayableTokens = LineageTokens & PlayerTokens;
export const PLAYER_EVENT_TYPES = [
  'mind.chosen',
  'mind.choice_refused',
  'player.choice_queued',
] as const;

export const chooseCommand = (t: PlayableTokens) =>
  defineCommand({
    type: 'life.choose',
    schema: z.object({ person: z.number().int().nonnegative(), verb: z.string().min(1) }),
    apply(world, p, cause) {
      if (!world.store(t.psyche).has(p.person))
        return { ok: false, reason: `person ${p.person} is not alive` };
      const v = t.compiled.verbIds.indexOf(p.verb);
      if (v < 0) return { ok: false, reason: `unknown verb ${p.verb}` };
      const choice = world.resource(t.choice);
      choice.set('person', p.person);
      choice.set('verb', v + 1);
      const queued = world.events.emit({
        type: 'player.choice_queued',
        actors: [p.person as EntityId],
        causes: [cause],
        payload: { verb: p.verb },
      });
      choice.set('cause', queued);
      return { ok: true };
    },
  });

/** world.setHarvest that also records the order per town so the harvest report can cite it. */
export const orderHarvestCommand = (t: PlayableTokens) =>
  defineCommand({
    type: 'world.setHarvest',
    schema: z.object({
      permille: z.number().int().min(0).max(2000),
      town: z.number().int().min(-1).max(255),
    }),
    apply(world, p, cause) {
      const towns = world.store(t.town);
      const { lever, ordinal } = towns.columns;
      const hits: number[] = [];
      towns.forEachIndex((i) => {
        if (p.town === -1 || ordinal[i] === p.town) {
          lever[i] = p.permille;
          hits.push(ordinal[i]!);
        }
      });
      if (hits.length === 0) return { ok: false, reason: `no town with index ${p.town}` };
      const changed = world.events.emit({
        type: 'world.harvest_changed',
        causes: [cause],
        payload: { town: p.town, permille: p.permille },
      });
      const orders = world.resource(t.orders);
      for (const o of hits) {
        if (o >= ORDER_SLOTS) continue;
        orders.set(orderCol(o), changed);
        orders.set(orderTickCol(o), world.clock.tick);
      }
      return { ok: true };
    },
  });

function choiceOverride(t: PlayableTokens): DecideOverride {
  return {
    reads: [],
    writes: [t.choice],
    take(ctx, person) {
      const choice = ctx.resource(t.choice);
      if (choice.get('person') !== person || choice.get('verb') === 0) return undefined;
      const order = { verb: choice.get('verb') - 1, cause: choice.get('cause') };
      choice.set('person', 0);
      choice.set('verb', 0);
      choice.set('cause', 0);
      return order;
    },
  };
}

function harvestOrders(t: PlayableTokens): HarvestCauses {
  return {
    reads: [t.orders],
    causes(ctx, ordinal) {
      if (ordinal >= ORDER_SLOTS) return [];
      const orders = ctx.resource(t.orders);
      const id = orders.get(orderCol(ordinal));
      return id > 0 && ctx.tick - orders.get(orderTickCol(ordinal)) <= ORDER_REACH_TICKS
        ? [id as EventId]
        : [];
    },
  };
}

export function createPlayableDefinition(
  data: WorldData,
  mind: MindData,
  life: LifeData,
): SimDefinition<PlayableTokens> {
  const t: PlayableTokens = { ...createLineageTokens(data, mind, life), ...createPlayerTokens() };
  const base = lineageSchema(t, PLAYER_EVENT_TYPES);
  return {
    schema: {
      ...base,
      resources: [...base.resources, t.choice, t.orders],
      commands: [orderHarvestCommand(t), chooseCommand(t)],
    },
    systems: lineageSystems(t, data, life, {
      decide: choiceOverride(t),
      harvest: harvestOrders(t),
    }),
    init: lineageInit(t, data, life),
    tokens: t,
  };
}

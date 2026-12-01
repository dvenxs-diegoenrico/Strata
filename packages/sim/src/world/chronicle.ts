import { CAL } from '../kernel/clock/calendar';
import type { GameEvent } from '../kernel/events/event';

/**
 * Builds a readable history from the event log: yearly harvests (with late frosts), price swings,
 * starvation, rain-cycle changes and (in the life world) a yearly count of gifts, friendships and rivalries. Pure function of the events and the town names.
 */
export function buildChronicle(
  events: readonly GameEvent[],
  townNames: readonly string[],
): string[] {
  const nameOf = (i: unknown): string => townNames[Number(i)] ?? `Town ${String(i)}`;
  const byId = new Map<number, GameEvent>();
  for (const e of events) if (e.type === 'weather.year') byId.set(e.id, e);
  const years = new Map<number, GameEvent[]>();
  for (const e of events) {
    const y = Math.floor(e.tick / CAL.hoursPerYear) + 1;
    const list = years.get(y);
    if (list === undefined) years.set(y, [e]);
    else list.push(e);
  }
  const lines: string[] = [];
  for (const y of [...years.keys()].sort((a, b) => a - b)) {
    const evs = years.get(y)!;
    const harvests = evs.filter((e) => e.type === 'harvest.result');
    const notes: string[] = [];
    let starved = 0;
    let gifts = 0;
    let friendships = 0;
    let rivalries = 0;
    for (const e of evs) {
      if (e.type === 'market.price_spike') {
        const mult = 2 ** Number(e.payload.level);
        notes.push(
          `${nameOf(e.payload.town)}: grain price climbs to ${String(e.payload.price)} (at least ${mult}x the cost floor)`,
        );
      } else if (e.type === 'market.price_normalised') {
        notes.push(
          `${nameOf(e.payload.town)}: grain price eases back to ${String(e.payload.price)}`,
        );
      } else if (e.type === 'person.starved') starved++;
      else if (e.type === 'mind.gift') gifts++;
      else if (e.type === 'mind.friendship') friendships++;
      else if (e.type === 'mind.rivalry') rivalries++;
      else if (e.type === 'climate.cycle')
        notes.push(`a new ${String(e.payload.years)}-year rain cycle begins`);
      else if (e.type === 'world.harvest_changed')
        notes.push(
          `harvests forced to ${Number(e.payload.permille) / 10}% (${Number(e.payload.town) < 0 ? 'all towns' : nameOf(e.payload.town)})`,
        );
    }
    if (starved > 0) notes.push(`${starved} ${starved === 1 ? 'person' : 'people'} starved`);
    const social: string[] = [];
    if (gifts > 0) social.push(`${gifts} neighbourly gifts`);
    if (friendships > 0) social.push(`${friendships} friendships formed`);
    if (rivalries > 0) social.push(`${rivalries} rivalries began`);
    if (social.length > 0) notes.push(`social life: ${social.join(', ')}`);
    if (harvests.length === 0 && notes.length === 0) continue;
    lines.push(`Year ${y}`);
    if (harvests.length > 0) {
      const parts = harvests.map((h) => {
        const frost = h.causes.some((c) => byId.get(c)?.payload.frost === true);
        return `${nameOf(h.payload.town)} ${Math.round(Number(h.payload.permille) / 10)}%${frost ? ' (late frost)' : ''}`;
      });
      lines.push(`  Harvests: ${parts.join(', ')}`);
    }
    for (const n of notes) lines.push(`  ! ${n}`);
  }
  return lines;
}

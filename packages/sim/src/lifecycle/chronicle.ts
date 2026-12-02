import { CAL } from '../kernel/clock/calendar';
import type { GameEvent } from '../kernel/events/event';

/** A year with at least this many famine deaths is called out as a famine year. */
const FAMINE_YEAR_DEATHS = 3;

const plural = (n: number, one: string, many: string): string => `${n} ${n === 1 ? one : many}`;

interface Year {
  births: number;
  twins: number;
  deaths: number;
  marriages: number;
  causes: Map<string, number>;
  notes: string[];
}

/**
 * The lineage world's history from the event log, one block per year: births, deaths by cause, marriages,
 * famine years, houses that ended and medicine tier changes. Pure function of the events (and so of the seed).
 */
export function buildLineageChronicle(events: readonly GameEvent[]): string[] {
  const years = new Map<number, Year>();
  const yearOf = (tick: number): Year => {
    const y = Math.floor(tick / CAL.hoursPerYear) + 1;
    let rec = years.get(y);
    if (rec === undefined) {
      rec = { births: 0, twins: 0, deaths: 0, marriages: 0, causes: new Map(), notes: [] };
      years.set(y, rec);
    }
    return rec;
  };
  for (const e of events) {
    if (e.type === 'life.birth') {
      const y = yearOf(e.tick);
      y.births++;
      if (e.payload.twins === true) y.twins++;
    } else if (e.type === 'person.died') {
      const y = yearOf(e.tick);
      y.deaths++;
      const c = String(e.payload.causeId ?? e.payload.cause ?? 'unknown');
      y.causes.set(c, (y.causes.get(c) ?? 0) + 1);
    } else if (e.type === 'life.marriage') yearOf(e.tick).marriages++;
    else if (e.type === 'life.houseExtinct') yearOf(e.tick).notes.push(e.label);
    else if (e.type === 'life.techTier')
      yearOf(e.tick).notes.push(
        `medical knowledge ${Number(e.payload.to) > Number(e.payload.from) ? 'rises' : 'falls'}: tier ${String(e.payload.from)} to ${String(e.payload.to)}`,
      );
  }
  const lines: string[] = [];
  for (const n of [...years.keys()].sort((a, b) => a - b)) {
    const y = years.get(n)!;
    lines.push(`Year ${n}`);
    const causes = [...y.causes.entries()]
      .sort((a, b) => b[1] - a[1] || (a[0] < b[0] ? -1 : 1))
      .map(([c, k]) => `${c} ${k}`);
    lines.push(
      `  ${plural(y.births, 'birth', 'births')}${y.twins > 0 ? ` (${plural(y.twins, 'twin', 'twins')})` : ''}, ${plural(y.deaths, 'death', 'deaths')}${causes.length > 0 ? ` (${causes.join(', ')})` : ''}, ${plural(y.marriages, 'marriage', 'marriages')}`,
    );
    const famine = y.causes.get('famine') ?? 0;
    if (famine >= FAMINE_YEAR_DEATHS)
      lines.push(`  ! famine year: ${plural(famine, 'person', 'people')} starved`);
    for (const note of y.notes) lines.push(`  ! ${note}`);
  }
  return lines;
}

import { describe, expect, it } from 'vitest';
import type { EventId, GameEvent } from '../kernel/events/event';
import { buildLineageChronicle } from './chronicle';

let n = 0;
const ev = (
  tick: number,
  type: string,
  payload: GameEvent['payload'] = {},
  label = '',
): GameEvent => ({
  id: ++n as EventId,
  tick,
  type,
  actors: [],
  causes: [],
  payload,
  importance: 0,
  label,
});
const died = (tick: number, causeId: string) =>
  ev(tick, 'person.died', { causeId, cause: causeId });

describe('lineage chronicle', () => {
  it('summarises each year: births, deaths by cause, marriages, famine, houses, medicine', () => {
    const events = [
      ev(5, 'life.birth', { twins: true }),
      ev(6, 'life.birth', { twins: true }),
      ev(7, 'life.birth', { twins: false }),
      died(10, 'infant'),
      died(11, 'famine'),
      died(12, 'famine'),
      died(13, 'famine'),
      ev(20, 'life.marriage'),
      ev(30, 'life.houseExtinct', { name: 'Ashby', peak: 4 }, 'the House of Ashby ended'),
      ev(8064 + 3, 'life.techTier', { from: 0, to: 1, knowledge: 900 }),
    ];
    expect(buildLineageChronicle(events)).toEqual([
      'Year 1',
      '  3 births (2 twins), 4 deaths (famine 3, infant 1), 1 marriage',
      '  ! famine year: 3 people starved',
      '  ! the House of Ashby ended',
      'Year 2',
      '  0 births, 0 deaths, 0 marriages',
      '  ! medical knowledge rises: tier 0 to 1',
    ]);
  });
  it('is empty without events', () => {
    expect(buildLineageChronicle([])).toEqual([]);
  });
});

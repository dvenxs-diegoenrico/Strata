import { describe, expect, it } from 'vitest';
import { lineageSim } from './helpers';

/**
 * Guards the lineage world against the M5 collapse (task 17a): before rations by stage and the mouths share of
 * the town payout, seed 42 fell from 1088 people to 168 by year 50 and to 0 by year 100, with famine 58% of all
 * deaths. Here 60 years must keep more than 40% of the founding population and famine under half of the deaths.
 * Runtime about 50-70 s.
 */
describe('lineage viability', () => {
  it('seed 42 survives 60 years: population above 40% of its start, famine below 50% of deaths', () => {
    const s = lineageSim(42);
    const t = s.def.tokens;
    const persons = s.world.store(t.person);
    const start = persons.count;
    s.advanceYears(60);
    const tally = s.world.resource(t.lifeTally);
    const deaths = tally.get('deaths');
    expect(deaths).toBeGreaterThan(0);
    expect(persons.count * 1000).toBeGreaterThan(start * 400);
    expect(tally.get('died_famine') * 1000).toBeLessThan(deaths * 500);
  }, 180_000);
});

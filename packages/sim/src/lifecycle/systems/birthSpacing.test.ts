import { describe, expect, it } from 'vitest';
import type { EntityId } from '../../kernel/entity/entityId';
import { EPOCH_TICKS, YEAR_TICKS } from '../lineage';
import { runDays, testTokens } from '../testWorld';
import { birthsSystem } from './births';

const t = testTokens();

/**
 * Calibration pin for the birth interval (realism directive: about 2 to 2.5 years in natural-fertility
 * populations, mean 2.2-2.8 here) and marital fertility. A seeded Monte Carlo through the real births system
 * and the real data: 300 couples, wives married at 23 with no other cause of death than childbirth and
 * death at birth, followed to 45. Deterministic (seed 7): it measures 2.64 years over 1 592 intervals and
 * 6.54 births per surviving woman (283 of 300); the bands are the calibration targets, many standard errors
 * wide (interval sd ~0.9 y -> se ~0.02; births sd ~1.6 -> se ~0.1), so only a real change of the data or the
 * conception/spacing mechanics moves the result out of them.
 */
describe('birth spacing (data calibration)', () => {
  it('a married woman has a child about every 2.5 years and 5.5-7.5 by 45 when she survives', () => {
    const wives: EntityId[] = [];
    const wifeLin: EntityId[] = [];
    const sim = runDays(
      t,
      (b) => {
        b.world.store(t.town).set(b.town, 'capacity', 1_000_000); // no crowding throttle
        for (let k = 0; k < 300; k++) {
          const hh = b.household(100);
          const w = b.person(hh, 23, { sex: 0 });
          const h = b.person(hh, 26, { sex: 1 });
          b.marry(w, h);
          wives.push(w);
          wifeLin.push(b.linOf(w));
        }
      },
      [birthsSystem(t)],
      22 * 336,
      { maxEntities: 16_384 },
    );
    const lin = sim.world.store(t.lineage);
    const persons = sim.world.store(t.person);
    const motherOf = new Set<number>(wifeLin);
    const deliveries = new Map<number, Set<number>>();
    lin.forEach((id) => {
      const m = lin.get(id, 'mother');
      if (!motherOf.has(m)) return;
      const set = deliveries.get(m) ?? new Set<number>();
      set.add(lin.get(id, 'birthTick') - EPOCH_TICKS);
      deliveries.set(m, set);
    });
    let gaps = 0;
    let intervals = 0;
    for (const set of deliveries.values()) {
      const ticks = [...set].sort((a, b) => a - b);
      for (let i = 1; i < ticks.length; i++) {
        gaps += ticks[i]! - ticks[i - 1]!;
        intervals++;
      }
    }
    const meanInterval = gaps / intervals / YEAR_TICKS;
    const children = new Map<number, number>();
    lin.forEach((id) => {
      const m = lin.get(id, 'mother');
      if (motherOf.has(m)) children.set(m, (children.get(m) ?? 0) + 1);
    });
    let survivors = 0;
    let born = 0;
    wives.forEach((w, k) => {
      if (!persons.has(w)) return; // died in childbirth before 45
      survivors++;
      born += children.get(wifeLin[k]!) ?? 0;
    });
    const perWoman = born / survivors;
    expect(intervals).toBeGreaterThan(1000);
    expect(meanInterval).toBeGreaterThanOrEqual(2.2);
    expect(meanInterval).toBeLessThanOrEqual(2.8);
    expect(survivors).toBeGreaterThan(250);
    expect(perWoman).toBeGreaterThanOrEqual(5.5);
    expect(perWoman).toBeLessThanOrEqual(7.5);
  });
});

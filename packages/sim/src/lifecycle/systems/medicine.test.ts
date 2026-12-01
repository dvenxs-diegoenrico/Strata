import { describe, expect, it } from 'vitest';
import type { Builder } from '../testWorld';
import { runDays, testTokens } from '../testWorld';
import { medicineSystem } from './medicine';

const t = testTokens();
const study = t.compiled.verbIds.indexOf('study') + 1;

function town(n: number, verb: number, iq = 200) {
  return (b: Builder) => {
    let hh = b.household(0);
    for (let k = 0; k < n; k++) {
      if (k % 6 === 0) hh = b.household(0);
      const p = b.person(hh, 30, {
        genes: {
          intelligence: iq,
          athleticism: 128,
          constitution: 128,
          build: 128,
          complexion: 128,
          hair: 128,
          eyes: 128,
        },
      });
      b.world.store(t.psyche).set(p, 'lastVerb', verb);
    }
  };
}
const years = (n: number) => 336 * n + 1;

describe('medicineSystem', () => {
  it('tier rises when knowledge crosses its threshold and slips back when scholars vanish', () => {
    const sim = runDays(t, town(300, study), [medicineSystem(t)], years(3));
    const med = sim.world.resource(t.medicine);
    expect(med.get('techTier')).toBeGreaterThan(0);
    const tierEvents = sim.world.events.since(0).filter((e) => e.type === 'life.techTier');
    expect(tierEvents.length).toBeGreaterThan(0);

    // Same knowledge, no scholars: decay only.
    const idle = runDays(
      t,
      (b) => {
        town(50, 0)(b);
        b.world.resource(t.medicine).set('knowledge', t.life.medicine.knowledge.thresholds[0]!);
        b.world.resource(t.medicine).set('techTier', 1);
      },
      [medicineSystem(t)],
      years(3),
    );
    expect(idle.world.resource(t.medicine).get('techTier')).toBe(0);
  });

  it('a town without eligible people gets only folk care', () => {
    const sim = runDays(t, town(100, 0), [medicineSystem(t)], 2);
    const h = sim.world.store(t.townHealth);
    let care = -1;
    h.forEach((id) => (care = h.get(id, 'careCapacity')));
    expect(care).toBe(t.life.medicine.practitioners.folkCarePermille);
  });

  it('practitioner count never exceeds the data share (plus one) and improves care', () => {
    const sim = runDays(t, town(500, study), [medicineSystem(t)], 2);
    const vita = sim.world.store(t.vita);
    let n = 0;
    vita.forEach((_, i) => {
      if (vita.columns.practice[i]! > 0) n++;
    });
    expect(n).toBe(
      Math.max(1, Math.floor((500 * t.life.medicine.practitioners.perTownPermille) / 1000)),
    );
    const h = sim.world.store(t.townHealth);
    h.forEach((id) =>
      expect(h.get(id, 'careCapacity')).toBeGreaterThan(
        t.life.medicine.practitioners.folkCarePermille,
      ),
    );
  });

  it('same seed same tier history', () => {
    const a = runDays(t, town(200, study, 150), [medicineSystem(t)], years(4));
    const b = runDays(t, town(200, study, 150), [medicineSystem(t)], years(4));
    expect(a.world.resource(t.medicine).get('knowledge')).toBe(
      b.world.resource(t.medicine).get('knowledge'),
    );
  });
});

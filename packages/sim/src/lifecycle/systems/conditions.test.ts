import { describe, expect, it } from 'vitest';
import type { Builder } from '../testWorld';
import { runDays, testLifeData, testTokens } from '../testWorld';
import { conditionsSystem } from './conditions';

const base = testLifeData();
const t = testTokens();
const genes = (con: number) => ({
  intelligence: 128,
  athleticism: 128,
  constitution: con,
  build: 128,
  complexion: 128,
  hair: 128,
  eyes: 128,
});

function people(n: number, age: number, con = 128, setup: (b: Builder) => void = () => {}) {
  return (b: Builder) => {
    setup(b);
    let hh = b.household(50);
    for (let k = 0; k < n; k++) {
      if (k % 8 === 0) hh = b.household(50);
      b.person(hh, age, { genes: genes(con) });
    }
  };
}
const sick = (sim: ReturnType<typeof runDays>, id: string) =>
  sim.world.resource(sim.def.tokens.lifeTally).get(`sick_${id}`);
const withIllness = (f: (il: (typeof base.mortality.illnesses)[number]) => object) =>
  testTokens(
    testLifeData({
      mortality: {
        ...base.mortality,
        illnesses: base.mortality.illnesses.map((il) => ({ ...il, ...f(il) })),
      },
    }),
  );

describe('conditionsSystem', () => {
  it('all-zero onset yields no illness', () => {
    const z = withIllness(() => ({ onsetPerYearPermille: [0, 0, 0, 0, 0, 0, 0] }));
    const sim = runDays(z, people(300, 20), [conditionsSystem(z)], 336);
    for (const id of z.tables.illnessIds) expect(sick(sim, id)).toBe(0);
  });

  it('all-max onset and kill kills everyone without NaN or a throw', () => {
    const x = withIllness(() => ({
      onsetPerYearPermille: [1000, 1000, 1000, 1000, 1000, 1000, 1000],
      killPermille: 1000,
      recoverPermille: 0,
      severityStep: 1000,
    }));
    const sim = runDays(x, people(40, 30), [conditionsSystem(x)], 30, { verify: true });
    expect(sim.world.store(x.person).count).toBe(0);
    expect(sim.world.resource(x.lifeTally).get('died_sickness')).toBe(40);
    sim.world.assertConsistent();
  });

  it('flux concentrates in summer, lung sickness in winter', () => {
    const spring = runDays(t, people(1500, 20), [conditionsSystem(t)], 84);
    const half = runDays(t, people(1500, 20), [conditionsSystem(t)], 168);
    const autumn = runDays(t, people(1500, 20), [conditionsSystem(t)], 252);
    const year = runDays(t, people(1500, 20), [conditionsSystem(t)], 336);
    const summerFlux = sick(half, 'flux') - sick(spring, 'flux');
    expect(summerFlux).toBeGreaterThan(sick(spring, 'flux'));
    const winterLung = sick(year, 'lung') - sick(autumn, 'lung');
    const summerLung = sick(half, 'lung') - sick(spring, 'lung');
    expect(winterLung).toBeGreaterThan(summerLung);
  });

  it('higher constitution means lower onset', () => {
    const total = (sim: ReturnType<typeof runDays>) =>
      t.tables.illnessIds.reduce((a, id) => a + sick(sim, id), 0);
    const strong = total(runDays(t, people(2000, 30, 250), [conditionsSystem(t)], 336));
    const weak = total(runDays(t, people(2000, 30, 5), [conditionsSystem(t)], 336));
    expect(strong).toBeLessThan(weak * 0.85);
  });

  it('pox onset collapses once techTier reaches the vaccination tier', () => {
    const at = (tier: number) =>
      sick(
        runDays(
          t,
          people(4000, 4, 128, (b) => b.world.resource(t.medicine).set('techTier', tier)),
          [conditionsSystem(t)],
          336,
        ),
        'pox',
      );
    const before = at(4);
    expect(before).toBeGreaterThan(50);
    expect(at(5)).toBeLessThan(before / 5);
  });

  it('deaths from sickness carry the onset event in causes', () => {
    const sim = runDays(t, people(3000, 70), [conditionsSystem(t)], 336);
    const deaths = sim.world.events.since(0).filter((e) => e.type === 'person.died');
    expect(deaths.length).toBeGreaterThan(0);
    for (const d of deaths) {
      expect(d.causes.length).toBe(1);
      expect(sim.world.events.get(d.causes[0]!)?.type).toBe('life.sick');
    }
  });
});

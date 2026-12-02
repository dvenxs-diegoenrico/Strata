import { describe, expect, it } from 'vitest';
import { RngStreams } from '../../kernel/rng/streams';
import type { System } from '../../kernel/pipeline/system';
import { seasonAt } from '../context';
import { scaleHazard, stressFactor } from '../modifiers';
import { atAge } from '../tables';
import type { Builder } from '../testWorld';
import { runDays, testLifeData, testTokens } from '../testWorld';
import { conditionsSystem, SICKNESS_STREAM } from './conditions';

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
          people(2600, 2, 128, (b) => b.world.resource(t.medicine).set('techTier', tier)),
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

  it('death and recovery cite the onset event even when another system overwrites persons.lastEvent', () => {
    const x = withIllness(() => ({
      onsetPerYearPermille: [1000, 1000, 1000, 1000, 1000, 1000, 1000],
      killPermille: 1000,
      recoverPermille: 0,
      severityStep: 1000,
    }));
    const clobber: System = {
      name: 'test.clobber',
      cadence: 'day',
      reads: [],
      writes: [x.person],
      streams: [],
      mayChangeEntities: false,
      run(ctx) {
        const persons = ctx.store(x.person);
        persons.forEach((id, i) => {
          persons.columns.lastEvent[i] = ctx.emit({ type: 'life.marriage', actors: [id] });
        });
      },
    };
    const sim = runDays(x, people(30, 30), [conditionsSystem(x), clobber], 40, { verify: true });
    const deaths = sim.world.events.since(0).filter((e) => e.type === 'person.died');
    expect(deaths.length).toBe(30);
    for (const d of deaths) {
      expect(d.causes.length).toBe(1);
      expect(sim.world.events.get(d.causes[0]!)?.type).toBe('life.sick');
    }
  });

  it('recovery cites the onset event and a severe or wound recovery can leave an impairment', () => {
    const run = (canWork: boolean, severityStep: number, accident: number, severe: number) => {
      const base2 = testLifeData();
      const x = testTokens(
        testLifeData({
          mortality: {
            ...base.mortality,
            impairmentChancePermille: { accident, severeIllness: severe },
            illnesses: base.mortality.illnesses.map((il) => ({
              ...il,
              onsetPerYearPermille: [1000, 1000, 1000, 1000, 1000, 1000, 1000],
              seasonWeights: [1000, 1000, 1000, 1000],
              killPermille: 0,
              recoverPermille: 1000,
              severityStep,
              canWork,
            })),
          },
        }),
      );
      expect(base2.mortality.conditions.impairmentLevel).toBe(64);
      const sim = runDays(x, people(20, 30), [conditionsSystem(x)], 2, { verify: true });
      const ev = sim.world.events.since(0);
      const vita = sim.world.store(x.vita);
      let impairment = 0;
      vita.forEach((_id, i) => (impairment += vita.columns.impairment[i]!));
      return { sim, ev, impairment };
    };
    // A wound (canWork) that heals mildly leaves a mark on the accident chance.
    const wound = run(true, 10, 1000, 0);
    const rec = wound.ev.filter((e) => e.type === 'life.recovered');
    expect(rec.length).toBe(20);
    for (const r of rec) expect(wound.sim.world.events.get(r.causes[0]!)?.type).toBe('life.sick');
    const imp = wound.ev.filter((e) => e.type === 'life.impaired');
    expect(imp.length).toBe(20);
    for (const i of imp)
      expect(wound.sim.world.events.get(i.causes[0]!)?.type).toBe('life.recovered');
    expect(wound.impairment).toBe(20 * 64);
    // The same mild illness that one cannot work through leaves nothing.
    const mild = run(false, 10, 1000, 0);
    expect(mild.ev.filter((e) => e.type === 'life.recovered').length).toBe(20);
    expect(mild.impairment).toBe(0);
    // A severe illness uses the severe chance whatever canWork says.
    const severe = run(false, 1000, 0, 1000);
    expect(severe.impairment).toBe(20 * 64);
    expect(severe.ev.filter((e) => e.type === 'life.impaired').length).toBe(20);
  });

  it('bereavement stress scales onset exactly: same person, mood 200 versus a bereaved mood', () => {
    // One flat illness profile (every season weighs the same) and no wealth effect, so the onset is exact.
    const m = base.mortality;
    const x = testTokens(
      testLifeData({
        mortality: {
          ...m,
          modifiers: {
            ...m.modifiers,
            wealth: { ...m.modifiers.wealth, sicknessReductionPermille: 0 },
          },
          illnesses: m.illnesses.map((il) => ({ ...il, seasonWeights: [1000, 1000, 1000, 1000] })),
        },
      }),
    );
    const stress = x.life.mortality.modifiers.stress;
    const stage = atAge(x.tables.stageOfAge, 30);
    let total = 0;
    for (let il = 0; il < x.tables.illnessIds.length; il++)
      total += x.tables.onsetDaily[il]![stage * 4 + seasonAt(0)]!;
    const calm = scaleHazard(
      total,
      1000,
      1000,
      1000,
      stressFactor(200, stress.belowMood, stress.perMoodPermille, stress.maxPermille),
    );
    const grief = scaleHazard(
      total,
      1000,
      1000,
      1000,
      stressFactor(40, stress.belowMood, stress.perMoodPermille, stress.maxPermille),
    );
    expect(stressFactor(40, 128, 6, 600)).toBe(1528);
    expect(calm).toBe(total);
    expect(grief).toBe(Math.floor((total * 1528) / 1000));
    expect(grief).toBeGreaterThan(calm);
    // Find a seed whose first sickness draw lands in [calm, grief): only the stressed person falls ill.
    let seed = -1;
    for (let s = 1; s < 200_000 && seed < 0; s++) {
      const r = new RngStreams(s).stream(SICKNESS_STREAM).nextRange(0, 999_999);
      if (r >= calm && r < grief) seed = s;
    }
    expect(seed).toBeGreaterThan(0);
    const ill = (mood: number) => {
      const sim = runDays(
        x,
        (b) => {
          const p = b.person(b.household(50), 30);
          b.world.store(x.psyche).set(p, 'mood', mood);
        },
        [conditionsSystem(x)],
        1,
        { seed, verify: true },
      );
      return x.tables.illnessIds.reduce((a, id) => a + sick(sim, id), 0);
    };
    expect(ill(200)).toBe(0);
    expect(ill(40)).toBe(1);
  });
});

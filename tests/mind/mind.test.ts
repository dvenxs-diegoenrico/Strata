import { describe, expect, it } from 'vitest';
import {
  Simulation,
  RngStreams,
  GENESIS_STREAM,
  TRAIT_IDS,
  chooseVerb,
  compileMind,
  drawMind,
  gatherCandidates,
  listOpinions,
  newAgentView,
  VALUE_IDS,
} from '@strata/sim';
import { loadMindData, lifeCfg, lifeDef, lifeSim, msum, DAY, YEAR } from './helpers';

const compiled = compileMind(loadMindData());
const verbIndex = (id: string): number => compiled.verbIds.indexOf(id);

/** One person's weekly choice in a standard, mildly needy context (what we compare personalities in). */
function standardChoice(
  seed: number,
  agent: number,
): { verb: number; traits: Record<string, number> } {
  const streams = new RngStreams(seed);
  const gen = streams.stream(GENESIS_STREAM);
  const decide = streams.stream('mind.decide');
  let seedRow = drawMind(compiled, gen);
  for (let k = 0; k < agent; k++) seedRow = drawMind(compiled, gen);
  const a = newAgentView();
  a.urgency.set([0, 90, 80, 85, 60]);
  TRAIT_IDS.forEach((id, k) => (a.traits[k] = seedRow.mind[id]!));
  VALUE_IDS.forEach((id, k) => (a.values[k] = seedRow.mind[`v_${id}`]!));
  for (let q = 0; q < 3; q++) a.quirks[q] = (seedRow.mind[`quirk${q}`] ?? 0) - 1;
  const cands = new Uint16Array(20);
  const n = gatherCandidates(
    compiled,
    [0, 90, 80, 85, 60],
    20,
    cands,
    new Uint8Array(compiled.verbCount),
  );
  return { verb: chooseVerb(compiled, a, cands, n, decide), traits: seedRow.mind };
}

describe('M4 acceptance: varied behaviour across 200 seeds', () => {
  const rows: { verb: number; traits: Record<string, number> }[] = [];
  for (let seed = 1; seed <= 200; seed++)
    for (let k = 0; k < 40; k++) rows.push(standardChoice(seed, k));

  it('personalities spread choices over the catalog (entropy and coverage)', () => {
    const counts = new Array<number>(compiled.verbCount).fill(0);
    for (const r of rows) counts[r.verb]!++;
    const total = rows.length;
    let entropy = 0;
    for (const n of counts) if (n > 0) entropy -= (n / total) * Math.log2(n / total);
    expect(entropy).toBeGreaterThan(1.8); // far from "everybody does the same thing" (0 bits)
    expect(counts.filter((n) => n > 0).length).toBeGreaterThanOrEqual(8);
    expect(Math.max(...counts) / total).toBeLessThan(0.45); // no single verb dominates
  });
  it('every seed produces its own mix (no two worlds behave alike)', () => {
    const sigs = new Set<string>();
    for (let seed = 1; seed <= 200; seed++) {
      const counts = new Array<number>(compiled.verbCount).fill(0);
      for (let k = 0; k < 40; k++) counts[standardChoice(seed, k).verb]!++;
      sigs.add(counts.join(','));
    }
    expect(sigs.size).toBeGreaterThan(190);
  });
  it('traits really drive behaviour: diligent people work more, agreeable people help more', () => {
    const rate = (
      pick: (r: (typeof rows)[number]) => boolean,
      verbs: string[],
      high: boolean,
      trait: string,
    ) => {
      const sel = rows
        .filter((r) => (high ? r.traits[trait]! >= 65 : r.traits[trait]! <= 35))
        .filter(pick);
      const ids = verbs.map(verbIndex);
      return sel.filter((r) => ids.includes(r.verb)).length / Math.max(1, sel.length);
    };
    const all = () => true;
    expect(rate(all, ['work', 'thrift'], true, 'conscientiousness')).toBeGreaterThan(
      rate(all, ['work', 'thrift'], false, 'conscientiousness') + 0.1,
    );
    expect(rate(all, ['help'], true, 'agreeableness')).toBeGreaterThan(
      rate(all, ['help'], false, 'agreeableness') + 0.03,
    );
    expect(rate(all, ['socialize'], true, 'extraversion')).toBeGreaterThan(
      rate(all, ['socialize'], false, 'extraversion'),
    );
  });
  it('quirks bend the choice and the blind spot picks the runner-up', () => {
    const quirk = (name: string) => compiled.data.quirks.findIndex((q) => q.id === name) + 1;
    const withQ = (q: number) =>
      rows.filter((r) => [0, 1, 2].some((s) => r.traits[`quirk${s}`] === q));
    const share = (rs: typeof rows, v: string) =>
      rs.filter((r) => r.verb === verbIndex(v)).length / Math.max(1, rs.length);
    expect(share(withQ(quirk('pious')), 'pray')).toBeGreaterThan(share(rows, 'pray') + 0.05);
    expect(share(withQ(quirk('scholar')), 'study')).toBeGreaterThan(share(rows, 'study') + 0.05);
    // blind spot: with noise zero the best verb is never chosen
    const a = newAgentView();
    a.urgency.set([0, 100, 100, 100, 100]);
    a.traits.fill(50);
    a.values.fill(50);
    a.quirks[0] = compiled.data.quirks.findIndex((q) => q.blindSpot === true);
    const flat = compileMind({
      ...compiled.data,
      params: { ...compiled.data.params, scoring: { ...compiled.data.params.scoring, noise: 0 } },
    });
    const cands = new Uint16Array(20);
    const n = gatherCandidates(
      flat,
      [0, 100, 100, 100, 100],
      20,
      cands,
      new Uint8Array(flat.verbCount),
    );
    const plain = newAgentView();
    plain.urgency.set(a.urgency);
    plain.traits.fill(50);
    plain.values.fill(50);
    const rng = new RngStreams(1).stream('x');
    const best = chooseVerb(flat, plain, cands, n, rng);
    expect(chooseVerb(flat, a, cands, n, rng)).not.toBe(best);
  });
});

describe('M4 acceptance: the world with minds', () => {
  const s = lifeSim(42, { log: true });
  s.advanceYears(3);
  const m = msum(s);

  it('no decision ever scores more than 20 candidates (§15.9)', () => {
    expect(m.decisions).toBeGreaterThan(1000);
    expect(m.candidatesMax).toBeGreaterThan(0);
    expect(m.candidatesMax).toBeLessThanOrEqual(20);
  });
  it('decisions are staggered: each person decides about once a week, ~1/7 of people per day', () => {
    const t = lifeSim(7);
    t.advanceDays(14); // warm up past the first full cycle
    const before = msum(t).decisions;
    const perDay: number[] = [];
    for (let d = 0; d < 7; d++) {
      const b = msum(t).decisions;
      t.advanceDays(1);
      perDay.push(msum(t).decisions - b);
    }
    const pop = msum(t).population;
    expect(msum(t).decisions - before).toBeGreaterThanOrEqual(pop - 1); // everyone decided exactly once
    expect(msum(t).decisions - before).toBeLessThanOrEqual(pop + 1);
    for (const n of perDay) {
      expect(n).toBeGreaterThan(pop / 7 / 2);
      expect(n).toBeLessThan((pop / 7) * 2);
    }
  });
  it('people form real relationships: friendships appear, opinions stay bounded and sorted', () => {
    expect(m.friendships).toBeGreaterThan(0);
    const psyche = s.world.store(s.def.tokens.psyche);
    let seen = 0;
    psyche.forEachIndex((i) => {
      const list = listOpinions(psyche.columns, i);
      expect(list.length).toBeLessThanOrEqual(8);
      for (let k = 1; k < list.length; k++) expect(list[k]!.who).toBeGreaterThan(list[k - 1]!.who);
      for (const o of list) expect(Math.abs(o.value)).toBeLessThanOrEqual(100);
      seen += list.length;
    });
    expect(seen).toBeGreaterThan(0);
  });
  it('friendship and gift events carry their cause', () => {
    const events = s.world.events.since(0);
    const gifts = events.filter((e) => e.type === 'mind.gift');
    expect(gifts.length).toBeGreaterThan(0);
    const friend = events.filter((e) => e.type === 'mind.friendship');
    expect(friend.length).toBeGreaterThan(0);
    expect(friend.every((e) => e.actors.length === 2 && e.label !== '')).toBe(true);
  });
  it('minds keep the economy alive: money conserved, people still fed', () => {
    s.world.assertConsistent();
    const pop = m.population;
    expect(pop).toBeGreaterThan(500);
    expect(m.employedShare).toBeGreaterThan(300); // at least 30% of people work in a given week
  });
});

describe('M4 determinism', () => {
  it('same seed, same state hash; different seed, different hash', () => {
    const a = lifeSim(11);
    const b = lifeSim(11);
    a.advanceYears(2);
    b.advanceYears(2);
    expect(a.stateHash()).toBe(b.stateHash());
    const c = lifeSim(12);
    c.advanceYears(2);
    expect(c.stateHash()).not.toBe(a.stateHash());
  });
  it('verify mode proves the declared reads/writes for a year', () => {
    const v = lifeSim(5, { verify: true });
    expect(() => v.advanceTicks(YEAR)).not.toThrow();
  });
  it('snapshot mid-run -> load -> continue equals the straight run', () => {
    const straight = lifeSim(21);
    straight.advanceTicks(2 * YEAR);
    const first = lifeSim(21);
    first.advanceTicks(YEAR + 5 * DAY);
    const resumed = Simulation.loadSnapshot(lifeDef(), first.saveSnapshot());
    resumed.advanceUntil(2 * YEAR);
    expect(resumed.stateHash()).toBe(straight.stateHash());
  });
});

describe('M4 replay and money', () => {
  it('seed + command log reproduces a run with a lost harvest, and money is conserved for 30 years', () => {
    const a = lifeSim(31);
    a.submit('world.setHarvest', { permille: 500, town: -1 }, 3 * YEAR);
    a.submit('world.setHarvest', { permille: 1000, town: -1 }, 4 * YEAR);
    a.advanceYears(30);
    a.world.assertConsistent();
    const replayed = Simulation.replay(lifeDef(), lifeCfg(31), a.commandLog().all(), 30 * YEAR);
    expect(replayed.stateHash()).toBe(a.stateHash());
    expect(msum(a).population).toBeGreaterThan(300);
  });
});

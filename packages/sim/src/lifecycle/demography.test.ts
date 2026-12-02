import { describe, expect, it } from 'vitest';
import type { EntityId } from '../kernel/entity/entityId';
import type { World } from '../kernel/world/world';
import { fx, renderDemography, summarizeLife } from './demography';
import { renderHouses, renderLongestDescent, renderTree } from './familyTree';
import { addHouse } from './houses';
import { EPOCH_TICKS, YEAR_TICKS as Y, addLineage } from './lineage';
import { runOnce, testTokens } from './testWorld';

const t = testTokens();
const genes = {
  intelligence: 128,
  athleticism: 128,
  constitution: 128,
  build: 128,
  complexion: 128,
  hair: 128,
  eyes: 128,
};

interface Rec {
  mother?: EntityId;
  father?: EntityId;
  /** Real birth tick (may be negative). */
  born: number;
  sex: number;
  house?: number;
  /** Real death tick and cause id. */
  died?: [number, string] | undefined;
  /** Real tick of the first marriage. */
  married?: number | undefined;
}

function add(w: World, r: Rec): EntityId {
  const lin = w.store(t.lineage);
  const id = addLineage(() => w.spawn(), lin, {
    mother: r.mother ?? 0,
    father: r.father ?? 0,
    birthTick: r.born + EPOCH_TICKS,
    sex: r.sex,
    house: r.house ?? 0,
    genes,
  });
  if (r.died !== undefined) {
    lin.set(id, 'deathTick', r.died[0] + EPOCH_TICKS);
    lin.set(id, 'cause', (t.tables.causeIndex.get(r.died[1]) ?? 0) + 1);
  }
  if (r.married !== undefined) lin.set(id, 'firstMarriage', r.married + EPOCH_TICKS);
  return id;
}

/** Runs `build` in a throwaway world and returns it (tick 0 state, the summary takes `now` explicitly). */
const worldWith = (build: (w: World) => void): World =>
  runOnce(
    t,
    (b) => build(b.world),
    () => {},
  ).world;

describe('summarizeLife on a hand-built three-generation world', () => {
  const NOW = 100 * Y;
  const w = worldWith((world) => {
    const house = addHouse(world, t, 0 as EntityId, 1);
    // a founder married at tick 0: excluded (founders may have married before the records began)
    const w1 = add(world, { born: -20 * Y, sex: 0, house, died: [30 * Y, 'old_age'], married: 0 });
    const h1 = add(world, { born: -22 * Y, sex: 1, house, died: [28 * Y, 'old_age'] });
    const kid = (born: number, sex: number, died?: [number, string], married?: number) =>
      add(world, { mother: w1, father: h1, born, sex, house, died, married });
    kid(1 * Y, 0, [3 * Y, 'infant']);
    kid(2 * Y, 1, [2 * Y + Y / 2, 'infant']);
    const c3 = kid(4 * Y, 0, [60 * Y, 'old_age'], 24 * Y); // first married at 20
    kid(6 * Y, 1, undefined, 6 * Y + 25 * Y + Y / 2); // at 25.5
    kid(6 * Y, 1);
    add(world, { mother: c3, born: 25 * Y, sex: 0, house });
    add(world, { mother: c3, born: 27 * Y, sex: 1, house, died: [27 * Y + Y / 2, 'infant'] });
    const tally = world.resource(t.lifeTally);
    tally.set('births', 7);
    tally.set('deaths', 6);
    tally.set('died_old_age', 3);
    tally.set('died_infant', 3);
    tally.set('marriages', 2);
  });
  const s = summarizeLife(w, t, NOW);

  it('counts people, deaths by cause and houses exactly', () => {
    expect(s.births).toBe(7);
    expect(s.deaths).toBe(6);
    expect(s.deathsByCause.old_age).toBe(3);
    expect(s.deathsByCause.infant).toBe(3);
    expect(s.deathSharePermille.old_age).toBe(500);
    expect(s.marriages).toBe(2);
    expect(s.housesAlive).toBe(1);
    expect(s.housesExtinct).toBe(0);
    expect(s.longestGenerations).toBe(3);
  });
  it('derives cohort rates from the archive', () => {
    expect(s.infantMortality).toBe(28571); // 2 of 7 births died under 1
    expect(s.mortalityTo5).toBe(42857); // 3 of 7 under 5
    expect(s.sexRatioAtBirth).toBe(1333); // 4 boys per 3 girls
    expect(s.twinRate).toBe(16667); // 1 twin delivery of 6
    expect(s.completedFertility).toBe(100); // two women reached 45: 2 children between them
    expect(s.completedFertilityWomen).toBe(2);
    expect(s.totalFertilityRate).toBe(231); // sum of floored age-specific rates, ages 15-49
    // (20 + 25.5) / 2 = 22.75 years, from the archive, only people born in the run
    expect(s.meanAgeAtFirstMarriage).toBe(2275);
    expect(s.firstMarriages).toBe(2);
  });
  it('has no mean marriage age before anyone born in the run has married', () => {
    const empty = summarizeLife(
      worldWith((world) => {
        add(world, { born: -20 * Y, sex: 0, married: 0 });
        add(world, { born: 2 * Y, sex: 1 });
      }),
      t,
      10 * Y,
    );
    expect(empty.meanAgeAtFirstMarriage).toBeNull();
    expect(empty.firstMarriages).toBe(0);
    expect(renderDemography(empty).join('\n')).toContain(
      'mean age at first marriage n/a (nobody born in the run has married yet)',
    );
  });
  it('renders fixed-rounding text lines', () => {
    const text = renderDemography(s).join('\n');
    expect(text).toContain('infant mortality 285.7 per 1000');
    expect(text).toContain('sex ratio at birth 1333 boys per 1000 girls');
    expect(text).toContain(
      'mean age at first marriage 22.75 years (2 first marriages of people born in the run)',
    );
    expect(fx(31415, 1)).toBe('314.2');
    expect(fx(5, 2)).toBe('0.05');
    expect(fx(null)).toBe('n/a');
  });
});

describe('life expectancy', () => {
  it('is exactly 2.5 years when ten people born at tick 0 all die at age 2.5', () => {
    const w = worldWith((world) => {
      for (let i = 0; i < 10; i++)
        add(world, { born: 0, sex: i % 2, died: [2 * Y + Y / 2, 'infant'] });
    });
    const s = summarizeLife(w, t, 10 * Y);
    expect(s.lifeExpectancyAtBirth).toBe(250);
    expect(s.lifeTableTruncated).toBe(false);
  });
  it('is n/a with no deaths, and flagged as a lower bound when the run is shorter than a lifetime', () => {
    const none = summarizeLife(
      worldWith((world) => void add(world, { born: -5 * Y, sex: 0 })),
      t,
      3 * Y,
    );
    expect(none.lifeExpectancyAtBirth).toBeNull();
    expect(none.infantMortality).toBeNull();
    expect(none.completedFertility).toBeNull();
    expect(renderDemography(none).join('\n')).toContain('life expectancy at birth n/a');
    const short = summarizeLife(
      worldWith((world) => {
        add(world, { born: -5 * Y, sex: 0, died: [1 * Y, 'accident'] });
        add(world, { born: -5 * Y, sex: 1 });
      }),
      t,
      3 * Y,
    );
    expect(short.lifeExpectancyAtBirth).not.toBeNull();
    expect(short.lifeTableTruncated).toBe(true);
  });
});

describe('trees and houses', () => {
  const ids: EntityId[] = [];
  const w = worldWith((world) => {
    const house = addHouse(world, t, 0 as EntityId, 0);
    let parent: EntityId = 0 as EntityId;
    for (let g = 0; g < 10; g++) {
      const id = add(world, {
        mother: parent,
        born: (-20 + 25 * g) * Y,
        sex: g % 2,
        house,
        died: g < 9 ? [(5 + 25 * g) * Y, 'old_age'] : undefined,
      });
      ids.push(id);
      parent = id;
    }
    world.store(t.house).set(house, 'members', 1);
    world.store(t.house).set(house, 'wealth', 77);
  });
  const g = 'int128 ath128 con128 bld128';
  it('prints all ten generations with stable indentation', () => {
    const lines = renderTree(w, t, ids[0]!, 10);
    expect(lines).toHaveLength(10);
    expect(lines[0]).toBe(`#${ids[0]} Ashby F y-20..y5 old_age ${g}`);
    expect(lines[1]).toBe(`\`-- #${ids[1]} Ashby M y5..y30 old_age ${g}`);
    expect(lines[2]).toBe(`    \`-- #${ids[2]} Ashby F y30..y55 old_age ${g}`);
    expect(lines[9]).toBe(`${'    '.repeat(8)}\`-- #${ids[9]} Ashby M y205..alive ${g}`);
  });
  it('cuts off below maxGenerations and by line limit', () => {
    const cut = renderTree(w, t, ids[0]!, 3);
    expect(cut).toHaveLength(4);
    expect(cut[3]).toBe('        `-- ... 7 more descendants below generation 3');
    const capped = renderTree(w, t, ids[0]!, 10, 4);
    expect(capped).toHaveLength(5);
    expect(capped[4]).toBe('... 6 more people not shown (line limit 4)');
    expect(renderTree(w, t, 999999, 3)).toEqual(['no lineage record #999999']);
  });
  it('lists the longest descent and the houses', () => {
    const d = renderLongestDescent(w, t);
    expect(d[0]).toBe('longest descent: 10 generations');
    expect(d).toHaveLength(11);
    expect(d[10]).toBe(`  g10 #${ids[9]} Ashby M y205..alive ${g}`);
    const h = renderHouses(w, t, 5);
    expect(h[0]).toBe('houses: 1 alive, 0 extinct (top 1)');
    expect(h[1]).toContain('House Ashby');
    expect(h[1]).toContain('members    1');
    expect(h[1]).toContain('wealth      77');
  });
});

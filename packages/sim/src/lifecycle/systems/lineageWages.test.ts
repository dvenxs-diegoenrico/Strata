import { describe, expect, it } from 'vitest';
import type { EntityId } from '../../kernel/entity/entityId';
import { ledgerOfWorld } from '../../kernel/ledger/ledger';
import { parseWorldData } from '../../world/dataSchemas';
import { goodsFixture, namesFixture, terrainFixture, worldFixture } from '../../world/fixtures';
import type { LifecycleParams } from '../dataSchemas';
import { runDays, testLifeData, testTokens } from '../testWorld';
import { lineageWagesSystem } from './lineageWages';

const params = parseWorldData(goodsFixture, terrainFixture, worldFixture, namesFixture).world;
const t = testTokens();
const life = testLifeData();
const withShare = (eaterSharePermille: number): LifecycleParams => ({
  ...life.lifecycle,
  provision: { eaterSharePermille },
});

/**
 * Town cash 38 000, reserve 8 000, divisor 3: pool 10 000. H1 = employed adult (30) + infant (2), rations
 * 1000 + 300; H2 = idle adult (40) + child (8) flagged employed (a child is never paid as a worker), 1000 + 600.
 */
function payday(lc: LifecycleParams, adultEmployed = 1) {
  const ids: { h1: EntityId; h2: EntityId; town: EntityId } = {
    h1: 0 as EntityId,
    h2: 0 as EntityId,
    town: 0 as EntityId,
  };
  const sim = runDays(
    t,
    (b) => {
      ledgerOfWorld(b.world).mint(b.town, 38_000);
      ids.town = b.town;
      ids.h1 = b.household();
      const a = b.person(ids.h1, 30);
      b.person(ids.h1, 2);
      b.world.store(t.person).set(a, 'employed', adultEmployed);
      ids.h2 = b.household();
      const idle = b.person(ids.h2, 40);
      b.world.store(t.person).set(idle, 'employed', 0);
      b.person(ids.h2, 8); // the builder flags everyone employed
    },
    [lineageWagesSystem(t, t, lc, params)],
    1,
    { verify: true },
  );
  const ledger = ledgerOfWorld(sim.world);
  return { h1: ledger.balance(ids.h1), h2: ledger.balance(ids.h2), town: ledger.balance(ids.town) };
}

describe('lineageWagesSystem', () => {
  it('splits the pool: eaterShare by ration weight per household, the rest per employed worker', () => {
    // eater part 6 000: H1 floor(6000*1300/2900) = 2689, H2 floor(6000*1600/2900) = 3310; workers 4 000 to H1
    expect(payday(withShare(600))).toEqual({ h1: 6689, h2: 3310, town: 28_001 });
  });

  it('eaterShare 0 pays only employed people of working stages; a child flagged employed gets nothing', () => {
    expect(payday(withShare(0))).toEqual({ h1: 10_000, h2: 0, town: 28_000 });
  });

  it('with no worker in town the worker part stays with the firm', () => {
    expect(payday(withShare(600), 0)).toEqual({ h1: 2689, h2: 3310, town: 32_001 });
  });

  it('eaterShare 1000 shares the whole pool by mouths', () => {
    // floor(10000*1300/2900) = 4482, floor(10000*1600/2900) = 5517
    expect(payday(withShare(1000))).toEqual({ h1: 4482, h2: 5517, town: 28_001 });
  });
});

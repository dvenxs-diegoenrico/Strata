import type { World } from '../world/world';
import { SnapshotError } from './binary';
import type { BinaryReader, BinaryWriter } from './binary';

const TAG = {
  clock: 0xc1,
  rng: 0xc2,
  entities: 0xc3,
  stores: 0xc4,
  resources: 0xc5,
  events: 0xc6,
  grids: 0xc7,
} as const;

function expectTag(r: BinaryReader, tag: number, what: string): void {
  if (r.u8() !== tag) throw new SnapshotError(`corrupt snapshot: expected ${what} section`);
}

/** Canonical encoding of ALL world state. The state hash is the hash of exactly these bytes. */
export function writeWorld(world: World, w: BinaryWriter): void {
  w.f64(world.config.seed).u32(world.config.maxEntities);
  w.u8(TAG.clock).f64(world.clock.tick);
  w.u8(TAG.rng);
  const streams = world.rng.exportStates();
  w.u32(streams.length);
  for (const s of streams) {
    w.str(s.name);
    for (const x of s.state) w.u32(x);
  }
  w.u8(TAG.entities);
  world.entities.write(w);
  w.u8(TAG.stores).u32(world.storeList.length);
  for (const s of world.storeList) s.write(w);
  w.u8(TAG.resources).u32(world.resourceList.length);
  for (const r of world.resourceList) r.write(w);
  // Only worlds that declare grids carry this section, so grid-less snapshots/hashes are unchanged.
  if (world.gridList.length > 0) {
    w.u8(TAG.grids).u32(world.gridList.length);
    for (const g of world.gridList) g.write(w);
  }
  w.u8(TAG.events);
  world.events.write(w);
}

/** Reads the body into a freshly constructed (empty) world with matching seed/capacity. */
export function readWorld(world: World, r: BinaryReader): void {
  if (r.f64() !== world.config.seed || r.u32() !== world.config.maxEntities)
    throw new SnapshotError('seed/capacity mismatch');
  expectTag(r, TAG.clock, 'clock');
  const tick = r.f64();
  if (!Number.isSafeInteger(tick) || tick < 0) throw new SnapshotError('corrupt clock');
  world.clock.tick = tick;
  expectTag(r, TAG.rng, 'rng');
  const n = r.u32();
  const states: { name: string; state: readonly [number, number, number, number] }[] = [];
  for (let i = 0; i < n; i++) {
    const name = r.str();
    states.push({ name, state: [r.u32(), r.u32(), r.u32(), r.u32()] });
  }
  world.rng.importStates(states);
  expectTag(r, TAG.entities, 'entities');
  world.entities.read(r);
  expectTag(r, TAG.stores, 'stores');
  if (r.u32() !== world.storeList.length) throw new SnapshotError('store count mismatch');
  for (const s of world.storeList) s.read(r);
  expectTag(r, TAG.resources, 'resources');
  if (r.u32() !== world.resourceList.length) throw new SnapshotError('resource count mismatch');
  for (const res of world.resourceList) res.read(r);
  if (world.gridList.length > 0) {
    expectTag(r, TAG.grids, 'grids');
    if (r.u32() !== world.gridList.length) throw new SnapshotError('grid count mismatch');
    for (const g of world.gridList) g.read(r);
  }
  expectTag(r, TAG.events, 'events');
  world.events.read(r);
  r.expectEnd();
}

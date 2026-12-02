import type { EntityId } from '../kernel/entity/entityId';
import type { World } from '../kernel/world/world';
import { EPOCH_TICKS, YEAR_TICKS } from './lineage';
import type { LineageTokens } from './tokens';

/** Display name of a house: its surname (house `name` is an index into the data surname list). */
function surnameOf(world: World, t: LineageTokens, house: number): string {
  const houses = world.store(t.house);
  if (house === 0 || !houses.has(house)) return '-';
  return t.life.surnames[houses.get(house as EntityId, 'name')] ?? '?';
}

/** `#<lineage id> <Surname> <F|M> y<birth>..y<death>|alive <cause> int.. ath.. con.. bld..` (years from run start; founders are negative). */
function personLine(world: World, t: LineageTokens, id: EntityId): string {
  const lin = world.store(t.lineage);
  const birth = Math.floor((lin.get(id, 'birthTick') - EPOCH_TICKS) / YEAR_TICKS);
  const cause = lin.get(id, 'cause');
  const span =
    cause === 0
      ? `y${birth}..alive`
      : `y${birth}..y${Math.floor((lin.get(id, 'deathTick') - EPOCH_TICKS) / YEAR_TICKS)} ${t.tables.causeIds[cause - 1] ?? '?'}`;
  const genes = `int${lin.get(id, 'intelligence')} ath${lin.get(id, 'athleticism')} con${lin.get(id, 'constitution')} bld${lin.get(id, 'build')}`;
  const sex = lin.get(id, 'sex') === 0 ? 'F' : 'M';
  return `#${id} ${surnameOf(world, t, lin.get(id, 'house'))} ${sex} ${span} ${genes}`;
}

/** Children lists (ascending ids) built in one pass; a child appears under both of its parents. */
function childMap(world: World, t: LineageTokens): Map<number, number[]> {
  const lin = world.store(t.lineage);
  const out = new Map<number, number[]>();
  const add = (p: number, c: number): void => {
    if (p === 0) return;
    const list = out.get(p);
    if (list === undefined) out.set(p, [c]);
    else list.push(c);
  };
  lin.forEach((id) => {
    add(lin.get(id, 'mother'), id);
    add(lin.get(id, 'father'), id);
  });
  for (const list of out.values()) list.sort((a, b) => a - b);
  return out;
}

/**
 * ASCII descent tree of a lineage record, one line per person. A child with two descendants as parents is
 * printed once, under the parent reached first in a breadth-first walk (shallowest, then lowest id). Generations
 * below `maxGenerations` (root = 1) and lines beyond `maxLines` are summarised in one closing line each.
 */
export function renderTree(
  world: World,
  t: LineageTokens,
  rootLineageId: number,
  maxGenerations: number,
  maxLines = 400,
): string[] {
  const lin = world.store(t.lineage);
  if (!lin.has(rootLineageId)) return [`no lineage record #${rootLineageId}`];
  const kids = childMap(world, t);
  // Breadth-first tree: each person gets exactly one parent in the tree.
  const tree = new Map<number, number[]>();
  const seen = new Set<number>([rootLineageId]);
  let frontier = [rootLineageId];
  while (frontier.length > 0) {
    const next: number[] = [];
    for (const p of frontier) {
      const mine: number[] = [];
      for (const c of kids.get(p) ?? []) {
        if (seen.has(c)) continue;
        seen.add(c);
        mine.push(c);
        next.push(c);
      }
      tree.set(p, mine);
    }
    frontier = next;
  }
  const size = new Map<number, number>();
  const sizeOf = (root: number): number => {
    const order: number[] = [];
    const stack = [root];
    while (stack.length > 0) {
      const cur = stack.pop()!;
      order.push(cur);
      for (const c of tree.get(cur) ?? []) stack.push(c);
    }
    for (let i = order.length - 1; i >= 0; i--) {
      const cur = order[i]!;
      let n = 1;
      for (const c of tree.get(cur) ?? []) n += size.get(c) ?? 0;
      size.set(cur, n);
    }
    return size.get(root) ?? 1;
  };
  sizeOf(rootLineageId);
  const lines: string[] = [];
  let omitted = 0;
  interface Frame {
    readonly id: number;
    readonly gen: number;
    readonly prefix: string;
    readonly connector: string;
    readonly last: boolean;
  }
  const stack: Frame[] = [{ id: rootLineageId, gen: 1, prefix: '', connector: '', last: true }];
  while (stack.length > 0) {
    const f = stack.pop()!;
    if (lines.length >= maxLines) {
      omitted += size.get(f.id) ?? 1;
      continue;
    }
    lines.push(`${f.prefix}${f.connector}${personLine(world, t, f.id as EntityId)}`);
    const children = tree.get(f.id) ?? [];
    const childPrefix = f.gen === 1 ? '' : f.prefix + (f.last ? '    ' : '|   ');
    if (children.length === 0) continue;
    if (f.gen >= maxGenerations) {
      const below = (size.get(f.id) ?? 1) - 1;
      lines.push(`${childPrefix}\`-- ... ${below} more descendants below generation ${f.gen}`);
      continue;
    }
    for (let i = children.length - 1; i >= 0; i--) {
      const last = i === children.length - 1;
      stack.push({
        id: children[i]!,
        gen: f.gen + 1,
        prefix: childPrefix,
        connector: last ? '`-- ' : '|-- ',
        last,
      });
    }
  }
  if (omitted > 0) lines.push(`... ${omitted} more people not shown (line limit ${maxLines})`);
  return lines;
}

/**
 * The deepest ancestry chain in the archive, founder first (ties: the earliest-born leaf, then the lowest id).
 * Birth order guarantees parents come first, so depth is a single memoised pass over the archive.
 */
export function longestChain(world: World, t: LineageTokens): EntityId[] {
  const lin = world.store(t.lineage);
  const ids: EntityId[] = [];
  lin.forEach((id) => ids.push(id));
  ids.sort((a, b) => lin.get(a, 'birthTick') - lin.get(b, 'birthTick') || a - b);
  const depth = new Map<number, number>();
  const via = new Map<number, number>();
  let best = 0;
  let leaf = 0;
  for (const id of ids) {
    let d = 1;
    let from = 0;
    for (const p of [lin.get(id, 'mother'), lin.get(id, 'father')]) {
      const pd = p !== 0 ? (depth.get(p) ?? 0) : 0;
      if (pd + 1 > d) {
        d = pd + 1;
        from = p;
      }
    }
    depth.set(id, d);
    via.set(id, from);
    if (d > best) {
      best = d;
      leaf = id;
    }
  }
  const chain: EntityId[] = [];
  for (let cur = leaf; cur !== 0; cur = via.get(cur) ?? 0) chain.push(cur as EntityId);
  return chain.reverse();
}

/** One line per generation of the longest descent, founder first. */
export function renderLongestDescent(world: World, t: LineageTokens): string[] {
  const chain = longestChain(world, t);
  if (chain.length === 0) return ['longest descent: none'];
  return [
    `longest descent: ${chain.length} generations`,
    ...chain.map((id, i) => `  g${String(i + 1).padStart(2, '0')} ${personLine(world, t, id)}`),
  ];
}

/** Top living houses by members, then wealth, then id, with the extinct ones counted at the end. */
export function renderHouses(world: World, t: LineageTokens, top: number): string[] {
  const houses = world.store(t.house);
  const rows: { id: number; name: number; members: number; peak: number; wealth: number }[] = [];
  let extinct = 0;
  houses.forEach((id) => {
    if (houses.get(id, 'status') !== 0) extinct++;
    else
      rows.push({
        id,
        name: houses.get(id, 'name'),
        members: houses.get(id, 'members'),
        peak: houses.get(id, 'peakMembers'),
        wealth: houses.get(id, 'wealth'),
      });
  });
  rows.sort((a, b) => b.members - a.members || b.wealth - a.wealth || a.id - b.id);
  const lines = [
    `houses: ${rows.length} alive, ${extinct} extinct (top ${Math.min(top, rows.length)})`,
  ];
  rows.slice(0, Math.max(0, top)).forEach((r, i) => {
    const founder = houses.get(r.id as EntityId, 'founder');
    lines.push(
      `  ${String(i + 1).padStart(2)}. House ${(t.life.surnames[r.name] ?? '?').padEnd(12)} members ${String(r.members).padStart(4)} (peak ${String(r.peak).padStart(4)}) wealth ${String(r.wealth).padStart(7)} founder #${founder}`,
    );
  });
  return lines;
}

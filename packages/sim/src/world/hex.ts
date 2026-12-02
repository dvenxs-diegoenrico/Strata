/** Hex grid, "odd-r" offset layout (odd rows shifted right). Cell index = row * width + col. */
const EVEN: readonly (readonly [number, number])[] = [
  [1, 0],
  [0, -1],
  [-1, -1],
  [-1, 0],
  [-1, 1],
  [0, 1],
];
const ODD: readonly (readonly [number, number])[] = [
  [1, 0],
  [1, -1],
  [0, -1],
  [-1, 0],
  [0, 1],
  [1, 1],
];

const cubeQ = (col: number, row: number): number => col - (row - (row & 1)) / 2;

export function hexDistance(a: number, b: number, width: number): number {
  const ar = Math.floor(a / width);
  const br = Math.floor(b / width);
  const dq = cubeQ(a % width, ar) - cubeQ(b % width, br);
  const dr = ar - br;
  return Math.max(Math.abs(dq), Math.abs(dr), Math.abs(dq + dr));
}

/** In-bounds neighbours, ascending index. */
export function hexNeighbors(cell: number, width: number, height: number): number[] {
  const col = cell % width;
  const row = Math.floor(cell / width);
  const out: number[] = [];
  for (const [dc, dr] of row & 1 ? ODD : EVEN) {
    const c = col + dc;
    const r = row + dr;
    if (c >= 0 && c < width && r >= 0 && r < height) out.push(r * width + c);
  }
  return out.sort((x, y) => x - y);
}

/** All in-bounds cells within `radius` of `centre` (inclusive), ascending index. */
export function hexWithin(centre: number, radius: number, width: number, height: number): number[] {
  const col = centre % width;
  const row = Math.floor(centre / width);
  const out: number[] = [];
  for (let r = Math.max(0, row - radius); r <= Math.min(height - 1, row + radius); r++) {
    for (let c = Math.max(0, col - radius - 1); c <= Math.min(width - 1, col + radius + 1); c++) {
      const i = r * width + c;
      if (hexDistance(centre, i, width) <= radius) out.push(i);
    }
  }
  return out;
}

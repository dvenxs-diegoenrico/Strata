export class Bitset {
  readonly words: Uint32Array;
  constructor(readonly size: number) {
    this.words = new Uint32Array((size + 31) >>> 5);
  }
  has(i: number): boolean {
    return ((this.words[i >>> 5]! >>> (i & 31)) & 1) === 1;
  }
  set(i: number): void {
    this.words[i >>> 5]! |= 1 << (i & 31);
  }
  clear(i: number): void {
    this.words[i >>> 5]! &= ~(1 << (i & 31));
  }
  popcount(): number {
    let n = 0;
    for (let k = 0; k < this.words.length; k++) {
      let w = this.words[k]!;
      while (w !== 0) {
        w &= w - 1;
        n++;
      }
    }
    return n;
  }
  /** Calls fn for each set bit in ascending order. */
  forEachSet(fn: (i: number) => void): void {
    for (let k = 0; k < this.words.length; k++) {
      let w = this.words[k]!;
      while (w !== 0) {
        const low = w & -w;
        fn((k << 5) + 31 - Math.clz32(low));
        w ^= low;
      }
    }
  }
}

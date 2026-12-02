import { describe, expect, it } from 'vitest';
import { makeId } from '../entity/entityId';
import { BinaryReader, BinaryWriter } from '../snapshot/binary';
import { EventBus } from './eventBus';

const mk = () => {
  const b = new EventBus(['a', 'b']);
  b.beginTick(0);
  return b;
};

describe('EventBus', () => {
  it('assigns monotonic gap-free ids from 1 and records tick/type/actors', () => {
    const b = mk();
    const e1 = b.emit({ type: 'a', actors: [makeId(5, 0)] });
    b.beginTick(7);
    const e2 = b.emit({ type: 'b' });
    expect([e1, e2]).toEqual([1, 2]);
    expect(b.get(e2)).toMatchObject({
      id: 2,
      tick: 7,
      type: 'b',
      actors: [],
      causes: [],
      importance: 0,
    });
    expect(b.get(e1)?.actors).toEqual([5]);
    expect(b.nextId).toBe(3);
  });
  it('validates causes: must be earlier ids (log presence not required)', () => {
    const b = mk();
    const e1 = b.emit({ type: 'a' });
    expect(() => b.emit({ type: 'a', causes: [99 as never] })).toThrow();
    expect(() => b.emit({ type: 'a', causes: [0 as never] })).toThrow();
    expect(b.get(b.emit({ type: 'b', causes: [e1] }))?.causes).toEqual([e1]);
  });
  it('validates type, importance and payload', () => {
    const b = mk();
    expect(() => b.emit({ type: 'nope' })).toThrow();
    expect(() => b.emit({ type: 'a', importance: 256 })).toThrow();
    expect(() => b.emit({ type: 'a', importance: 1.5 })).toThrow();
    expect(() => b.emit({ type: 'a', payload: { x: NaN } })).toThrow();
    expect(() => b.emit({ type: 'a', payload: { x: {} as never } })).toThrow();
    expect(b.get(b.emit({ type: 'a', payload: { x: -0 } }))?.payload.x).toBe(0);
    expect(Object.is(b.get(b.emit({ type: 'a', payload: { x: -0 } }))?.payload.x, 0)).toBe(true);
  });
  it('since(pos) gives each event exactly once, in order', () => {
    const b = mk();
    b.emit({ type: 'a' });
    b.emit({ type: 'a' });
    let pos = 0;
    const seen: number[] = [];
    const drain = () => {
      for (const e of b.since(pos)) seen.push(e.id);
      pos = b.length;
    };
    drain();
    b.emit({ type: 'b' });
    drain();
    drain();
    expect(seen).toEqual([1, 2, 3]);
  });
  it('chain hash is order/content sensitive and equal for equal histories', () => {
    const run = (p: number, swap = false) => {
      const b = mk();
      b.emit({ type: swap ? 'b' : 'a', payload: { p } });
      b.emit({ type: swap ? 'a' : 'b' });
      return b.chain.join(':');
    };
    expect(run(1)).toBe(run(1));
    expect(run(1)).not.toBe(run(2));
    expect(run(1)).not.toBe(run(1, true));
  });
  it('snapshot keeps id counter + chain (not the log); keepLog=false stores nothing', () => {
    const b = mk();
    b.emit({ type: 'a' });
    b.emit({ type: 'a' });
    const w = new BinaryWriter();
    b.write(w);
    const c = new EventBus(['a', 'b']);
    c.read(new BinaryReader(w.finish()));
    expect(c.nextId).toBe(3);
    expect(c.chain).toEqual(b.chain);
    expect(c.length).toBe(0);
    c.beginTick(1);
    b.beginTick(1);
    const x = c.emit({ type: 'a', causes: [2 as never] });
    const y = b.emit({ type: 'a', causes: [2 as never] });
    expect(x).toBe(y);
    expect(c.chain).toEqual(b.chain);
    const nolog = new EventBus(['a'], { keepLog: false });
    nolog.beginTick(0);
    nolog.emit({ type: 'a' });
    expect(nolog.length).toBe(0);
    expect(nolog.nextId).toBe(2);
  });

  it('trimBefore drops old log entries without touching ids, get or the chain hash', () => {
    const a = mk();
    const b = mk();
    for (let k = 0; k < 10; k++) {
      a.emit({ type: 'a' });
      b.emit({ type: 'a' });
    }
    b.trimBefore(6);
    expect(b.length).toBe(5);
    expect(b.get(4)).toBeUndefined();
    expect(b.get(6)?.id).toBe(6);
    expect(b.sinceId(8).map((e) => e.id)).toEqual([8, 9, 10]);
    expect(b.sinceId(1).map((e) => e.id)).toEqual([6, 7, 8, 9, 10]);
    expect(b.emit({ type: 'a' })).toBe(11);
    a.emit({ type: 'a' });
    expect(b.chain).toEqual(a.chain);
    b.trimBefore(3);
    expect(b.length).toBe(6);
  });
});

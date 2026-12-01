import { describe, expect, it } from 'vitest';
import { z } from 'zod';
import { CommandLog, parseCommandLog } from './commandLog';
import type { CommandDef } from './command';

const defs: CommandDef[] = [
  { type: 'x.go', schema: z.object({ n: z.number().int() }), apply: () => ({ ok: true }) },
];

describe('CommandLog', () => {
  it('assigns sequence numbers and keeps same-tick order', () => {
    const l = new CommandLog();
    l.append(5, 'x.go', { n: 1 });
    l.append(5, 'x.go', { n: 2 });
    l.append(9, 'x.go', { n: 3 });
    expect(l.all().map((c) => [c.tick, c.seq])).toEqual([
      [5, 0],
      [5, 1],
      [9, 2],
    ]);
  });
  it('rejects decreasing ticks and bad ticks', () => {
    const l = new CommandLog();
    l.append(5, 'x.go', { n: 1 });
    expect(() => l.append(4, 'x.go', { n: 1 })).toThrow();
    expect(() => l.append(-1, 'x.go', {})).toThrow();
    expect(() => l.append(1.5, 'x.go', {})).toThrow();
  });
  it('round-trips through canonical JSON; parse validates against defs', () => {
    const l = new CommandLog();
    l.append(1, 'x.go', { n: 7 });
    l.append(3, 'x.go', { n: 8 });
    const json = l.toJSON();
    expect(json).toBe(l.toJSON());
    expect(parseCommandLog(json, defs).all()).toEqual(l.all());
  });
  it('rejects corrupt, unknown-type, invalid-payload and out-of-order logs', () => {
    const good = (cmds: unknown) => JSON.stringify({ version: 1, commands: cmds });
    expect(() => parseCommandLog('not json', defs)).toThrow();
    expect(() => parseCommandLog(JSON.stringify({ version: 2, commands: [] }), defs)).toThrow();
    expect(() =>
      parseCommandLog(good([{ tick: 1, seq: 0, type: 'nope', payload: {} }]), defs),
    ).toThrow();
    expect(() =>
      parseCommandLog(good([{ tick: 1, seq: 0, type: 'x.go', payload: { n: 'a' } }]), defs),
    ).toThrow();
    expect(() =>
      parseCommandLog(
        good([
          { tick: 2, seq: 0, type: 'x.go', payload: { n: 1 } },
          { tick: 1, seq: 1, type: 'x.go', payload: { n: 1 } },
        ]),
        defs,
      ),
    ).toThrow();
  });
  it('forTick returns the commands for a tick in order', () => {
    const l = new CommandLog();
    l.append(2, 'x.go', { n: 1 });
    l.append(2, 'x.go', { n: 2 });
    l.append(3, 'x.go', { n: 3 });
    expect(l.forTick(2).map((c) => c.seq)).toEqual([0, 1]);
    expect(l.forTick(1)).toEqual([]);
  });
});

// Main-thread side of the sim bridge: RPC to the worker (worker.js) + real-time pacing. docs/VIEW_BRIDGE.md.
// The sim never reads a clock: this host turns elapsed real seconds into ticks (same idea as the sim's TimeController).

/** ticks (in-game hours) per real second. normal..ultra mirror @strata/sim SPEEDS; `live` (1 h/s) lets the sky follow
 *  the sim clock without strobing day/night every second. */
export const SIM_SPEEDS = { paused: 0, live: 1, normal: 24, fast: 168, faster: 672, ultra: 8064 };
export const BUNDLE_URL = new URL('../../vendor/strata-sim.js', import.meta.url);

export async function bundleAvailable() {
  try { return (await fetch(BUNDLE_URL, { method: 'HEAD' })).ok; } catch { return false; }
}

export class SimBridge {
  constructor() {
    this.worker = new Worker(new URL('./worker.js', import.meta.url), { type: 'module' });
    this.pending = new Map(); this.seq = 0;
    this.worker.onmessage = (ev) => {
      const p = this.pending.get(ev.data.id);
      if (!p) return;
      this.pending.delete(ev.data.id);
      if (ev.data.ok) p.resolve(ev.data.result); else p.reject(new Error(ev.data.error));
    };
    this.worker.onerror = (e) => { for (const p of this.pending.values()) p.reject(new Error(e.message)); this.pending.clear(); };
    this.speed = 'paused'; this.acc = 0; this.inFlight = false; this.view = null; this.meta = null; this.listeners = new Set();
  }
  call(op, args) {
    const id = ++this.seq;
    return new Promise((resolve, reject) => { this.pending.set(id, { resolve, reject }); this.worker.postMessage({ id, op, args }); });
  }
  on(fn) { this.listeners.add(fn); return () => this.listeners.delete(fn); }
  emit() { for (const fn of this.listeners) fn(this.view); }
  async start(seed = 42) {
    this.meta = await this.call('start', { seed });
    this.view = await this.call('view');
    this.emit();
    return this.meta;
  }
  setSpeed(name) { if (name in SIM_SPEEDS) { this.speed = name; this.acc = 0; } }
  /** call every frame with real elapsed seconds; at most one advance in flight */
  frame(dt) {
    if (!this.meta) return;
    this.acc += dt * SIM_SPEEDS[this.speed];
    const n = Math.floor(this.acc);
    if (n < 1 || this.inFlight) return;
    this.acc -= n;
    this.advance(n);
  }
  async advance(ticks) {
    this.inFlight = true;
    try { this.view = await this.call('advance', { ticks }); this.emit(); } finally { this.inFlight = false; }
    return this.view;
  }
  person(id) { return this.call('person', { id }); }
  why(id) { return this.call('why', { id }); }
  submit(type, payload) { return this.call('submit', { type, payload }); }
  hash() { return this.call('hash'); }
  has(command) { return !!this.meta && this.meta.commands.includes(command); }
}

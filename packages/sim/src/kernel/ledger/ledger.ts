import type { EntityId } from '../entity/entityId';
import type { EmitSpec, EventId } from '../events/event';
import type { ComponentStore } from '../store/componentStore';
import type { ResourceStore } from '../store/resourceStore';
import type { ColumnSpec } from '../store/columns';
import { defineResource, defineStore } from '../world/tokens';
import type { ResourceToken, StoreToken } from '../world/tokens';
import type { World, WorldSchema } from '../world/world';

/** Balances are integer minor units held in f64 columns (exact up to 2^53; asserted on every posting). */
export const walletStore = defineStore('wallet', { balance: 'f64' } as const);
export const ledgerResource = defineResource('ledger', {
  created: 'f64',
  destroyed: 'f64',
  postings: 'f64',
} as const);
export const LEDGER_EVENT_TYPES = ['ledger.minted', 'ledger.burned'] as const;

/** Anything that hands out typed store/resource handles: a World or a SystemContext. */
export interface Accessor {
  store<S extends ColumnSpec>(token: StoreToken<S>): ComponentStore<S>;
  resource<S extends ColumnSpec>(token: ResourceToken<S>): ResourceStore<S>;
}
type Emit = (spec: EmitSpec) => EventId;

function assertAmount(n: number, what: string): void {
  if (!Number.isSafeInteger(n) || n <= 0)
    throw new RangeError(
      `ledger: ${what} must be a positive safe integer of minor units, got ${String(n)}`,
    );
}

/**
 * The only way money moves. Double-entry by construction: `post` debits one wallet and credits
 * another by the same amount; `mint`/`burn` are the only operations that change total money and
 * they are counted, so `sum(balances) === created - destroyed` always holds (checked as an invariant).
 */
export class Ledger {
  constructor(
    private readonly wallets: ComponentStore<typeof walletStore.spec>,
    private readonly totals: ResourceStore<typeof ledgerResource.spec>,
    private readonly emit?: Emit,
  ) {}

  get created(): number {
    return this.totals.get('created');
  }
  get destroyed(): number {
    return this.totals.get('destroyed');
  }
  get postings(): number {
    return this.totals.get('postings');
  }

  open(id: EntityId): void {
    this.wallets.add(id);
  }
  has(id: EntityId): boolean {
    return this.wallets.has(id);
  }
  balance(id: EntityId): number {
    return this.wallets.get(id, 'balance');
  }
  canPay(id: EntityId, amount: number): boolean {
    return this.wallets.has(id) && this.balance(id) >= amount;
  }

  post(from: EntityId, to: EntityId, amount: number): void {
    assertAmount(amount, 'amount');
    if (from === to) throw new RangeError('ledger: cannot post to itself');
    const f = this.wallets.get(from, 'balance');
    const t = this.wallets.get(to, 'balance');
    if (f < amount) throw new RangeError(`ledger: insufficient funds (${f} < ${amount})`);
    if (!Number.isSafeInteger(t + amount)) throw new RangeError('ledger: balance overflow');
    this.wallets.set(from, 'balance', f - amount);
    this.wallets.set(to, 'balance', t + amount);
    this.totals.set('postings', this.totals.get('postings') + 1);
  }

  tryPost(from: EntityId, to: EntityId, amount: number): boolean {
    assertAmount(amount, 'amount');
    if (!this.canPay(from, amount)) return false;
    this.post(from, to, amount);
    return true;
  }

  /** Moves the entire balance (e.g. an estate on death). Returns the amount moved. */
  sweep(from: EntityId, to: EntityId): number {
    const amount = this.balance(from);
    if (amount > 0) this.post(from, to, amount);
    return amount;
  }

  mint(to: EntityId, amount: number, cause?: EventId, label = ''): EventId {
    assertAmount(amount, 'mint amount');
    const t = this.wallets.get(to, 'balance');
    if (!Number.isSafeInteger(t + amount) || !Number.isSafeInteger(this.created + amount))
      throw new RangeError('ledger: overflow');
    this.wallets.set(to, 'balance', t + amount);
    this.totals.set('created', this.created + amount);
    return this.event('ledger.minted', to, amount, cause, label);
  }

  burn(from: EntityId, amount: number, cause?: EventId, label = ''): EventId {
    assertAmount(amount, 'burn amount');
    const f = this.wallets.get(from, 'balance');
    if (f < amount) throw new RangeError(`ledger: insufficient funds to burn (${f} < ${amount})`);
    this.wallets.set(from, 'balance', f - amount);
    this.totals.set('destroyed', this.destroyed + amount);
    return this.event('ledger.burned', from, amount, cause, label);
  }

  tryBurn(from: EntityId, amount: number): boolean {
    if (!this.canPay(from, amount)) return false;
    this.burn(from, amount);
    return true;
  }

  private event(
    type: string,
    who: EntityId,
    amount: number,
    cause: EventId | undefined,
    label: string,
  ): EventId {
    if (this.emit === undefined) return 0 as EventId;
    return this.emit({
      type,
      actors: [who],
      causes: cause === undefined ? [] : [cause],
      payload: { amount },
      label,
    });
  }

  /** Sum of all wallets, ascending index order. */
  total(): number {
    let sum = 0;
    this.wallets.forEachIndex((i) => {
      sum += this.wallets.columns.balance[i]!;
    });
    return sum;
  }

  assertConserved(): void {
    let sum = 0;
    this.wallets.forEachIndex((i) => {
      const b = this.wallets.columns.balance[i]!;
      if (!Number.isSafeInteger(b) || b < 0)
        throw new Error(`money conservation: wallet slot ${i} holds invalid balance ${b}`);
      sum += b;
      if (!Number.isSafeInteger(sum)) throw new Error('money conservation: total overflow');
    });
    if (sum !== this.created - this.destroyed) {
      throw new Error(
        `money conservation violated: wallets hold ${sum} but created-destroyed = ${this.created - this.destroyed}`,
      );
    }
  }
}

export const ledgerOf = (acc: Accessor, emit?: Emit): Ledger =>
  new Ledger(acc.store(walletStore), acc.resource(ledgerResource), emit);
export const ledgerOfWorld = (w: World): Ledger => ledgerOf(w, (s) => w.events.emit(s));

/** Spread into a WorldSchema to get the ledger and its invariant. */
export const ledgerSchemaPart: Omit<WorldSchema, 'commands'> = {
  stores: [walletStore],
  resources: [ledgerResource],
  eventTypes: LEDGER_EVENT_TYPES,
  invariants: [(w) => ledgerOf(w).assertConserved()],
};

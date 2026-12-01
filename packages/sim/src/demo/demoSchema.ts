import { defineResource, defineStore } from '../kernel/world/tokens';

/** Trivial demo content proving the kernel: a scheduled position store and a counter resource. */
export const scheduleStore = defineStore('schedule', { dayOffset: 'u8' } as const);
export const walkerStore = defineStore('walker', { x: 'i32', y: 'i32', lastEvent: 'f64' } as const);
export const counterResource = defineResource('counter', { hours: 'u32', days: 'u32' } as const);

export const demoTokens = {
  schedule: scheduleStore,
  walker: walkerStore,
  counter: counterResource,
} as const;
export type DemoTokens = typeof demoTokens;

export const DEMO_EVENT_TYPES = ['walker.spawned', 'walker.moved', 'walker.removed'] as const;
export const SCHEDULE_STREAM = 'kernel.schedule';
export const MOVE_STREAM = 'demo.walker.move';
export const INIT_STREAM = 'demo.init';

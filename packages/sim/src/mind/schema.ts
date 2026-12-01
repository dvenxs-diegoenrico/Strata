import type { Dtype } from '../kernel/store/columns';
import { defineResource, defineStore } from '../kernel/world/tokens';
import { TRAIT_IDS, VALUE_IDS } from './dataSchemas';

/** How many opinions one person remembers. Fixed so the store stays a flat typed-array table. */
export const OPINION_SLOTS = 8;

/** Column names of the opinion table: `ow<k>` = who (entity id, 0 = empty), `ov<k>` = value -100..100. */
export const OPINION_WHO = Array.from({ length: OPINION_SLOTS }, (_, k) => `ow${k}`);
export const OPINION_VAL = Array.from({ length: OPINION_SLOTS }, (_, k) => `ov${k}`);

/**
 * Tokens for the M4 agent mind. Two stores on the same person entities:
 * `mind` = who they are (set at birth, read-only afterwards), `psyche` = how they are right now.
 */
export function createMindTokens(verbIds: readonly string[]) {
  const mindSpec: Record<string, Dtype> = { dayOffset: 'u8' };
  for (const id of TRAIT_IDS) mindSpec[id] = 'u8';
  for (const id of VALUE_IDS) mindSpec[`v_${id}`] = 'u8';
  // 0 = none, otherwise quirk index + 1
  for (let k = 0; k < 3; k++) mindSpec[`quirk${k}`] = 'u8';

  const psycheSpec: Record<string, Dtype> = {
    energy: 'u8',
    social: 'u8',
    comfort: 'u8',
    meaning: 'u8',
    mood: 'u8',
    /** Last chosen verb index + 1 (0 = never decided): the habit bonus reads it. */
    lastVerb: 'u8',
  };
  for (let k = 0; k < OPINION_SLOTS; k++) {
    psycheSpec[OPINION_WHO[k]!] = 'f64';
    psycheSpec[OPINION_VAL[k]!] = 'i8';
  }

  const tallySpec: Record<string, Dtype> = {
    decisions: 'f64',
    candidatesMax: 'u8',
    gifts: 'f64',
    giftCoins: 'f64',
    refused: 'f64',
    friendships: 'f64',
    rivalries: 'f64',
  };
  for (const id of verbIds) tallySpec[`chose_${id}`] = 'f64';

  return {
    mind: defineStore('mind', mindSpec),
    psyche: defineStore('psyche', psycheSpec),
    tally: defineResource('mind_tally', tallySpec),
  };
}
export type MindTokens = ReturnType<typeof createMindTokens>;

export const MIND_EVENT_TYPES = ['mind.gift', 'mind.friendship', 'mind.rivalry'] as const;

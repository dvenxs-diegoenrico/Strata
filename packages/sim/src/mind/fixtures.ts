/** Small valid people data used by unit tests (the real content lives in /data/people). */
export const paramsFixture = {
  needs: {
    energy: { decayPerDay: 3, start: 200 },
    social: { decayPerDay: 2, start: 180 },
    comfort: { decayPerDay: 2, start: 180 },
    meaning: { decayPerDay: 1, start: 170 },
  },
  urgentBelow: 170,
  scoring: {
    maxCandidates: 20,
    noise: 14,
    habit: 6,
    hungerScale: 2,
    needDivisor: 32,
    valueDivisor: 10,
    traitDivisor: 10,
    riskDivisor: 10,
  },
  genesis: { quirkCountCumulativePermille: [600, 900, 980] },
  opinion: {
    friendAt: 50,
    rivalAt: -50,
    fadePerWeek: 1,
    agreeableDivisor: 20,
    acquaintancePermille: 700,
  },
};

export const verbsFixture = [
  {
    id: 'work',
    name: 'Work',
    kind: 'plain',
    works: true,
    keys: ['role:villager'],
    utility: {
      needs: { hunger: 8 },
      values: { wealth: 6 },
      traits: { conscientiousness: 6 },
      risk: 0,
      base: 45,
    },
    effects: { needs: { energy: -15, comfort: 14 } },
  },
  {
    id: 'rest',
    name: 'Rest',
    kind: 'plain',
    works: false,
    keys: ['need:energy'],
    utility: {
      needs: { energy: 10 },
      values: { pleasure: 3 },
      traits: { conscientiousness: -5 },
      risk: 0,
      base: 0,
    },
    effects: { needs: { energy: 70 } },
  },
  {
    id: 'socialize',
    name: 'Socialize',
    kind: 'bond',
    works: false,
    keys: ['need:social', 'place:town'],
    utility: {
      needs: { social: 10 },
      values: { family: 2 },
      traits: { extraversion: 7 },
      risk: 0,
      base: 5,
    },
    effects: { needs: { social: 70 }, opinion: 6 },
  },
  {
    id: 'help',
    name: 'Help',
    kind: 'gift',
    works: true,
    keys: ['need:meaning'],
    utility: {
      needs: { meaning: 6 },
      values: { fairness: 5 },
      traits: { agreeableness: 7 },
      risk: 1,
      base: 0,
    },
    effects: { needs: { meaning: 40 }, opinion: 12, coinsPercent: 5, reserve: 100 },
  },
];

export const quirksFixture = [
  { id: 'generous', name: 'Generous', bias: { help: 22 } },
  { id: 'blind_spot', name: 'Blind spot', bias: {}, blindSpot: true },
];

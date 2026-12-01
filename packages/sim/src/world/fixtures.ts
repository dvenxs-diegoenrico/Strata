/** Small valid world data used by unit tests (the real content lives in /data/world). */
export const goodsFixture = [
  { id: 'grain', name: 'Grain', tier: 'raw', nutrition: 1, spoilPpmPerDay: 300 },
];
export const terrainFixture = {
  biomes: [
    {
      id: 'mountain',
      glyph: 'M',
      name: 'Mountain',
      height: [190, 255],
      temperature: [0, 255],
      rainfall: [0, 255],
      fertility: 10,
      grainPermille: 50,
    },
    {
      id: 'desert',
      glyph: 'd',
      name: 'Desert',
      height: [0, 255],
      temperature: [0, 255],
      rainfall: [0, 69],
      fertility: 15,
      grainPermille: 80,
    },
    {
      id: 'plains',
      glyph: '.',
      name: 'Plains',
      height: [0, 255],
      temperature: [0, 255],
      rainfall: [0, 255],
      fertility: 70,
      grainPermille: 1000,
    },
  ],
};
export const namesFixture = { prefixes: ['Ald', 'Bright', 'Cold'], suffixes: ['mere', 'ford'] };
export const worldFixture = {
  staple: 'grain',
  map: {
    width: 32,
    height: 32,
    seaPercent: 50,
    noiseCell: 10,
    octaves: 3,
    islandFalloff: 90,
    temperature: { equator: 230, pole: 10, lapse: 80 },
    fertilityJitter: 15,
    towns: { count: 3, minSpacing: 7, radius: 3, minLandPoints: 300 },
  },
  population: { householdsPer1000LandPoints: 20, householdSize: 4, minHouseholds: 4 },
  season: { harvestStartMonth: 6, harvestMonths: 3 },
  weather: { spreadPermille: 90, frostChancePermille: 30, frostFactorPermille: 600 },
  climate: { minCycleYears: 3, maxCycleYears: 7, amplitudePermille: 100 },
  production: { grainPerPointPermille: 250, halfSaturationWorkers: 30 },
  pricing: {
    minPrice: 20,
    initialPrice: 20,
    maxPrice: 400000,
    stepPercent: 8,
    lowSafetyDays: 30,
    highSafetyDays: 90,
    granaryDays: 350,
  },
  wages: { firmReserve: 8000, payoutDivisor: 3 },
  hunger: { perDayUnfed: 5, recoverPerDayFed: 5, starveAt: 100 },
  endowment: { householdCoins: 1600, townCoins: 16000 },
};

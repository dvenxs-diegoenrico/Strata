import { CAL } from '../kernel/clock/calendar';
import { ledgerOfWorld, ledgerSchemaPart } from '../kernel/ledger/ledger';
import type { SimDefinition } from '../kernel/simulation';
import type { World } from '../kernel/world/world';
import { ECONOMY_EVENT_TYPES } from '../economy/schema';
import { hungerSystem } from './systems/hunger';
import { daysUntilHarvest, ensoFactor } from './climate';
import { setHarvestCommand } from './commands';
import type { WorldData } from './dataSchemas';
import { generateMap } from './mapgen';
import { WORLD_EVENT_TYPES, createWorldTokens, priceLevel } from './schema';
import type { WorldTokens } from './schema';
import { CLIMATE_STREAM, climateSystem } from './systems/climateSystem';
import { censusSystem } from './systems/census';
import { marketSystem } from './systems/market';
import { pricesSystem } from './systems/prices';
import { productionSystem } from './systems/production';
import { wagesSystem } from './systems/wages';
import { weatherSystem } from './systems/weatherSystem';

/**
 * Milestone 3 simulation: a generated map, towns that each farm their claimed tiles, seasonal harvests,
 * yearly weather and a multi-year rain cycle, one grain market per town.
 * Daily: census -> production -> wages -> market -> hunger; weekly: prices; monthly: climate; yearly: weather.
 */
export function createWorldDefinition(data: WorldData): SimDefinition<WorldTokens> {
  const w = data.world;
  const t = createWorldTokens(data.goods, w.map.width * w.map.height);
  const staple = data.goods.find((g) => g.id === w.staple)!;
  return {
    schema: {
      stores: [...ledgerSchemaPart.stores, t.person, t.household, t.residence, t.town, t.inventory],
      resources: [...ledgerSchemaPart.resources, t.economy, t.climate],
      grids: [t.tiles],
      eventTypes: [...ledgerSchemaPart.eventTypes, ...ECONOMY_EVENT_TYPES, ...WORLD_EVENT_TYPES],
      commands: [setHarvestCommand(t)],
      invariants: ledgerSchemaPart.invariants ?? [],
    },
    // The order IS the pipeline: climate/weather decide the year, then the daily economy runs, then weekly prices.
    systems: [
      climateSystem(t, w.climate),
      weatherSystem(t, w),
      censusSystem(t),
      productionSystem(t, w, staple),
      wagesSystem(t, w),
      marketSystem(t, staple, w.season),
      hungerSystem(t, w),
      pricesSystem(t, w, staple),
    ],
    init: (world) => initWorld(world, t, data),
    tokens: t,
  };
}

/** World generation shared by the M3 world and the M4 life world (which then gives every person a mind). */
export function initWorld(world: World, t: WorldTokens, data: WorldData): void {
  const w = data.world;
  const stapleId = data.world.staple;
  const map = generateMap(world.config.seed, data);
  const grid = world.grid(t.tiles);
  grid.columns.elevation.set(map.elevation);
  grid.columns.temperature.set(map.temperature);
  grid.columns.rainfall.set(map.rainfall);
  grid.columns.biome.set(map.biome);
  grid.columns.fertility.set(map.fertility);
  grid.columns.town.set(map.town);

  const ledger = ledgerOfWorld(world);
  const treasury = world.spawn();
  ledger.open(treasury);

  const coverage = Math.min(
    daysUntilHarvest(0, w.season) +
      Math.floor((w.pricing.lowSafetyDays + w.pricing.highSafetyDays) / 2),
    w.pricing.granaryDays,
  );

  for (const site of map.towns) {
    const households = Math.max(
      w.population.minHouseholds,
      Math.floor((site.landPoints * w.population.householdsPer1000LandPoints) / 1000),
    );
    const stock0 = coverage * households * w.population.householdSize;
    const town = world.spawn();
    ledger.open(town);
    world.store(t.town).add(town, {
      ordinal: site.index,
      tile: site.tile,
      capacity: Math.floor((site.landPoints * w.production.grainPerPointPermille) / 1000),
      yield: 1000,
      lever: 1000,
      price: w.pricing.initialPrice,
      lastReviewStock: stock0,
      spike: priceLevel(w.pricing.initialPrice, w.pricing.minPrice),
    });
    world.store(t.inventory).add(town, { [stapleId]: stock0 });
    if (w.endowment.townCoins > 0)
      ledger.mint(town, w.endowment.townCoins, undefined, 'initial endowment');

    for (let h = 0; h < households; h++) {
      const hh = world.spawn();
      ledger.open(hh);
      world.store(t.household).add(hh, { members: w.population.householdSize });
      world.store(t.residence).add(hh, { town });
      if (w.endowment.householdCoins > 0)
        ledger.mint(hh, w.endowment.householdCoins, undefined, 'initial endowment');
      for (let k = 0; k < w.population.householdSize; k++)
        world.store(t.person).add(world.spawn(), { household: hh, employed: 1 });
    }
  }

  const econ = world.resource(t.economy);
  econ.set('treasury', treasury);
  econ.set('harvestPermille', 1000);

  const years = world.rng
    .stream(CLIMATE_STREAM)
    .nextRange(w.climate.minCycleYears, w.climate.maxCycleYears);
  const period = years * CAL.daysPerYear;
  const climate = world.resource(t.climate);
  climate.set('phaseDays', 0);
  climate.set('periodDays', period);
  climate.set('enso', ensoFactor(0, period, w.climate.amplitudePermille));
  world.events.emit({ type: 'climate.cycle', payload: { years }, label: 'the world begins' });
}

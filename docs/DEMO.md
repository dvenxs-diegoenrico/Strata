# STRATA browser demo

A playable slice: the real lineage simulation (M1–M5) runs in your browser and is drawn with the packed art pack.

## Run it

```bash
pnpm install
pnpm demo
```

Then open <http://localhost:8080>. `pnpm demo:build` only builds (`dist/demo`, any static server works);
`PORT=3000 pnpm demo` changes the port.

## How to play

- **Goal:** guide the island for 100 years. Four goals track you: a people that endures (500+ alive at year 100),
  medicine reaching "public health", a family line of 7 generations, and 25 years without a famine year.
- **Time:** space pauses, keys 1–5 set speed (a day, week, month, season or year per second).
- **Your hand:** you cannot command anyone. You can *bless* a town's harvest (+45% for a year, costs 1 providence) or
  *withhold the rain* (-50% for a year, earns 2 providence). Providence regrows slowly. Decrees are ordinary
  `world.setHarvest` commands, so a game is replayable from seed + commands.
- **Follow a life:** click a villager (or "Follow a newborn / an elder / a founder"). The card shows needs, mood,
  character, family, health and a running story; when they die you can follow their heir.
- **Map:** drag to pan, wheel or +/- to zoom, `T` shows which land feeds which town.

## Difficulty

`Gentle` (default) uses the shipped data with softer hunger scales for infants and elders and full labour weights.
`Historical` uses the data files exactly as the simulation tests pin them; seed 42 slowly starves under them
(see docs/PROGRESS.md, M5 calibration notes).

## Layout

`apps/demo/src`: `game.ts` (simulation wrapper, goals, powers, event log), `view.ts` (map, sprites, camera),
`ui.ts` (panels), `sprites.ts` (art pack loader), `main.ts` (loop, input). `build.mjs` bundles the sim and the JSON
data with esbuild; art comes from `assets/packed` (made by `tools/art-pipeline`).

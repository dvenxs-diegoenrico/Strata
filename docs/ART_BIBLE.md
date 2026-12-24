# STRATA — Visual Art Bible

Art direction, world rendering, character design and interface language. Version 1.0 · concept direction.
References: `docs/art/references/`. **The logo shown on the reference boards is discarded for now.**

> A living civilization rendered like an animated illustrated world, built from pixel-art structure and
> expressive anime/cartoon character language.
> Every life is a career ladder. Every world is an experiment. Every story actually happened.

---

## 01. Art-direction thesis

STRATA should feel like an illustrated world continuously authored by its simulation: not a conventional
pixel-art strategy game, not a flat cartoon, not a realistic historical simulator.

Three complementary layers:

1. **Living Atlas** — isometric pixel-art environments, readable geography, dense settlements, tiny citizens,
   weather, seasons, environmental storytelling.
2. **Expressive Cast** — anime/cartoon-inspired characters: appealing silhouettes, expressive faces, designed
   proportions, readable emotions, stylized animation.
3. **Historical Intelligence** — a restrained, premium interface inspired by atlases, archives, field journals,
   ledgers, newspapers and data visualization.

The world is playful and approachable at first glance, but its stories can become serious, tragic, surprising or
politically complex. The art must never make the simulation feel shallow.

Desired reactions: "I want to zoom in and see what everyone is doing." · "That character looks like a person I care
about." · "I can understand this complex world." · "I want to see what happens if I change this rule." · "I need to tell
someone what happened in this run."

**Principle:** stylized, not childish. Detailed, not noisy. Charming, not comedic by default. Cinematic, not glossy.

## 02. The visual blend: cartoon x anime x pixel art

Pixel art is the _construction_ language, anime/cartoon is the _character and emotional_ language, editorial
illustration is the _presentation_ language.

| Element    | Pixel-art contribution                            | Anime/cartoon contribution                                       |
| ---------- | ------------------------------------------------- | ---------------------------------------------------------------- |
| Terrain    | grid, tile logic, clustered pixels, limited ramps | exaggerated landforms, clear silhouettes, graphic shapes         |
| Buildings  | modular tile construction, pixel texture          | distinct roof profiles, charming proportions, visual personality |
| Characters | sprite readability, limited color clusters        | expressive faces, gesture, hair shapes, strong silhouettes       |
| Portraits  | pixel shading and palette control                 | subtly larger eyes, facial acting, appealing stylization         |
| Animation  | frame-based, tactile timing                       | anticipation, sparing squash/stretch, readable gestures          |
| Effects    | pixel particles, tile-level effects               | graphic clouds, impact shapes, expressive motion                 |
| UI         | crisp edges, pixel motifs                         | rounded cards, illustrative thumbnails, used selectively         |

**Ratio (a target, not a rule):** 60% pixel-art structure · 25% anime/cartoon character expression · 15% editorial /
illustrated UI accents. At world scale pixel art dominates; at character scale the cartoon/anime language grows; in
portraits the two merge.

**It is NOT:** chibi everywhere · realistic anime rendering with airbrushed gradients · pixel art covered in random
dithering · flat vector mobile-game look · 3D pretending to be pixel art · a wall of CRT filters · overly cute when
depicting hardship, death, war, famine or social conflict.

## 03. Visual reference principles (descriptive, not imitation)

Use broad qualities, never a single IP or artist: illustrated animation (silhouettes, staging, color grouping) ·
Japanese animation character design (hair shapes, face simplification, acting through eyes and posture) · classic
pixel games (limited palette, deliberate clusters, coherent tile grammar) · isometric simulation games (dense
environments, systems visible through the world) · historical atlases and archives (typography, map symbols,
marginalia) · editorial infographics (hierarchy, whitespace, consistent symbols). Every asset is designed for STRATA's
scale, camera, palette and simulation requirements.

## 04. Color system

World and interface use related but separate color logic.

Core interface palette:

| Token     | Hex       | Use                                 |
| --------- | --------- | ----------------------------------- |
| INK       | `#171916` | main UI background                  |
| PARCHMENT | `#E7DDC9` | main text, paper panels             |
| MIST      | `#A7A28E` | secondary text                      |
| MOSS      | `#68765B` | ecology, stability, positive growth |
| RUST      | `#B65A3C` | crisis, conflict, warning           |
| SLATE     | `#54758A` | water, information, neutral systems |
| BRASS     | `#D0AE71` | wealth, achievement, selected focus |

Expanded working palette (production starting points; test in real scenes and with accessibility simulations):

| Family        | Hex       | Role                          |
| ------------- | --------- | ----------------------------- |
| Deep ink      | `#171916` | interface foundation          |
| Soft black    | `#242722` | elevated panels               |
| Warm charcoal | `#343832` | borders, secondary surfaces   |
| Paper         | `#E7DDC9` | main light surface            |
| Aged paper    | `#CFC0A5` | documents and maps            |
| Dust          | `#A7A28E` | quiet text                    |
| Forest        | `#68765B` | nature / stability            |
| Deep forest   | `#405443` | dense vegetation              |
| Terracotta    | `#B65A3C` | conflict / heat               |
| Muted blue    | `#54758A` | water / knowledge             |
| Brass         | `#D0AE71` | prestige / highlights         |
| Pale gold     | `#E4C98D` | high-priority focus           |
| Berry         | `#8A5362` | social / cultural accent      |
| Bone          | `#F2EBDD` | portrait highlights / UI text |

World palette rules: each biome and culture gets a compact palette (a few shared, a few signature colors) · value
contrast before hue contrast · color encodes data only when its meaning is consistent · seasonal shifts recolor broad
environment groups while buildings and characters stay recognizable · avoid globally oversaturated colors; bright
colors are reserved for focal events, flags, rare resources and alerts.

Accessibility: never communicate a category by color alone · faction colors distinguishable in grayscale and common
color-vision simulations · important overlays use icon, pattern, outline or label as well as color · provide a
high-contrast UI mode and adjustable text scaling.

## 05. Pixel-art production rules

The game bible proposes 16x16 or 24x24 tiles: treat both as candidates, prototype both, commit after testing camera
scale and density.

- One tile grid and one pixel scale; no arbitrary pixel sizes inside an asset.
- Clean clusters over noisy single pixels; texture explains material, light and form, never decorates empty space.
- Dithering only for gradients, atmosphere, shadows or material transitions, and only when it improves readability.
- Selective, lighting-consistent outlines (not every surface equally).
- Objects must read at gameplay zoom, not only in enlarged previews.
- Document collision, footprint, interaction point and visual sprite bounds separately.

Cluster philosophy: every cluster does at least one job — define silhouette, indicate material, describe light, convey
wear or history, communicate interaction. If it does none, remove it.

Lighting: one dominant light direction for the world; consistent cast shadows across terrain, buildings, people, props;
a limited light ramp per material; warm light for emotional moments, cool for weather, night or uncertainty; night
scenes stay readable.

Camera: core settlement view is isometric/oblique 2D with a consistent perspective for every asset. It supports the
design bible's continuous zoom ladder **Planet -> Region -> Town -> Street -> Building -> Person -> Mind**; transitions
feel like moving through one world. Distant zoom simplifies and aggregates; close zoom reveals people, interiors, props
and narrative detail.

## 06. Character design

Characters are the emotional center. Identity must survive tiny sprites, portraits, aging, inheritance and cultural
variation.

- **Proportions:** stylized cartoon/anime system, not realistic anatomy; compact bodies for the isometric world,
  expressive head and gesture; no universal chibi — ages, occupations and cultures get distinct silhouettes; scale stays
  compatible with doors, furniture, vehicles and tile footprints.
- **Faces:** simplified shapes with expressive brows, eyes, mouth, cheeks; eyes expressive but not oversized by default;
  readable in small portraits; a limited kit of face shapes, noses, eyes, mouths, brows, hairlines and facial hair as
  procedural building blocks; subtle for ordinary moments, stronger for story beats.
- **Silhouette first:** identifiable from hair or headwear, body shape and posture, clothing silhouette, one or two
  defining accessories, occupation tools.
- **Clothing and culture:** communicates era, climate, culture, wealth, occupation, age, status, taste, current
  condition. No generic "medieval clothes": build kits from local materials, climate, cultural rules, profession, status
  and stage; palette variations and accessory swaps for diversity.
- **Procedural assembly (layers):** body/skin tone · head shape · eyes/brows · nose/mouth · hair/hairline · facial hair ·
  clothing base · clothing accents · headwear · accessories · expression · age and wear. Genetics can influence
  compatible traits so children resemble parents without being clones.
- **Aging:** facial structure and proportions, hair color and volume, posture, clothing fit and condition, gait and
  animation; gradual and recognizable — a character stays identifiable across decades.
- **Emotion set (minimum):** neutral, content, curious, confident, worried, tired, angry, grieving, ill, embarrassed,
  surprised, determined — via portrait and body language, not only UI emoji.

## 07. Animation direction

Alive, deliberate, economical; avoid constant motion that tires the player.

Principles: readable timing · anticipation · follow-through (hair, clothing, tools, carried objects) · weight reflects
age, health, job and mood · variation (idle loops not synchronized across crowds) · **simulation truth**: animation
happens because agents are doing something, not as decoration.

World animation: subtle water flow, coast-specific waves · wind in trees · calm clouds and weather · smoke from active
sources, responding to wind · crops through visual growth states · staged fires, disease, construction, disasters ·
layered (not tinted) seasonal effects.

Character loops (minimum): idle/breathing · walking in 4–8 directions · working by profession · sitting · eating ·
socializing · carrying · sleeping · celebrating · arguing · grieving · illness · age-specific gait. Few frames, strong
pose changes: readability over frame count.

UI motion: restrained panel opens · gentle focus transitions · brief ladder/rank movement with a satisfying sound on
promotion · event cards pause, emphasize, then reveal choices · discoveries focus the relevant map area and trace causal
links · no constant floating, bounce or flashy reward effects.

## 08. World, terrain and biome art

Terrain communicates elevation, movement, fertility, water, hazards, climate and (when relevant) ownership/borders.

Asset families: deep/shallow water, coast, beach · flatland, meadow, grassland · forest, dense forest · scrub, desert ·
wetland, marsh · hills, rocky terrain · mountains, snow · volcanic terrain, lava, ash · river, stream, lake · fertile soil
· roads, paths, bridges.

Each biome has: base ground palette, vegetation shapes, transition tiles, ambient particles, weather behavior, resource
visuals, settlement materials, seasonal states. Transitions are organic (no checkerboards).

Weather overlays: clear, cloud cover, rain, storm, snow, fog, heat haze, wind, ashfall — they affect visibility and mood
while preserving playability.

Day/night uses lighting layers (dawn, morning, noon, afternoon, sunset, night), not a global recolor; windows, lamps,
fires and active buildings create small points of life at night.

## 09. Architecture and settlement evolution

Buildings communicate materials, function, wealth, culture, era and history. The bible's evolution hut -> house ->
townhouse -> tenement -> tower becomes _asset families_, varying by culture, climate, materials, district, wealth and
technology.

Building anatomy (define for every building): footprint · elevation/height · roof type · material palette · entrance ·
windows · chimney/smoke state · occupancy · production state · damage state · construction state · wealth variants · era
variants · cultural variants · seasonal variants.

Settlement types: rural farmstead, village, market town, port, fortified town, industrial settlement, capital, informal
district, abandoned settlement, ruins reclaimed by nature.

Street zoom shows contextual activity (stalls, workers, deliveries, carts, animals, repairs, construction, queues,
celebrations, arguments, vendors). Building zoom shows selective interior cutaways (home, shop, guild hall, workshop,
office, inn, school, worship, institution), small and readable, with occupants and inventory tied to the simulation.

## 10. Era and stage visual evolution

Time should read visually before the year does. Era art changes architecture, technology, materials, clothing, transport,
infrastructure, UI illustrations and ambient palette. The eight stages are a _proposed visual progression_, not a fixed
chronology; the simulation's cultures, technologies and timelines can vary.

1. **Origins / Survival** — fragile, intimate, raw. Small shelters of timber, weave, stone, clay; sparse paths; fire,
   handmade tools, small boats; repaired practical clothes; warm earth palette; wilderness surrounds settlements.
2. **Village / Agriculture** — rooted, communal, hopeful. Fields, irrigation, storage, animals, granaries; permanent homes;
   paths become roads, markets emerge; repeated roof motifs give village identity; strong seasonal crops; festivals.
3. **Town / Trade** — lively, ambitious, interconnected. Markets, inns, workshops, docks, guild structures; varied
   footprints and verticality; goods and transport visible; occupation-differentiated clothing; signs and banners; busier
   but zoned for readability.
4. **Institutions / Power** — ordered, ceremonial, hierarchical. Government, religious, educational, civic buildings;
   courtyards, walls, plazas, formal roads; uniforms, seals; visible class differentiation; strong political presence on
   the map.
5. **Expansion / Industry** — energetic, transformative, uneven. Factories, mines, rail (or equivalent); dense housing and
   industrial districts; smoke, machinery, power; new materials; legible inequality; environmental damage altering terrain
   and health.
6. **Modernization / Networks** — connected, fast, layered. Transport networks, utilities, larger commercial buildings;
   differentiated districts; vehicles and crowd behavior change; communication infrastructure; complex skyline; UI
   overlays emphasize flows and data.
7. **High Complexity / Contemporary** — dense, efficient, diverse, contradictory. High-rise clusters, transit hubs, varied
   neighborhoods; advanced services; subcultures and fashion; density balanced by strong district color/value grouping;
   infrastructure visible at regional zoom; personal devices only if the simulation era supports them.
8. **Future / Alternate Development** — speculative but grounded in the world's actual history. Architecture reflects the
   world's real technological path; new materials, transport, energy, adaptation; no generic neon sci-fi unless the
   culture and technology justify it; future cities inherit earlier layers (old districts, ruins, monuments, roads).

**Era continuity:** a city is never replaced wholesale. Buildings are upgraded, demolished, repurposed, expanded and
left behind; old layers stay visible, giving accumulated history.

## 11. UI and information design

A premium archive and simulation instrument, not a fantasy RPG HUD.

- Primary surface dark charcoal; secondary soft charcoal; light parchment panels reserved for documents, ledgers, event
  cards and selected information. Thin borders and separators, restrained radius; typography hierarchy does most of the work.
- **Maximum three primary panels at once** (as in the game design bible); everything else in tabs, drawers or contextual
  panels. The Life Ledger is always one key away.
- Typography roles: editorial serif (titles, headlines, historical documents, milestones) · functional sans-serif (labels,
  numbers, menus, buttons, status) · monospaced/tabular (dates, coordinates, statistics, logs, readouts). Authored but legible
  and localizable.
- Hierarchy: 1 current mode and time · 2 the world or person in focus · 3 the most important state/event · 4 secondary stats ·
  5 deep information on demand.
- Panels do not obscure the world more than necessary; contextual panels track selection; overlays are toggled explicitly;
  one consistent selection highlight; the player character has a subtle outline and is findable with one key.
- Data viz: one chart language; direct labels over legends; accessible patterns and shapes; no 3D charts; the same color
  meaning everywhere; clean export for screenshots and video.
- Notification levels: **Whisper** (log only) · **Nudge** (small toast) · **Knock** (decision card) · **Alarm** (pauses the
  simulation). Authored from simulation context, never generic achievement popups.

## 12. Core screen art specifications

- **A. Planet / World** — landforms and coastlines dominate; borders, climate bands, faction color, war arrows, trade flows are
  overlays; compact UI; labels scale with zoom and importance; no decorative labels over geography.
- **B. Region** — towns, roads, rivers, armies; population dots, unrest, prices, trade routes; regional weather; readable travel.
- **C. Town** — districts, markets, walls, streets, housing; toggles for wealth, crime, jobs, population, businesses; district
  labels and selected-building markers.
- **D. Street** — buildings, crowds, carts, shops, work; named agents, jobs, rumors; small environmental stories (repairs,
  arguments, celebrations, shortages).
- **E. Building** — interior cutaway; residents and workers; inventory, production, income/expenses; contracts or ownership.
- **F. Person** — portrait and expression; mood, needs, beliefs, opinions; relationships, ambitions, health, skills; career
  ladder and life milestones.
- **G. Mind** — belief and memory graph; relationship map; motives and causes; a clear explanation of why the character believes
  or wants something.
- **H. Life Ledger** — a personal archive: identity, age, portrait, health, happiness, wealth, knowledge, career rank,
  ambitions, reputation, relationships, family, inventory, life timeline.
- **I. Family / Dynasty** — portrait-based tree; birth, marriage, adoption, inheritance, death; branching lineage; tension and
  legacy indicators; decluttered as it grows, focusable on one branch.
- **J. Career Ladder** — ten ranks where the track has them; current and next rank, requirements, salary, prestige, skills,
  rivals; promotion animation; switching tracks never erases history.
- **K. Event / Decision card** — concise situation; people involved with portraits and opinions; 2–6 options; known cost, risk
  band, values served; the character's gut feeling (can be wrong); advisor opinions colored by interests; contextual (never
  generic) illustration.
- **L. Causal Chronicle** — event nodes connected to causes; personal, local, regional, global scales; filters by person, place,
  category, time; "Why?" expands backward through the chain; the chain highlights in the world when possible.
- **M. Experiment Lab** — A/B world comparison; rule and mutator panels; batch results (population, lifespan, inequality, GDP,
  revolutions, disasters, …); shareable seed and replay; baseline and experiment clearly distinguished.

## 13. Graphic language and symbols

A consistent symbol system for: world, population, politics, economy, health, family, knowledge, conflict, investigation,
careers, culture, religion, trade, environment, disaster, education, crime.

Icons: simple geometric silhouettes · one consistent stroke or pixel thickness · pixel variants for in-world objects, clean
variants for panels · no tiny internal detail · test at 16, 24, 32 px and larger · selected state via fill, outline or accent,
not arbitrary color changes.

Map markers: people = portrait or small person marker · buildings = consistent category symbols · events = shape by
severity/category · factions = emblem + color/pattern · routes = line style distinguishes trade, migration, military, travel ·
important locations = restrained focus ring.

## 14. Historical documents and narrative graphics

Documents bridge simulation data and story. **Every document derives from actual simulation events.**

- **Newspaper:** masthead and date; one major headline; supporting headlines and short summaries; small illustration, map or
  portrait; layout varies by culture, era, technology and politics.
- **Letters and diaries:** handwriting accent, paper, ink, fold, wear; readable text; author, date, recipients, context shown.
- **Posters and propaganda:** culture- and era-specific; symbols and slogans generated from world context and faction beliefs.
- **Reports:** charts, tables, maps, marginal notes; credible archival look; objective data distinguished from rumor or bias.
- **Story cards:** one consistent frame; illustration, composition and color accent vary by event type.

## 15. Marketing and export graphics

Beautiful, understandable graphics from real simulations — real simulation state, never fabricated decoration. Formats:
One Life, 200 Years · The Butterfly Effect · Rank 1 -> Rank 10 · A Person Who Changed History · Knowledge Lost · World A vs
World B · The Fall of a Dynasty · City Before/After · Why This War Happened · The Richest Person Alive · The World's Newspaper ·
A Civilization's Timeline. Export quality: 16:9 and 9:16, large type for mobile, safe margins, clear title and context,
shareable world seed.

## 16. Asset pipeline and naming

Reusable families, not one-off illustrations. Categories: `terrain/ biomes/ water/ weather/ vegetation/ resources/ buildings/
interiors/ characters/ portraits/ clothing/ professions/ vehicles/ props/ effects/ ui/ icons/ documents/ events/ era_kits/
culture_kits/`.

Naming: `[category]_[culture-or-biome]_[era]_[variant]_[state]`, e.g. `building_coastal_village_market_a_intact`,
`terrain_volcanic_lava_edge`, `character_fisher_early_adult_idle`, `portrait_herrera_age_34_worried`, `effect_rain_light`,
`document_newspaper_city_1827_frontpage`.

Asset metadata: asset ID · grid and pixel dimensions · pivot/anchor · footprint · animation frames and timing · palette · era
tags · culture/biome tags · states · visual layer · accessibility notes · source/author.

## 17. Quality-control checklist

- **Style:** belongs to the pixel x anime/cartoon x editorial blend? consistent pixel scale? expression readable without being
  overly cute? feels like STRATA, not a generic fantasy game?
- **Readability:** recognizable at intended zoom? silhouette survives? foreground/background values distinct? detail fades
  gracefully at lower zoom?
- **Simulation authenticity:** represents a real system or event? state (working, damaged, occupied, prosperous) supported by
  the simulation? tells a story without contradicting data?
- **Consistency:** lighting, perspective, palette, scale, material rules? meaningful era/culture variation? matches its family?
- **UX:** preserves readability? redundant information where needed? color and iconography accessible? motion helpful?

## 18. Art-direction prompt template

Always replace bracketed variables and attach approved references.

```text
Create a STRATA game asset.

STYLE:
A coherent hybrid of clean pixel-art construction and expressive anime/cartoon illustration.
Pixel clusters are deliberate, crisp and readable; character faces and poses have expressive
stylized animation-design sensibility. The result is charming but mature, detailed but not noisy,
cinematic but not realistic. Avoid generic mobile-game vector art, glossy 3D, photorealism,
excessive dithering, and over-cute chibi proportions.

STRATA ART RULES:
- Consistent isometric/oblique 2D perspective where applicable.
- Limited palette with clear value hierarchy.
- Pixel scale and cluster size consistent with approved reference.
- Strong silhouette and readable at gameplay zoom.
- Lighting direction consistent.
- Material detail is purposeful.
- No unrequested text or UI.
- Preserve simulation authenticity: all visible state must make sense.

ASSET: [describe subject]
ERA / CULTURE / BIOME: [describe]
STATE: [prosperous / damaged / working / idle / seasonal / etc.]
COMPOSITION / CAMERA: [describe]
REQUIRED DETAILS: [list]
EXCLUSIONS: [list]
OUTPUT: [transparent sprite / sprite sheet / concept scene / UI mockup / portrait / etc.]
```

**Character addendum:** design a memorable STRATA character with a clear silhouette, stylized anime/cartoon face, restrained
expressive eyes, simplified pixel-shaded forms, distinctive hair and clothing. Age, culture, climate, occupation, wealth, health
and emotional state are readable through design, not stereotypes. Keep anatomy and proportions consistent with the approved
character sheet. Create [pose/expression/age] and preserve identity across variants.

**Environment addendum:** build a layered, lived-in environment using the approved tile and palette grammar. Show the
simulation through visible activity (workers, transport, production, housing, commerce, weather, construction, environmental
change). Keep navigation and footprints legible. Do not add decorative activity that is not supported by the world state.

**UI addendum:** create a premium dark editorial simulation interface: charcoal surfaces, parchment typography, thin borders,
restrained brass accents, clear hierarchy, compact panels, beautiful but functional charts. The game world remains the visual
focus. Maximum three primary panels; every data element readable and causally explorable.

## 19. First production art pack (vertical slice)

- **World:** 1 volcanic island map · 1 river, 1 coast, 1 mountain, 1 forest, 1 fertile region · 8 terrain transitions · 3
  weather conditions · 4 time-of-day lighting states.
- **Settlement:** 1 village of 12–20 buildings · 4 house variants · market · workshop · farm · civic/religious structure · road
  set and bridge · 1 construction state and 1 damaged state.
- **Characters:** 12 distinct base characters · 4 age stages for at least 3 test characters · 6 professions · 8 expressions ·
  walking, idle, working, socializing, sleeping.
- **UI:** world overlay panel · town intelligence panel · Life Ledger · career ladder · decision card · family tree · causal
  chronicle · newspaper · Experiment Lab comparison.
- **Narrative:** 8 event illustrations · 3 newspaper layouts · 4 document types · 1 life timeline graphic.

**Success test** — a player can: 1 identify the world and settlement at a glance · 2 recognize the same character across age
stages · 3 read a major event without opening a text panel · 4 understand an overlay without relying on color alone · 5 see visual
changes when the simulation advances · 6 distinguish the eight era stages · 7 feel the world is charming and the systems serious.

## 20. Final north star

STRATA is a living illustrated history. Pixel art gives the structure and intimacy of a miniature world; anime/cartoon design
gives personality, emotion and memorable people; editorial interface design gives clarity, credibility and discovery. Optimize
not for decoration but for legibility, personality, causal storytelling, and the feeling that every pixel belongs to a world that
is actually alive.

## 21. HD-2D viewer: implementation notes and asset contracts

_Written for the three.js viewer, retired in favour of Bevy (`apps/bevy`); its code and the Python art pipeline live in
revision 0.7.1. The asset contracts below still describe what `tools/art-gen`, `data/art/` and `assets/` produce;
this section was the hand-off between the two. Whenever a contract below is met, the viewer picks the new art up
automatically: there is no viewer change to make, and its placeholder steps aside._

### 21.1 Task map

| Task                           | What the viewer does                                                                                                                                                                                                                                                                                                                                                                                           | Status                        | Art Bible anchor                                                       |
| ------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------- | ---------------------------------------------------------------------- |
| **t1** Cast shadows            | One sun/moon depth map (2048², fixed per time of day, so it never swims with the view). A shadowed fragment drops to the cel SHADOW band: hard, texel-crisp edges, the same 3-step ramp as form shading. Cards cast their sprite silhouette (turned toward the sun) and are lit or shadowed as a whole by the ground under their feet, so they never shadow themselves. Lantern pools never cast. `H` toggles. | done (viewer only)            | §05 "consistent cast shadows across terrain, buildings, people, props" |
| **t2** Living water            | Open-sea tiles roll in whole-texel steps (−1/0/+1 of 1/24 tile), with long diagonal rollers plus a cross-swell. Sun/moon glints appear as 2×1-texel clusters that re-roll at 4 Hz, weighted by the mirror reflection toward the camera, so the sun path lights at dawn/sunset and the moon path at night. No glints inside cast shadow. Rivers and lava never move.                                            | done (viewer only)            | §07 "subtle water flow, coast-specific waves"                          |
| **t3** Shimmer-free rotation   | Terrain texels map 1:1 only at the diorama angles. Q/E turns are 0.35 s smoothstep tweens that land on the 45° lattice, and a drag that ends off-lattice eases back to 45° yaw / 38° pitch. _Free orbit_ opts out. The camera also moves by whole render texels only.                                                                                                                                          | done (viewer only)            | §05 "consistent perspective for every asset"                           |
| **t4** Forest and field volume | Forest cells grow 1–3 canopy masses (1/8-tile height steps, built from the forest tiles' own texels, kept clear of scatter-prop feet). Fertile cells get 6 furrow ridges on the fertile tile's 4-px row rhythm, which are never inked, so they read as relief rather than objects.                                                                                                                             | done (viewer only)            | §08 "texture explains material, light and form"                        |
| **t5** Walking directions      | Directions are view-relative and follow the isometric convention: diagonal motion shows the front (toward viewer) or back (away) cycle, mirrored for screen-left. Nearly screen-horizontal motion shows the side cycle. Hysteresis prevents flicker.                                                                                                                                                           | viewer done; **art pending**  | §07 "walking in 4–8 directions"                                        |
| **t6** Shoreline foam          | Strips lie on the water along all 126 sea/land edges. A breaking line laps in and out on whole texels with a per-coast beat, trailed by lace that thins toward the shore and breaks now and then.                                                                                                                                                                                                              | viewer done; **art optional** | §07 "coast-specific waves"                                             |
| **t7** Seasons                 | Spring / Summer / Autumn / Winter (`Y`). Effects are layered, never tinted: snow lies in drifts (smooth noise thresholded on the texel grid, with a lo-tone edge band and more cover at altitude), sprites get snow caps, about 2/3 of plants turn ochre or madder in autumn (palette-entry swaps), and furrows carry sprouts → green crop → straw → bare soil.                                                | viewer done; **art pending**  | §07 "layered (not tinted) seasonal effects", §08 "seasonal states"     |
| **t8** Interiors / cutaway     | "Close zoom reveals interiors". In _Near_ mode, buildings within 2.6 tiles of the view centre open up at 2× zoom. A cut building loses its roof and chimney, its walls drop to a 0.14-tile stub, and its interior (floor plus per-type furniture) appears. Hearths glow at night. Click a building to toggle it; _All_ / `X` opens every building.                                                             | viewer done; **art pending**  | §05 "close zoom reveals people, interiors"                             |

Every task has a measured check in `tools/viewer-3d/check/smoke.cjs`, and every one stays 100 % on-palette under palette-lock.

### 21.2 Asset contracts (pipeline → viewer)

IDs follow §16 / the pipeline rule: five `_`-separated segments, hyphens inside a segment. New _state_ tokens must be added to
the pipeline's `STATES`.

**t5 directional walk cycles** (24×24, pivot `[12, 23]`, same 4-beat timing as the front cycle: contact, passing, contact,
passing):

| View           | Frame IDs (per character, adult)                                                            | Sequence in `manifest.animations` |
| -------------- | ------------------------------------------------------------------------------------------- | --------------------------------- |
| front (exists) | `character_<culture>_<era>_<id>-adult_walking-a/c/b/d`                                      | `<prefix>_walk`                   |
| back           | `…_<id>-adult_walking-back-a` … `-d`                                                        | `<prefix>_walk-back`              |
| side           | `…_<id>-adult_walking-side-a` … `-d`, **facing screen-right** (the viewer mirrors for left) | `<prefix>_walk-side`              |

Each sequence entry carries the same fields as `<prefix>_walk` (`frames`, `fps`, `drive: "distance"`, `stride_tiles`,
`speed_tiles`, `rest`). For `rest`, the back view should name a back-facing idle (`…-adult_idle-back`), falling back to the front
idle. **Placeholder now:** the front cycle, mirrored by screen direction (a walker heading away still shows its face). With the
45° camera, the back cycle is the one that matters most: about half of all walking is "away".

**t6 shoreline foam** (optional): a time-driven sequence named `effect_<biome>_<era>_foam-<variant>` (e.g.
`effect_coastal_origins_foam-a`), whose frames are 24-wide strips with the shore on the top edge. The viewer maps one frame per
tile of coastline, across 0.45 tiles out to sea. **Placeholder now:** a procedural lapping line plus lace in `water_foam` /
`water_shallow`.

**t7 seasonal variants:** any asset whose state is `spring`, `summer`, `autumn` or `winter`, named by replacing the state segment
of the base asset, e.g. `vegetation_woodland_origins_tree-a_winter` or `terrain_farmland_village_fertile-a_autumn`. Once at
least one seasonal asset exists, the viewer turns the procedural layers off (`uSeasonFx = 0`) and swaps sprites per season
(scatter props now; furrow crops use `terrain_farmland_village_fertile-a_<season>`). Seasonal art must stay on-palette:
lighting is still applied as palette ramps. **Placeholder now:** the layered shader effects described in t7.

**t8 interior pieces:** `prop_<culture>_<era>_<piece>-a_intact`, where `<piece>` is one of `floor`, `bed`, `table`, `bench`,
`counter`, `crate`, `hearth`, and culture/era are the owning building's (e.g. `prop_coastal_village_bed-a_intact`). Pieces
are drawn as small boxes textured with the sprite, so a top-down-readable texture is ideal. A hearth that contains `lava_hot`
texels glows at night. Per-building layouts are in `tools/viewer-3d/src/world.js` `INTERIOR`. **Placeholder now:** packed-earth
floor (road tile), crate planks (tables, benches, counters), haystack straw (beds) and lava embers (hearths). The harbor-town
crate already satisfies the contract, so it is used as-is.

### 21.3 Rules the viewer keeps (so pipeline art survives the trip to 3D)

- Palette-lock: the final image is snapped to the official palette plus the active time-of-day ramp. Off-palette texels in new art
  are not "fixed" by the viewer; they are snapped, possibly to a surprising neighbour.
- One texel stays one screen pixel: zoom is locked to 0.5×/1×/2×, sprites and the camera snap to whole render texels, and
  rotation settles on the 45°/38° lattice.
- Upright cards lean back 20° and stretch 1/cos(elevation − tilt), so a 24-px-tall sprite stays 24 px tall on screen.
- Transparent texels are cut out everywhere, including in the shadow pass. Silhouettes are what cast shadows.
- `lava_hot` is the only self-lit colour (lava, hearth embers); window glass (`window_glass`, `window_glass_lo`) turns into the
  night window glow.

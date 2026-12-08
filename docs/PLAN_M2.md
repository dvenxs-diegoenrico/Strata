# Plan M2 — Divergencia entre pueblos (pendiente de aprobación)

Fuente: `PROMPT_mejoras.md` (M2). No se escribe código hasta que se apruebe este plan.

## Qué existe hoy (leído del código)

- Los pueblos solo difieren por el terreno: `TownSite{land_points, coastal}` (`terrain.rs`) → fertilidad `80 + land_points/125`
  acotada a 90–115 (`campaign/mod.rs`, producción). No hay rasgos con nombre ni datos en `data/world/`.
- Legitimidad: ya existe por pueblo en `polity.rs` (`startLegitimacy 700`, recupera `recover`, cae con disturbios y extranjeros;
  depuesto bajo 200) y en el consejo (`council.rs`, `Seat.legitimacy`). `aftermath.rs` ya la reduce por desastres mal atendidos.
  **Falta:** que caiga por guerras perdidas, hambruna y recaudación (el prompt lo pide).
- Consejo: composición por aforo y "clout" por bloques (`council.rs`), pero igual de partida para todos los pueblos.
- Diques: solo por orden del jugador (`floods.rs::build_dikes`, coste del taller del pueblo). **No hay IA** que los construya.
- Impuestos: tarifas únicas para toda la isla (`state.json`: `wealthLevy`, `estateLevy`, `tariffPermille`).
- Medición: `campaign.economy_series()` por pueblo y `strata-report`; no hay métrica de dispersión entre pueblos.

## Diseño propuesto

1. **Rasgos fijos por pueblo** (`data/world/traits.json`, nueva capa `traits`, replay v31, flag `1<<10`): `fertile`, `fishing`,
   `mineral`, `port`, `highland`. Cada pueblo recibe uno desde la semilla (hash estable por pueblo, sin consumir streams) y modifica
   datos, no código: multiplicador de cosecha, rendimiento de pesca (comida extra costera), pago de oficios, aranceles del puerto,
   riesgo de crecida/incendio. Reglas vistas en la crónica y en el panel del pueblo ("Pueblo pesquero").
2. **Legitimidad que cae** por (a) guerra perdida (`diplomacy`), (b) hambre sostenida (muertes por hambre del mes, ya contadas
   por `hunger_split`), (c) recaudación sobre el umbral de `state`. Se enchufa en `polity.rs` como un término más; valores en `polity.json`.
3. **Consejos con composición distinta**: la repartición de bloques depende del rasgo (p. ej. puerto → mercaderes con más clout,
   altiplano → terratenientes). Datos en `traits.json`; el arranque del `Seat` los lee.
4. **IA de diques**: tras `repeatedFloods` (≥2 crecidas en `windowYears`) el pueblo ordena diques por sí solo cuando haya aviso y
   fondos, con evento `Dike` encadenado al pronóstico (causa). Un decreto del jugador sigue mandando.
5. **Prueba de divergencia** (`tests/divergence.rs`, 3 semillas × 100 años, `ALL`): coeficiente de variación entre pueblos de
   población, ley (`laws`), recaudación y riqueza ≥ umbral a los años 50 y 100. Los umbrales se fijan midiendo primero (como en M1)
   y se documentan; no se aflojan para aprobar.

## Archivos
Nuevos: `campaign/traits.rs`, `data/world/traits.json`, `tests/traits.rs`, `tests/divergence.rs`.
Tocados: `campaign/{mod,polity,council,floods,state}.rs`, `lab.rs` (capa nueva, `[Layer; 21]`), `replay.rs` (v31, flag),
`bin/strata-report.rs` (`--traits`, tabla de dispersión), `apps/native` (`GAME_RULES`, etiqueta del rasgo en el panel de pueblo),
`docs/PROGRESS.md`, `docs/REPERCUSIONES.md`, `CLAUDE.md`.

## Pruebas (primero, en rojo)
Rasgos deterministas y estables por semilla; cada rasgo cambia su regla y solo la suya; capa apagada = hashes sin cambios;
ida y vuelta de replay v31; legitimidad baja tras hambruna/guerra y no sube sola; IA de diques solo tras crecidas repetidas y
con causa; consejo distinto por rasgo; divergencia a 50 y 100 años; dinero conservado; supervivencia mínima (lección de M1).

## Riesgos y desacuerdos con el diseño
- **Equilibrio frágil:** M1 mostró que la economía está en una zona estrecha. Los rasgos añaden varianza; hay que medir
  supervivencia por semilla desde el primer día. Mitigación: rasgos como *multiplicadores pequeños* (±10–20 %) y barrido de parámetros.
- **Orden de capas:** `traits` va después de `economy`; la cosecha ya tiene `harvestPermille` y recortes por daño/plaga: se componen
  multiplicando, en orden fijo, sin coeficientes flotantes.
- **"Leyes distintas" ya depende del consejo:** si la dispersión de leyes sale casi nula con composiciones nuevas, habrá que ajustar
  `laws.json` y no el umbral.
- **Tamaño de `mod.rs`:** ya es enorme; la lógica va en `traits.rs`, no en `mod.rs`.
- **Preguntas abiertas:** ¿5 rasgos fijos uno por pueblo (garantiza diversidad) o sorteo con repetición? Recomiendo uno por
  pueblo sin repetición. ¿La IA de diques consume el taller del pueblo igual que el jugador? Recomiendo sí.

## Orden de trabajo
Pruebas rojas → `traits.rs` + datos → legitimidad → consejos → IA de diques → medición y umbrales → UI mínima → docs →
`fmt`, suite, `strata-report` completo, wasm → commit → merge.

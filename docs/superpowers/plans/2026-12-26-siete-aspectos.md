# Siete aspectos: plan

**Diseño:** `docs/superpowers/specs/2026-12-26-partidas-de-200-anios-design.md`, parte 4. **Meta:** cada era tiene su aspecto.

**Arquitectura:** el número de un aspecto es el índice de su era (0-6). Los modelos `building_*` y `prop_*` de siempre son
el aspecto 1 (agrario); el resto se llama `era<n>_<nombre>` o sale de `kit::forms::FORMS`, que lleva una columna por era.
Cada aspecto nuevo es un archivo del kit con su grupo en el catálogo: `origins.rs`, `network.rs`, `automation.rs`.

**Reglas:** solo colores de la paleta; menos de 0,62 de ancho y no más alto que el faro (salvo el aerogenerador); los
patios no tocan la casa; el asiento, a la altura de sentarse; la vista solo lee la simulación.

- [ ] **1. Numerar.** `look_of(era) = era.min(6)`; `era1_`→`era2_`, `era2_`→`era3_`, `era3_`→`era6_`; `--era 1-7`.
  Prueba: `homes_change_with_the_era` pide siete aspectos distintos.
- [ ] **2. Orígenes.** Cabaña y casa larga de madera y paja, nueve edificios, plaza de tierra, patios, campos, balsa, lana.
- [ ] **3. Internet.** Vidrio y paneles, antenas, placas, bicis, pantalla en la plaza, barco, ropa.
- [ ] **4. Automatización.** Módulos blancos, invernaderos, robots, dron, barco sin tripulación, ropa.
- [ ] **5. La regla con siete formas.** `FORMS` con siete columnas; ropa de cerca y de lejos distinta en los siete;
  `tests/era_crossing.rs` sigue una partida de 200 años por las siete eras sin `--era`.
- [ ] **6. Mirar.** Hojas del catálogo, primeros planos y el pueblo en cada aspecto, abiertos y corregidos.
- [ ] **7. Documentos y entrega.** `MODELOS.md`, `PROGRESS.md`, `CLAUDE.md`; fmt, clippy, suites, wasm; subir.

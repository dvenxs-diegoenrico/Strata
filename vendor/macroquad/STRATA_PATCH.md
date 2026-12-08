# Parche de STRATA sobre macroquad 0.4.16

Copia de `macroquad 0.4.16` (crates.io) con **un único cambio**, en `src/text/atlas.rs`.
Se activa con `[patch.crates-io]` en el `Cargo.toml` raíz.

## Qué cambia

`Atlas::cache_sprite` aceptaba un glifo con `cursor_x + width < image.width`, pero lo coloca en
`x = cursor_x + GAP` (GAP = 2). Un glifo que terminaba 1..=2 px antes del borde pasaba la
comprobación, se salía del atlas y forzaba duplicar la textura sin necesidad. La condición correcta es
`cursor_x + GAP + width <= image.width` (en `usize`, sin overflow de `u16`).

Para poder probarlo sin contexto GL (`Atlas` no se puede construir sin ventana), la aritmética del
cursor se movió a `struct Cursor` / `Cursor::place` (mismo cuerpo, condición corregida). La API
pública de `Atlas` no cambia. Tests: `text::atlas::tests` (4 casos).

## Otros ajustes de empaquetado (no tocan código)

Se quitaron `examples/`, `tests/` y `Cargo.lock`, y sus entradas `[[example]]`/`[[test]]` del
`Cargo.toml`. El workspace raíz declara `exclude = ["vendor"]` para que `--workspace` no lo trate
como miembro; sus tests se ejecutan aparte (ver CI): 
`cargo test --locked --release -p macroquad --lib text::atlas`.

## Cuándo retirarlo

Cuando macroquad publique una versión con la condición corregida (comprobar `atlas.rs` de la
versión nueva): borrar `vendor/macroquad`, el bloque `[patch.crates-io]` y `exclude`, el paso de CI, y
actualizar la dependencia.

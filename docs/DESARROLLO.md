# Desarrollar Strata

La rama local `strata/desarrollo` reúne el juego Rust, las herramientas originales y el material de diseño. Abre esta carpeta como proyecto y úsala como base para los cambios.

## Arrancar

Con Rust estable, en la raíz:

```sh
cargo run --release --locked
cargo test --workspace --release --locked
```

Con Node 22 o posterior, `strata.cmd --help` en CMD de Windows o `node tools/strata.mjs --help` en macOS y Linux muestra los comandos reunidos. En PowerShell, usa `.\strata.cmd`.

| Comando | Qué hace |
| --- | --- |
| `jugar` | Abre la demo nativa. |
| `pruebas` | Ejecuta las pruebas de Rust. |
| `simular --seed 42 --years 100 --houses` | Ejecuta una campaña por consola y muestra las casas. |
| `web` | Genera el sitio estático WebAssembly en `dist/strata-web`. |
| `windows` | Crea el instalador Windows x64 con Inno Setup. |
| `mac` | Crea el DMG con las herramientas de macOS. |
| `demo-original` | Ejecuta la demo 2D de TypeScript. |
| `simular-original --seed 42 --years 10 --world lineage` | Ejecuta el simulador TypeScript con sus opciones originales. |
| `visor` | Compila y sirve el visor HD-2D con el simulador de referencia. |
| `lifeline` | Genera `dist/lifeline/index.html` con la interfaz táctil de la rama Lifeline. |
| `arte validate --root .` | Valida los recursos empaquetados con la herramienta Python original. |

`demo-original`, `simular-original`, `visor` y `lifeline` usan las dependencias TypeScript de `pnpm install --frozen-lockfile`. `visor` y `arte` usan Python 3. Para `web` instala el target `wasm32-unknown-unknown`. Véase la [guía de empaquetado](../apps/native/README.md).
Los comandos originales de `package.json`, incluido `pnpm check`, siguen disponibles.

Si Rust o Python están fuera del PATH, el lanzador acepta `STRATA_CARGO` y `STRATA_PYTHON`. Puedes guardarlas en `.strata.env` para esta copia local. Git ignora ese archivo.

## Dónde hacer cambios

| Si quieres cambiar… | Carpeta o referencia |
| --- | --- |
| Población, hogares, mercado, salud y cronología | [Motor Rust](../packages/sim-rust/src/campaign/) |
| Cámara, interfaz y animaciones | [App nativa](../apps/native/src/) |
| Valores de balance, terreno y reglas de la población | [Datos](../data/) y [guía de migración](RUST_MIGRATION.md) |
| Diseño y dirección visual | [Diseño](DESIGN.md) y [biblia de arte](ART_BIBLE.md) |
| Documentos y comandos de las ramas de referencia | [Índice de las diez ramas](ramas/README.md) |

Corre las pruebas después de cambiar reglas. Si una regla cambia el resultado de una partida guardada, revisa la versión del replay. Para comparar una variante con su implementación exacta, usa la revisión indicada en el índice, por ejemplo `git show origin/claude/life-choose:docs/VIEW_BRIDGE.md`.

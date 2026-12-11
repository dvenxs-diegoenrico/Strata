# Desarrollar Strata

Instala Rust estable y abre la raíz del repositorio. El lanzador y las herramientas se ejecutan con Cargo.

```sh
cargo strata --help
cargo strata jugar
cargo strata pruebas
```

| Comando | Qué hace |
| --- | --- |
| `cargo strata jugar` | Abre el juego en Bevy (3D, estilo de la Biblia de arte v2). |
| `cargo strata clasico` | Abre el juego anterior en macroquad, mientras exista. |
| `cargo strata visor` | Abre el juego anterior en su relieve 3D. |
| `cargo strata vida` | Abre el juego anterior con la ficha de vida seleccionada. |
| `cargo strata pruebas` | Ejecuta las pruebas del workspace Rust. |
| `cargo strata simular --seed 42 --years 100 --houses` | Ejecuta una campaña sin gráficos y muestra sus casas. |
| `cargo strata web` | Escribe la versión para navegador (WebGPU) en `dist/strata-web`. |
| `cargo strata servir` | Sirve esa carpeta en la dirección local del puerto 8080. |
| `cargo strata windows` | Crea el instalador de Windows con Inno Setup. |
| `cargo strata mac` | Crea el DMG en una Mac con las herramientas de Apple. |
| `cargo strata arte list` | Muestra el catálogo de atlas y escenas. |
| `cargo strata arte validate` | Comprueba dimensiones, paleta, nombres y reglas de ruido. |
| `cargo strata arte build` | Reconstruye los atlas desde los PNG fuente y las sustituciones manuales en `dist/art`. |

Los comandos de empaquetado aceptan una carpeta de salida. Windows acepta además la ruta de `ISCC.exe`, o puedes fijarla con `STRATA_ISCC`. El navegador requiere el target `wasm32-unknown-unknown` y `wasm-bindgen` en la misma versión que fija `Cargo.lock` (el comando dice cuál instalar si falta). La versión web usa WebGPU, que tienen Chrome, Edge y Safari recientes, porque la tinta del estilo lee la profundidad de la escena; guarda la partida en el almacenamiento del navegador.

## Dónde hacer cambios

| Área | Carpeta |
| --- | --- |
| Población, hogares, mercado, salud y cronología | [Motor Rust](../packages/sim-rust/src/campaign/) |
| Cámara, interfaz, guía y animaciones | [App](../apps/native/src/) |
| Valores de balance, terreno y reglas de población | [Datos](../data/) |
| Empaquetado, servidor web y validación de arte | [Herramientas Rust](../tools/strata/src/) |

`assets/packed/manifest.json` indica el rectángulo de cada recurso. `arte build` toma el PNG del catálogo y da prioridad a `assets/hand_refined/<id>.png` si existe. La salida incluye escenas, paletas y mapas auxiliares ya preparados. El comando recompone los atlas. Para regenerar el arte procedural desde recetas, consulta la revisión histórica.

Corre las pruebas después de modificar reglas. Si el cambio altera el resultado de una partida guardada, revisa la versión del replay.

## Referencias históricas

El [índice de ramas](ramas/README.md) conserva los documentos y comandos originales. El [árbol 0.7.1](https://github.com/dvenxs-diegoenrico/Strata/tree/f7d76a43455bd2129d7ad5a14b1621e8f76e35be) incluye TypeScript, Lifeline, el visor Three.js y el programa procedural Python. Los comandos activos `visor` y `vida` abren las vistas del juego Rust.

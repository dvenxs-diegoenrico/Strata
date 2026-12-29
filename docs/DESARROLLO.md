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
| `cargo strata jugar -- --decisiones` | Lo mismo, con la vida que sigues en tus manos: planeas cada año y te pregunta si roba, si se casa, qué oficio toma a los 16, quién asciende en él, qué responde si sospechan de ella, si esconde el gravamen, si ayuda a un vecino, si se marcha y de qué lado está en un alzamiento; el menú deja empezar con una persona adulta, con alguien joven o al nacer; de niño, qué hace si un padre enferma, si le culpan de lo de un hermano, si le retan, si se burlan o si se va un amigo; en el panel Vida, «Nacer en otra casa» empieza otra desde la cuna, y «Su gente» enseña a quién conoce esa vida, qué piensa cada cual de ella y por qué, y qué puede hacer con cada uno (capas `choices`, `promotions`, `surprises`, `childhood`, `childhood_surprises`, `ties` y `psyche`; enciende también la pestaña «Mente»). En una captura: `--panel gente`, `gente:charla` o `visita`. |
| `cargo strata jugar -- --gobierno` | Lo mismo, y en «Quién lleva qué» (panel Gobierno) nombras además a quien está al frente de cada cargo (capa `posts`, en pruebas; se puede sumar a `--decisiones`). |
| `cargo strata jugar -- --carreras` | Lo mismo, y la gente sigue también los oficios de la tierra y los cargos del pueblo (capas `land` y `offices`, apagadas en las partidas normales): pastores, mineros, jueces, soldados... En una captura: `--carreras --captura x.png --dias 700 --panel vida --escena cargo --sigue Judicatura`. |
| `cargo strata jugar -- --propiedad` | Lo mismo, y cada campo y cada casa tiene dueño: se compra, se vende, se alquila y se hereda (capa `holdings`, en pruebas; se suma a las otras). |
| `cargo strata jugar -- --mente` | Lo mismo, y todos tienen vida interior: la ficha de la vida que sigues (`V`) gana la pestaña «Mente», con lo que siente y por qué, su carga, su carácter y lo que recuerda; las líneas con `›` abren el suceso (capa `psyche`, en pruebas; se suma a las otras). En una captura: `--mente --captura x.png --dias 13440 --panel mente`, o `mente:duelo`, `mente:carga`, `mente:calma`, `mente:recuerdos`, `mente:infancia` y `mente:dilema` para elegir a quién. |
| `<canvas id="strata" data-opciones="--decisiones --mente">` | Lo mismo en el navegador: la página dice con qué empieza (solo `--decisiones`, `--gobierno` y `--mente`) |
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

`cargo strata windows` y `mac` compilan con el perfil `dist` y `web` con el perfil `web` (`Cargo.toml`): tardan mucho más que `--release` y dejan un programa bastante más pequeño, sin cambiar las cuentas de la simulación. Si la máquina tiene `wasm-opt` 134 o posterior (del paquete `binaryen`; la 108 de Ubuntu rompe el módulo y no se usa), `cargo strata web` lo usa para reducir un poco más el módulo; no es necesario. El juego lleva dentro solo el arte que lee: `apps/bevy/build.rs` saca de `assets/` esas copias pequeñas al compilar, así que un sprite nuevo de otra familia hay que pedirlo ahí. `packages/inventory` es un sustituto vacío del crate del mismo nombre, para que el enlazador pueda quitar la reflexión de Bevy que nadie usa.

## Dónde hacer cambios

| Área | Carpeta |
| --- | --- |
| Población, hogares, mercado, salud y cronología | [Motor Rust](../packages/sim-rust/src/campaign/) |
| Cámara, vista 3D y animaciones | [App](../apps/bevy/src/) |
| Texto de los paneles, guía y partida guardada | [Paneles](../packages/panels/src/) |
| Valores de balance, terreno y reglas de población | [Datos](../data/) |
| Empaquetado, servidor web y validación de arte | [Herramientas Rust](../tools/strata/src/) |

`assets/packed/manifest.json` indica el rectángulo de cada recurso. `arte build` toma el PNG del catálogo y da prioridad a `assets/hand_refined/<id>.png` si existe. La salida incluye escenas, paletas y mapas auxiliares ya preparados. El comando recompone los atlas. El arte procedural se regenera desde sus recetas (`data/art/recipes`) con `tools/art-gen`.

Quién trabaja en qué y quién está al frente de cada cargo, por pueblo: `cargo run --release -p strata-sim --bin strata-report -- --juego --hands --posts`.

De quién es cada campo y cada casa, quién vive de alquiler, la mayor hacienda con su historia y cuántas familias siguen arriba 25 años después:
`cargo run --release -p strata-sim --bin strata-report -- --juego --holdings`. En el juego, con `--propiedad`, `N` pinta la tierra por dueños y un clic en una casa o en un campo abre su página;
en una captura: `--duenos si`, `--panel hacienda` o `--panel campo`.

Quién muele, hornea y hace cerveza, desde qué año, y cuánto gastan las casas en ello: `cargo run --release -p strata-sim --bin strata-report -- --juego --goods`.

Para ver si lo que se elige cada año cambia una vida: `cargo run --release -p strata-sim --bin strata-report -- --juego --choices --live 16 --seed 1` (unos dos minutos por semilla).

Corre las pruebas después de modificar reglas. Si el cambio altera el resultado de una partida guardada, revisa la versión del replay.

## Referencias históricas

El [índice de ramas](ramas/README.md) conserva los documentos y comandos originales. El [árbol 0.7.1](https://github.com/dvenxs-diegoenrico/Strata/tree/f7d76a43455bd2129d7ad5a14b1621e8f76e35be) incluye TypeScript, Lifeline, el visor Three.js y el programa procedural Python.

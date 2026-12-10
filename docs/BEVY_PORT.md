# Paso de macroquad a Bevy

Estado: **partes 1 a 3 hechas** en la rama `strata/bevy`. Decisión del 10 de diciembre de 2026: el juego pasa a Bevy
para llegar a la calidad de la Biblia de arte v2 (borrador vivo, fuera del repo; cuando se cierre, reemplaza a
`docs/ART_BIBLE.md`). Las reglas de la v2 que guían este plan:

- El 3D es la única forma de ver el mundo. Al alejarse se ve distinto, pero sigue siendo 3D (no hay mapa 2D aparte).
- Escalera de zoom continua: Planeta, Región, Pueblo, Calle, Edificio, Persona; Mente vive en la interfaz.
- Personas en tres formas según la distancia: sprite, modelo sencillo con tinta, modelo dibujado a mano.
- Capa de cómic: animación en dos, contorno de tinta y efectos dibujados siempre; tramas y rayado solo en sombras y acción.
- Pixel art dentro del 3D: paleta oficial, un texel por píxel a zoom de referencia, cámara ajustada a la rejilla,
  una sola luz dominante.
- Calidad de primer nivel en luz, densidad y estabilidad (sin parpadeo al girar o acercar).

## Qué se conserva y qué se reescribe

| Parte | Destino |
| --- | --- |
| `packages/sim-rust` (`strata-sim`) | **Se conserva entera.** Sigue pura y sin dependencias de motor. Bevy solo la lee y le manda comandos. |
| `data/` | Se conserva. El render lee la paleta y el terreno de aquí, nada se escribe a mano en Rust. |
| `tools/art-gen`, `assets/packed`, `cargo strata arte` | Se conservan. Las texturas de pixel art de las partes 3 y 4 salen de aquí. |
| `tools/strata` | Se conserva; gana `cargo strata bevy`. Empaquetado web/Windows/Mac pasa a Bevy en la parte 7. |
| `apps/native` (macroquad, ~16 mil líneas) | Se reescribe por partes en `apps/bevy`. Sigue siendo el juego por defecto hasta la parte 7. |
| `vendor/macroquad` | Se borra cuando `apps/native` se retire (parte 7, con tu sí). |
| `tools/viewer-3d` (Three.js) | Referencia visual del HD-2D; se retira cuando Bevy lo supere. |

Regla del puente: la presentación nunca escribe estado de la simulación salvo por comandos (regla 9 de `CLAUDE.md`).
En Bevy eso queda así: el `World` vive en un recurso `Sim`; los sistemas de vista lo piden como `Res<Sim>` (solo
lectura) y únicamente el reloj (`advance_sim`) y los comandos del jugador lo piden como `ResMut<Sim>`.

## Partes, en orden

1. **Base de Bevy** (hecha). Crate `apps/bevy` (`strata-bevy`) en el workspace, sin ser el miembro por defecto.
   Campaña con las mismas reglas que el juego (`CampaignOptions::GAME`, movido a `strata-sim` para no duplicarlo),
   reloj de simulación con las velocidades del juego, relieve 3D del terreno generado por la simulación (columnas
   hexagonales con la paleta oficial), mar, una luz dominante, una cámara única de órbita y zoom continuo con la
   escalera de escalas, y una línea de estado con fecha, escala y velocidad. Pruebas: malla del relieve, reloj,
   escalera de zoom y una app sin ventana que avanza la simulación igual que la simulación sola.
2. **Render con el estilo v2** (hecha). La cámara 3D dibuja en una imagen chica (un píxel de arte = 3 píxeles de
   pantalla, `look::PIXEL`) que se muestra sin filtro. La cámara se coloca en la rejilla de píxeles de su propio
   plano y la fracción sobrante desliza la imagen, así el paneo es suave y la costa no parpadea. `ToonMaterial`
   (`shaders/toon.wesl`) ilumina en tres bandas (luz, media, sombra) con sombras proyectadas, pone trama diagonal
   solo en la sombra, con un azul de la paleta, y dibuja tinta de un píxel donde la profundidad salta (siluetas) o
   la superficie dobla (bordes de terraza, del lado que mira arriba). Pruebas: el paneo lateral mueve el plano del
   foco en píxeles enteros y el deslizamiento devuelve la imagen a donde la ve la cámara real. La CI dibuja un
   cuadro en Linux con GPU por software y falla si sale casi liso (shader roto).
   Pendiente para cuando haya edificios y personas: el giro libre y el zoom todavía mueven píxeles (la rejilla
   solo arregla el paneo); se decide si el giro va en pasos al ver escenas con detalle.
3. **Isla con su arte** (hecha). Decisión del 10 de diciembre de 2026: **terreno por semilla**; la isla autorada
   (`island_layout.json`) no pasa a 3D y todo sale del terreno generado. El atlas de pixel art (`assets/packed`,
   `atlas.rs`) da el dibujo del suelo: cada cara de arriba lleva la celda de su sprite y el shader multiplica el color
   de la paleta por la luz del texel dividida por la luz media del sprite, con el atlas repetido en el mundo a 24
   texels por unidad; de lejos, cuando un texel cubre más de un par de píxeles, el dibujo se apaga a color liso.
   Ríos y lagos se ven como agua somera. `seasons.rs` lee la estación del mes y la sequía de cada pueblo: los campos
   de cultivo (tierra fértil de pueblos habitados) cambian de color por estación y se secan en sequía, y en invierno
   cae nieve en tramado sobre las caras abiertas, más en lo alto. `scenery.rs` construye en 3D, con caras planas y
   tinta: el ayuntamiento con torre en la plaza de cada pueblo habitado, casas según la población (una por cada 10
   personas, hasta 48) con estilo propio por pueblo, ruinas bajas por las casas que faltan tras un daño, y árboles
   (pinos en bosque, copas en selva, pantano y llanura) que cambian de color con la estación. Todo se reconstruye
   solo cuando cambia lo que lo decide (estación, sequía, casas). Opciones nuevas de captura: `--pueblo P` y
   `--dias N`. Pendiente: animación del agua, lluvia y nubes, obras de Puerto (llegan con los comandos de
   fundación en la parte 6) y medir en una GPU real.
4. **Personas.** Tres formas por distancia con el mismo kit de capas, animación en dos, todo movido por el estado
   real (quién trabaja, quién está enfermo, quién viaja).
5. **Interfaz.** Paneles del juego (crónica, censo, linaje, gobierno, historias, cartas, guía) en Bevy UI, en
   español, con la interfaz editorial de la v1. Lo que hoy es lógica de texto dentro de `apps/native` se saca a
   funciones puras compartidas para que los dos juegos muestren lo mismo durante la transición.
6. **Juego completo.** Menú, partidas guardadas y repeticiones, tutorial, modo Vida, decretos y comandos. Lista de
   paridad contra macroquad.
7. **Cambio de juego por defecto.** WebAssembly (WebGL2/WebGPU), empaquetado en `cargo strata`, `strata-bevy` pasa a
   ser el miembro por defecto y se retiran `apps/native` y `vendor/macroquad`. Mezclar a `main` y borrar solo con tu sí.

## Riesgos

- **Bevy cambia su API cada pocos meses.** Se fija la versión (0.20) y se actualiza a propósito, en una rama.
- **Tiempo de compilación y de CI.** Bevy tarda en compilar. Va en su propio trabajo de CI para que las pruebas de
  la simulación sigan igual de rápidas, con solo las funciones de Bevy que se usan (sin audio ni mandos por ahora).
- **La interfaz es la parte más grande.** `apps/native/src/main.rs` y sus paneles son interfaz inmediata; en Bevy es
  interfaz retenida. Es reescritura, no traducción.
- **Web.** La tinta lee la profundidad y las normales del prepase dentro del material; WebGL2 no lo permite, así
  que la web necesitará WebGPU o un contorno distinto para WebGL2 (parte 7).
- **Modelos dibujados a mano.** El generador de arte hace sprites 2D. Los modelos de cerca necesitan producción en
  Blender (u otra herramienta); se planean en la parte 4.
- **Estabilidad del píxel al girar.** El HD-2D con giro libre parpadea. Posible solución: giros en pasos o
  re-muestreo con la cámara ajustada a la rejilla; se mide en la parte 2.

## Cómo correrlo

```sh
cargo strata bevy                    # o: cargo run --release -p strata-bevy
cargo test -p strata-bevy --locked   # pruebas de la vista nueva
```

Controles: arrastrar con el botón izquierdo o Q y E giran, la rueda acerca y aleja, WASD o flechas
mueven el foco, espacio pausa, 1 a 4 cambian la velocidad. `cargo strata bevy -- --captura vista.png` guarda una
imagen y cierra (opciones: `--cuadros N`, `--distancia D`, `--pueblo P` para mirar el pueblo 1 a 5,
`--dias N` para avanzar la partida antes); sale con código 3 si el cuadro sale casi liso.

En Linux, Bevy necesita `libwayland-dev` y `libxkbcommon-dev` para compilar (los mismos que instala la CI).

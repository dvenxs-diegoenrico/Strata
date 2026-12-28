# Paso de macroquad a Bevy

Estado: **partes 1 a 6 hechas y la 7 en curso** en la rama `strata/bevy`. Decisión del 10 de diciembre de 2026: el juego pasa a Bevy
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
| `tools/strata` | Se conserva. Desde la parte 7, `jugar`, `web`, `windows` y `mac` usan Bevy; `clasico`, `visor` y `vida` se fueron con macroquad. |
| `apps/native` (macroquad, ~16 mil líneas) | Se reescribió por partes en `apps/bevy` y se retiró el 13 de diciembre de 2026. |
| `vendor/macroquad` | Se borró con `apps/native`. |
| `tools/viewer-3d` (Three.js) | Retirado el 23 de diciembre de 2026 (solo quedaba su README); el código está en la revisión 0.7.1. |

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
4. **Personas** (hecha). `people.rs`. Cada persona tiene un kit de capas que no cambia con la distancia: tono de
   piel (de familia, con un tono más claro u oscuro dentro de ella; los genes de la simulación son capacidades, no
   aspecto), pelo propio que se vuelve gris a los 58 y blanco a los 72, tinte de ropa compartido por el hogar, uno de
   los 12 personajes dibujados del atlas según su sexo, y tamaño de niño antes de los 13. Formas por píxeles de arte
   que mide la persona en pantalla: menos de 1.2, no se dibuja; hasta 14, el sprite del atlas de pie en el 3D,
   girado solo en el eje vertical hacia la cámara, a 24, 12 o 6 texels según la distancia, con piel, pelo y ropa
   recoloreados con el kit y volteado al caminar a la izquierda; desde 14, un modelo de bloques con tinta y luz del
   juego (piernas, cuerpo, brazos, cabeza y pelo, posado); desde 24, el mismo modelo con zapatos, cinturón, ojos y
   pelo largo. Qué hace cada quien sale del estado real del día: enfermos sentados en su puerta, quien recibió
   ración la lleva a casa, con hambre se queda cabizbajo en su puerta, trabajo y ahorro van y vienen por los surcos
   del campo (de ida caminando, de vuelta cargando), socializar y ayudar en la plaza (celebran si el ánimo está muy
   alto), riñas en la plaza, rezo y estudio junto al ayuntamiento, gasto comiendo en la plaza, descanso en la
   puerta, y juego, ocio y tareas yendo de casa a la plaza. Se muestran hasta 8, 18 o 32 personas por pueblo según
   lo cerca de la cámara, nunca más de una de cada ocho. Animación en dos: la posición y el dibujo cambian 12 veces
   por segundo y el paso tiene 4 dibujos a 6 por segundo. La cámara ahora se acerca hasta 1.2 (antes 2.5) para ver
   a una persona de unos 30 píxeles de arte, y el foco sigue la altura del suelo al moverse. Pruebas: cada personaje
   tiene todas sus poses a tres tamaños, el kit sale de la paleta y es igual en cada lectura, una casa viste igual,
   cada quien queda en su pueblo con el plan que dice la simulación, el movimiento va en pasos, lejos no se dibuja
   nada, a media distancia un sprite plano y cerca un modelo, y una app sin ventana dibuja gente al acercarse a un
   pueblo. Pendiente: los viajes entre pueblos (la simulación no tiene hoy a nadie en camino), la hora del día (la
   simulación avanza por días enteros), dormir de noche, y los modelos dibujados a mano de cerca, que siguen siendo
   de bloques hasta que haya producción en Blender.
5. **Interfaz** (hecha). Librería nueva `packages/panels` (`strata-panels`), pura y sin motor: lee la simulación y
   arma cada panel como una hoja (título, subtítulo, pestañas, dos columnas de renglones, medidores, barras, filas
   que abren algo, páginas y botones) más la navegación (`View`: pestaña, página, qué fila está abierta). El juego de
   macroquad ya usa de ahí las fechas y el recorte de texto, los sucesos de la crónica, el icono de cada historia y
   el estado, los datos y los hitos de la ficha del censo, así los dos juegos dicen lo mismo. En Bevy, `panels.rs`
   dibuja la hoja con Bevy UI en el estilo editorial (papel verde oscuro, borde fino, títulos y fechas en dorado, la
   misma letra Atkinson Hyperlegible) sobre la vista oscurecida. Paneles: crónica (con detalle y su causa), historias,
   linaje y estadísticas, censo del pueblo más cercano o de toda la isla con la ficha de cada persona, gobierno de
   cada pueblo (solo lectura: legitimidad, descontento, tesoro, leyes, grupos, avisos, relaciones y guerras) y guía.
   Teclas: C, H, F, P, O y G abren o cierran, Esc cierra, flechas izquierda y derecha pasan de página, Tab cambia de
   pestaña, retroceso vuelve del detalle; el ratón pulsa botones y filas. Con un panel abierto la cámara se queda
   quieta. Nueva opción de captura: `--panel` (cronica, historias, linaje, censo, gobierno o guia). Pruebas: cada
   panel tiene título y contenido, la crónica abre un suceso y vuelve, cuenta sus páginas, las páginas paran en los
   extremos, la ficha del censo muestra a la persona, las pestañas dan la vuelta, cada tecla abre un panel distinto
   sin chocar con la cámara, y una app sin ventana abre la crónica con C, mantiene la cámara quieta y cierra con Esc.
   Pendiente para la parte 6: las cartas y la ficha de la vida seguida (llegan con el modo Vida), las órdenes del
   gobierno (diques, cuarentena, evacuación, cortafuegos), la búsqueda y los filtros del censo, los iconos de las
   historias y medir la interfaz en pantallas chicas.
6. **Juego completo** (hecho). `strata-panels` gana lo que faltaba para jugar, también sin motor: las órdenes del
   jugador (`Command`: diques, cuarentena, evacuar, cortafuegos, decreto, oficio, actividad, avanzar hasta la decisión
   y seguir una vida), que se aplican a la simulación como comandos registrados, así una partida guardada los repite
   igual; el panel Vida (la persona seguida: necesidades, rasgos, reputación, deuda, actividad programada con vista
   previa antes de confirmar, oficio y su camino, próximas puertas y el resultado de la jornada); el panel Decretos
   (bendiciones por pueblo con su costo en providencia y la sequía, que pide confirmación); los botones de órdenes
   en el gobierno, solo las que el mundo permite en ese momento; "Seguir esta vida" en la ficha del censo; el menú
   de inicio (`menu::Title`: nueva partida con semilla escrita o al azar y dificultad, cargar, volver, guardar,
   guía); la guía de primera jugada (`tutorial`); y la partida guardada (`save`), que pasó de `apps/native` a la
   librería, así los dos juegos leen y escriben el mismo archivo. En Bevy, `game.rs` dibuja el menú en una columna
   sobre la isla y la franja de la guía abajo; la isla se detiene mientras el menú o la bienvenida están en
   pantalla; una partida nueva o cargada quita la isla vieja y construye la nueva. Teclas nuevas: V vida, B
   decretos, F5 guarda, F9 carga, Esc sin panel abre el menú, Intro en la bienvenida empieza la guía. Opciones de
   captura nuevas: `--panel vida|decretos`, `--menu si` e `--inicio si`. Pruebas nuevas: el censo sigue una vida y el
   panel Vida avanza su turno, una bendición gasta providencia y la sequía pregunta antes, el gobierno ofrece solo
   las órdenes posibles, la guía va de la bienvenida al resultado, el menú (semilla, dificultad, teclado), la
   partida guardada en disco ida y vuelta, y en la app sin ventana: el menú detiene la isla y una partida nueva la
   reconstruye, guardar y cargar devuelven el mismo mundo, y el panel Vida sigue a una persona y toma su turno.

   Paridad con macroquad:

   | Hecho en Bevy (partes 6 y 8) | Pendiente |
   | --- | --- |
   | Menú de inicio, semilla, dificultad y vista previa del mundo | Medir la interfaz en pantallas chicas |
   | Guardar y cargar (archivo compartido) | Probar la web en un navegador con WebGPU |
   | Modo Vida, actividades, cartas y legado al morir | |
   | Decretos, sequía y mudanza de un hogar | |
   | Órdenes del gobierno, abasto entre pueblos | |
   | Fundar Puerto, sus obras e inspector de desarrollo | |
   | Censo con búsqueda, filtros y seguidos | |
   | Crónica, historias con insignias, linaje, guía | |
7. **Cambio de juego por defecto** (en curso). Hecho: `strata-bevy` es el miembro por defecto del workspace y
   `cargo strata jugar` lo abre (el juego de macroquad queda en `cargo strata clasico`, `visor` y `vida`). La web usa
   WebGPU, no WebGL2, porque la tinta lee la profundidad y las normales del prepase: `cargo strata web` compila con el
   perfil `web` (optimizado por tamaño), pasa el módulo por `wasm-bindgen` (la versión que fija `Cargo.lock`; el
   comando dice cómo instalarla) y deja `index.html`, `strata.js`, `strata_bg.wasm` y las licencias en
   `dist/strata-web`. La página avisa en español si el navegador no tiene WebGPU. En la web la partida se guarda en el
   almacenamiento del navegador, con la misma clave y el mismo formato que la web de macroquad. `cargo strata servir`
   sirve cualquier página, script o módulo de esa carpeta. `cargo strata windows` y `mac` empaquetan `strata-bevy`
   (versión 0.15.0, mismo identificador de instalación, así reemplaza a la demo anterior). La letra y su licencia
   pasaron a `assets/fonts`, donde las leen los dos juegos. La CI de Bevy arma la versión web en Linux y la guarda
   como artefacto `strata-web`. `apps/native` y `vendor/macroquad` se retiraron el 13 de diciembre (`74d9ab9`).
   Pendiente: probar la web en un navegador con WebGPU.
8. **Paridad con macroquad** (hecho). `strata-panels` gana, sin motor, lo que le faltaba a Bevy del
   juego de macroquad. Abasto (R): grano por pueblo, quién comió el último día y por qué no, envíos por tierra o en
   barco y reparto de emergencia; en sequía, trasladar un hogar a otro pueblo de la isla con cupo. Censo con búsqueda
   por nombre o número, filtros por estado, la lista de seguidos (S marca a la persona abierta) y su familia. Al morir
   la vida seguida la partida se pausa con una despedida: causa, fecha, hijos y quién puede seguir el linaje. Las
   cartas de decisión se ofrecen solas al llegar, pausan el reloj y se pueden dejar para luego una semana. Una
   partida nueva empieza eligiendo en la isla dónde fundar Puerto, con las casillas posibles resaltadas en 3D; luego
   su cuadrilla levanta huerto y pesquería (T) en las casillas que se pulsan. Inspector de desarrollo (I) con los
   datos de cada pueblo y de la casilla pulsada. Los paneles que eligen casillas se acoplan a la derecha para dejar
   la isla a la vista. La vista previa del mundo es la propia isla 3D detrás del menú: antes de empezar se reconstruye
   para la semilla escrita (cuando lleva 0,35 s sin cambiar) y una ficha dice su forma, clima, tamaño e islas, y lo
   que da la casilla bajo el cursor; con una partida en curso, la isla de fondo sigue siendo la partida. Las
   historias llevan su insignia de `assets/packed/icons.png`. La cámara ya no se crea de nuevo con cada isla: una
   cámara creada mientras compilaban los shaders podía quedarse en blanco. Opciones de captura nuevas: `--panel
   abasto|fundar|obras|inspector`. Pruebas nuevas: abasto y raciones, mudanza en sequía, despedida y linaje, cartas,
   fundar y construir, inspector, vista previa del menú, insignias de cada historia y, sin ventana, que fundar
   Puerto reconstruye la isla con la misma cámara.
9. **Retiro de macroquad** (hecho, 13 de diciembre de 2026, con tu sí). Se borraron `apps/native`,
   `vendor/macroquad` y el adaptador web de macroquad (`tools/strata/vendor`); el lanzador pierde `clasico`, `visor` y
   `vida`, y la CI deja de compilar macroquad. La guía para jugar y empaquetar pasó a `apps/bevy/README.md`. Los
   guardados del juego anterior se siguen cargando: el formato y el archivo son los mismos.

10. **Pasada HD-2D** (hecha, primera versión). `hd2d.rs` y `shaders/hd2d_post.wesl` (portado de `assets/hd/shaders/hd2d_post.wgsl`
   de la rama `rust-art`): el nodo de interfaz que muestra la imagen chica lleva un `UiMaterial` que la lee y le añade
   desenfoque tilt-shift (en píxeles de arte, así que sale a bloques), brillo de lo claro, viñeta y la luz de la hora.
   La luz de la hora sigue al cielo (`sky.rs`), que lleva un día propio y lento: un día de juego dura un segundo a velocidad 1 y
   parpadearía. **F2**
   la apaga para comparar; `--captura x.png --hd no` también. Con la pasada entran dos texturas HD (`assets/hd/textures`, copiadas de `rust-art`, achicadas a 128 px al cargar para que un
   texel valga cerca de un píxel de arte): el mapa de normales del agua da destellos del tamaño de un píxel en mares y ríos
   (`WATER` en `relief.rs`, solo de cerca) y la máscara de nubes pasa sombras de nube, en dos pasos, sobre mar y tierra. Siguen
   la misma tecla F2 y `--hd no`. Las demás texturas HD de suelo (hierba, roca, arena...) **no** se usaron: a 512 px por unidad
   romperían la regla de un texel por píxel de la paleta; decidir si reemplazan al atlas o se quedan fuera.
   Pendiente: probarla con una GPU real y en WebGPU, y afinar la fuerza a ojo.

11. **Kit de modelos** (en curso). 121 modelos en `apps/bevy/src/kit/` (personajes, naturaleza, edificios, herramientas,
   objetos, desastres y terrenos) con proporciones en metros, bucles de animación de 12 dibujos y un modo catálogo
   (`--catalogo`, `--animar`). `crisis.rs` ya pone en la isla los signos de incendio, crecida, cuarentena, rebelión y
   guerra que dice la simulación. Detalle y renders en [MODELOS.md](MODELOS.md).

## Riesgos

- **Bevy cambia su API cada pocos meses.** Se fija la versión (0.20) y se actualiza a propósito, en una rama.
- **Tiempo de compilación y de CI.** Bevy tarda en compilar. Va en su propio trabajo de CI para que las pruebas de
  la simulación sigan igual de rápidas, con solo las funciones de Bevy que se usan (sin mandos por ahora; el audio de Bevy, solo en Windows y Mac).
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
cargo strata jugar                   # o: cargo run --release (Bevy es el miembro por defecto)
cargo strata web && cargo strata servir   # la versión para navegador, en http://127.0.0.1:8080
cargo test -p strata-bevy --locked   # pruebas de la vista nueva
```

Controles: arrastrar con el botón izquierdo o Q y E giran, la rueda acerca y aleja, WASD o flechas
mueven el foco, espacio pausa, 1 a 4 cambian la velocidad. C crónica, H historias, F linaje, P censo, O gobierno y
G guía, V vida, B decretos, R abasto, T obras de Puerto e I inspector; Esc cierra el panel o, sin panel, abre el
menú. Con las obras o el inspector abiertos, un clic en la isla elige la casilla. F5 guarda y F9 carga. `cargo strata jugar -- --captura vista.png` guarda una
imagen y cierra (opciones: `--cuadros N`, `--distancia D`, `--pueblo P` para mirar el pueblo 1 a 5,
`--dias N` para avanzar la partida antes, `--panel P` para abrir un panel (también `abasto`, `fundar`, `obras` e
`inspector`), `--menu si` y `--inicio si` para el
menú y la bienvenida); sale con código 3 si el cuadro sale casi liso.

En Linux, Bevy necesita `libwayland-dev` y `libxkbcommon-dev` para compilar (los mismos que instala la CI).

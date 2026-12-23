# El kit de modelos 3D

Modelos pequeños de lo que vive en la isla, hechos en código con caras planas pintadas con la paleta oficial, igual
que las casas y los árboles de `scenery.rs`. El material toon les pone las tres bandas de luz, la trama de la sombra
y la tinta. Viven en `apps/bevy/src/kit/`.

| Grupo | Clave | Modelos | Archivo |
| --- | --- | --- | --- |
| Personajes | `personajes` | 19 (12 oficios y edades, 7 en crisis) | `figures.rs` |
| Naturaleza | `naturaleza` | 17 | `nature.rs` |
| Edificios | `edificios` | 18 | `buildings.rs` |
| Herramientas | `herramientas` | 17 | `tools.rs` |
| Objetos | `objetos` | 22 | `props.rs` |
| Desastres | `desastres` | 12 | `disasters.rs` |
| Terrenos | `terrenos` | 16 | `terrain.rs` |

Total: 121 modelos. Los renders están en [`docs/modelos/`](modelos/): una lámina por grupo, la fila a escala real
(`escala.png`), cuatro bucles animados (`.gif`) y los signos de crisis puestos en la isla (`crisis_en_la_isla.png`).

## Reglas de un modelo

- Es una función pura que se dibuja en el origen, de pie en el suelo (y = 0) y mirando a +z. Sin azar ni reloj.
- Solo colores de la paleta, pedidos por nombre (`b.color("terracotta")`). Un nombre que no existe hace fallar la prueba.
- Escala del juego: una unidad es un hexágono; **una persona mide 0,075 unidades y representa 1,7 m**
  (`kit::PERSON`, `kit::METRES_PER_UNIT`). Una puerta mide lo que una persona y una casa, unas tres.
- Cada grupo tiene un rango de alturas en metros (`Group::heights`) que las pruebas hacen cumplir, además de
  proporciones entre modelos: una niña es más baja que un adulto, una herramienta de mano no pasa de la cabeza, una
  casa quemada no es más alta que una sana y el humo sube por encima de los tejados.
- Menos de 1 500 triángulos, normales unitarias, y el mismo resultado cada vez que se construye.

## Animación

Un bucle son 12 dibujos a 12 por segundo (`kit::motion`), la «animación en dos» de la capa de cómic: pocos dibujos y
cambios de pose claros. El modelo pregunta al constructor en qué dibujo va (`b.step`, `b.phase()`, `b.wave(desfase)`)
y dibuja esa pose; en reposo (`step: None`) nada cambia.

- **Personas:** caminan (6 dibujos) y, si llevan una herramienta de trabajo, la levantan y la bajan (6 dibujos). Lo que
  se carga (balanza, cubo, estandarte, antorcha, báculo) no se blande.
- **Desastres:** las llamas saltan, el humo sube sin parar, el agua de la crecida respira y arrastra restos, la lava
  avanza y retrocede, la plaga se come el campo, la ceniza se acumula y las banderas ondean.
- **Terrenos:** crestas en el mar, espuma que baja por el río, el brillo de la lava, hierba y juncos al viento.
- **Plantas:** `motion::sway` dobla con el viento cualquier modelo de naturaleza cuyo id lo pida (pino, árbol, roble,
  palmera, arbusto, juncos, trigo, flores, huerto, matorral), más cuanto más arriba y sin mover el pie. Rocas, tocones,
  cactus y árboles quemados no se mueven.

Edificios y objetos todavía no tienen movimiento propio (las aspas del molino, el fuego de la hoguera).

## En la isla

`crisis.rs` lee de la simulación lo que le pasa a cada pueblo y pone el modelo que corresponde en el suelo libre del
borde del pueblo, animado. Solo lee el mundo (regla 9).

| Estado en la simulación | Modelo |
| --- | --- |
| Aviso urgente de incendio o de erupción | Columna de humo |
| Aviso urgente de crecida | Casa inundada |
| Brote empezado con cuarentena decretada | Tienda de cuarentena |
| Rebelión en curso | Barricada |
| Guerra con otro pueblo | Campamento de guerra |

El resto del kit aún no está colocado en la isla: los pueblos siguen usando sus casas y figuras anteriores.

## Cómo verlos

```sh
cargo strata jugar -- --captura lamina.png --catalogo edificios        # una lámina con nombres y alturas
cargo strata jugar -- --captura fila.png --catalogo escala             # uno de cada tipo a su tamaño real
cargo strata jugar -- --captura bucle.png --catalogo desastres --animar 12   # bucle_00.png ... bucle_11.png
cargo strata jugar -- --captura isla.png --pueblo 1 --distancia 9 --crisis si  # los signos de crisis en un pueblo
```

Las láminas agrandan cada modelo al mismo tamaño; la fila `escala` usa una sola escala para todos. En Linux sin
pantalla, con `xvfb-run -a` delante.

## Pendiente

- Colocar en la isla los edificios, la naturaleza, los objetos y las figuras del kit según el estado de la simulación.
- Movimiento propio para edificios y objetos.
- Los objetos largos (carro, barcas, valla, dique) están tumbados a lo largo de x; al colocarlos hay que girarlos.
- Las formas compartidas del final de `buildings.rs` merecen su propio archivo (`kit/shapes.rs`).
- En la fila a escala, los nombres de los modelos más pequeños se pisan.

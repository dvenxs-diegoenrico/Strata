# El kit de modelos 3D

Modelos pequeños de lo que vive en la isla, hechos en código con caras planas pintadas con la paleta oficial, igual
que las casas y los árboles de `scenery.rs`. El material toon les pone las tres bandas de luz, la trama de la sombra
y la tinta. Viven en `apps/bevy/src/kit/`.

| Grupo | Clave | Modelos | Archivo |
| --- | --- | --- | --- |
| Personajes | `personajes` | 19 (12 oficios y edades, 7 en crisis) | `figures.rs` |
| Naturaleza | `naturaleza` | 18 | `nature.rs` |
| Edificios | `edificios` | 27 | `buildings.rs` |
| Herramientas | `herramientas` | 17 | `tools.rs` |
| Objetos | `objetos` | 38 | `props.rs` |
| Desastres | `desastres` | 16 | `disasters.rs` |
| Mudanzas | `mudanzas` | 4 | `journey.rs` |
| Quemados | `quemados` | 7 | `scorched.rs` (lo que el fuego y la ceniza hacen a cualquier casa) |
| Levas | `levas` | 42 (7 eras, tres bandos, dos figuras) | `levies.rs` |
| Terrenos | `terrenos` | 16 | `terrain.rs` |
| Poses | `poses` | 8 (las poses de una vida, sobre aldeanos de distintos oficios) | `figures.rs` |
| Animales | `animales` | 8 (gallina, oveja, perro y gato, parados y andando) | `animals.rs` |
| Enseres por era | `enseres` | 31 (patios, campos, puerto y obras) | `later.rs` |
| Orígenes | `origenes` | 24 (casas, edificios, patio y enseres del primer aspecto) | `origins.rs` |
| Internet | `internet` | 20 (lo mismo, del quinto) | `network.rs` |
| Automatización | `automatizacion` | 19 (lo mismo, del sexto) | `automation.rs` |
| Atuendos | `atuendos` | 27 (los cuatro oficios en los seis aspectos que no son el agrario, y el vecino en los tres nuevos) | `figures.rs` |
| Eras | `eras` | 22 (ayuntamiento y seis edificios de oficio, en tres aspectos, y el aerogenerador) | `eras.rs` |
| Procesos | `procesos` | 28 (cuatro edificios en siete momentos de su vida) | `stages.rs` |
| Hornos y cervecerías | `hornos` | 13 (el horno del pueblo y la cervecería, un aspecto por era) | `shops.rs` |
| Técnicas | `tecnicas` | 14 (un edificio por técnica) | `works.rs` |
| Parajes | `parajes` | 16 (garza, nenúfares, pasaderas, cascada, puentes de madera, piedra y acero, roca de las gaviotas, resaca, redes, tronco caído, mariposas, osamenta, mojón, riscos, hielo) | `wild.rs` |
| Edades | `edades` | 9 (una vida a ocho edades, a su tamaño real unas junto a otras, y un herido) | `figures.rs` |
| Enfermedades | `enfermedades` | 17 (enfermos de cada mal, la señal de cada brote y lo que lo acompaña) | `ailments.rs` |
| Oficios de la tierra y cargos | `oficios` | 105 (quince escalafones en las siete eras; `--pagina N` pone uno por hoja) | `callings.rs` |
| Útiles de los oficios | `utiles` | 16 | `gear.rs` |
| Bibliotecas | `bibliotecas` | 7 (una por era) | `books.rs` |
| Puestos de mercado | `puestos` | 32 (cuatro estados en las siete eras, y cada género) | `stalls.rs` |
| Lo que se lleva | `cargas` | 30 (diez cosas, a mano, en papel y en caja) | `carry.rs` |
| Con qué se sabe la hora | `relojes` | 7 (uno por era) | `clocks.rs` |

Total: 620 modelos. Los renders están en [`docs/modelos/`](modelos/): una lámina por grupo, la fila a escala real
(`escala.png`), nueve bucles animados (`.gif`, entre ellos `oficios_en_marcha.gif`, cuatro oficios trabajando en las siete eras, `costa_en_primavera.gif`, `pueblo_vivo.gif`, un pueblo en invierno con sus chimeneas, y
`costa_viva.gif`, un pueblo costero con sus gaviotas) y los signos de crisis puestos en la isla (`crisis_en_la_isla.png`).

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

Los edificios y objetos con algo que se mueva también tienen su bucle: las aspas del molino, la hoguera y el brasero (llamas que
saltan a destiempo y una chispa que sube), el toldo del puesto, el cubo del pozo, los faroles del mercado, la bandera de la torre de
vigía y la luz del faro, que da la vuelta tras el cristal. Los demás están quietos.

Los gestos de la gente están en `kit/gestures.rs`: cada uno es un puñado de dibujos sostenidos, y el catálogo (`poses.gif`) y la isla
usan los mismos. Una figura se dobla por la cintura (`bow`), inclina y gira la cabeza (`nod`, `look`), gira los hombros (`turn`) y
cierra los ojos (`shut`).

### El viento

Todo lo que mueve el aire pregunta a `wind.rs`: `yaw()` para lo que ondea hacia +x (una bandera), `against()` para una veleta y `plume(n)` para un humo. Un modelo nuevo de
humo o de tela se hace hacia +x y se coloca con uno de los tres, nunca con el giro de su casa. Si cambia el viento, cambian también las constantes `WIND` de `toon.wesl`.
La turbina mira hacia él (`wind::facing`). Un edificio no lleva banderas propias: estandartes que cuelgan (`eras::banner`); solo vuela `prop_flag`, que la escena o la calle giran.
Lo que se mueve en los sombreadores usa `beat()`, el reloj de doce dibujos por segundo; `globals.time` solo se lee ahí (hay prueba).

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

### Pueblos

`scenery::towns` levanta cada pueblo con modelos del kit, y el tamaño del pueblo se ve en lo que construye:

| Casas en pie | Qué se ve |
| --- | --- |
| 5 o menos (aldea) | Chozas y un ayuntamiento al 75 % |
| 6 a 17 (pueblo) | Casas y un ayuntamiento al 88 % |
| 18 o más (villa) | Ayuntamiento entero; si el pueblo tiene la técnica «albañilería» (`craft.masonry`), el cuarto más cercano a la plaza son casas de dos plantas |

- Las casas que faltan tras un daño son `building_ruin`, en el borde, como antes.
- Cada hogar mide entre el 88 % y el 100 % de su modelo, fijo según dónde está: una casa nunca cambia de tamaño.
- Cada pueblo repinta casas y casas de dos plantas con sus materiales (`STYLES`: pared, tejado y remate).
- Los modelos se centran en su huella al colocarlos, y las pruebas comprueban que el más ancho cabe entre dos
  solares sin tocarse.

### Plantas

`scenery::trees` planta según el bioma, con modelos del kit:

| Bioma | Planta | Altura de un ejemplar crecido |
| --- | --- | --- |
| Bosque | Pino (nevado en invierno por encima de la cota de nieve) | ~8 m, por encima de los tejados (casa: 5,9 m) |
| Selva | Árbol de la selva, de hoja perenne | ~9 m |
| Pantano | Roble o juncos | ~6 m / 3,2 m |
| Llanura | Roble o arbusto sueltos (sin hoja en invierno: `nature_oak_bare`, `nature_bush_bare`) | ~6,5 m / 1,6 m |
| Estepa | Roble o matorral sueltos | ~5,5 m / 1,7 m |
| Desierto | Cactus de vez en cuando | 3,4 m |

- **Edades:** cada planta mide entre el 70 % y el 130 % de un ejemplar crecido (brotes, árboles hechos y algún
  gigante), fijo por planta. Ninguna pasa de 16 m.
- **Estaciones:** robles y arbustos cambian de hoja tono por tono (`scenery::foliage`): clara en primavera, ocre y
  teja en otoño, parda en invierno. Pinos y selva no cambian.

### Oficios y obras

`yard.rs` pone los edificios de trabajo según hechos que la simulación ya tenía y el 3D no enseñaba. Cada uno ocupa
el centro de una casilla libre del pueblo, más allá de las casas y de los signos de crisis.

| Estado en la simulación | Modelo |
| --- | --- |
| Obra de Puerto (huerto o pesquería) antes de su día | Casa en obras, en la casilla de la obra |
| La misma obra, terminada | Establo o cabaña de pescadores |
| Un maestro de Comercio (rango 3 o más) vive en el pueblo | Mercado cubierto |
| Un maestro de Artesanía | Herrería |
| Un maestro de Fe | Capilla |
| El pueblo paga guardia (`watch_level` > 0) | Torre de vigía |
| Reserva de grano de 56 días o más | Granero |
| Cada 84 días de reserva | Una pila de sacos junto al granero (hasta 4) |
| El pueblo tiene la técnica «molino de agua» (`agriculture.watermill`) | Molino |
| La técnica «escuelas» (`letters.schools`) | Escuela |
| La técnica «cartas de navegación» (`trade.charts`) | Faro, en una casilla libre del pueblo que toque el mar; sin costa libre, no aparece |

Una técnica se tiene mientras el saber del pueblo siga por encima de su umbral, así que estos tres edificios pueden
perderse. El granero y sus sacos son la parte que cambia de tamaño: un año malo vacía el patio y uno bueno lo llena.
`--oficios si` los enseña todos en una captura.

### Personas

De cerca, quien está de pie, camina o conversa se dibuja con la figura del kit (`figures::villager`), con su propia
piel, pelo y tinte del hogar, y vestida por lo que la simulación dice de ella:

| Estado en la simulación | Lo que lleva |
| --- | --- |
| Trabaja ahora en un campo | Sombrero de paja y azada, que levanta y baja mientras está parada en el surco |
| Escala de Comercio | Gorra y balanza |
| Escala de Artesanía | Delantal y martillo |
| Escala de Fe | Capucha, túnica y báculo |
| Escala de Medicina | Pañuelo, delantal y mortero |

Los niños son más bajos y no llevan oficio. La pose también sale de la simulación, y toda la dibuja la figura del
kit (`people::villager_pose`):

| Lo que hace la persona | Pose |
| --- | --- |
| Camina | Zancada en los cuatro dibujos del paso |
| Vuelve del campo con la cosecha | Camina con un saco a la espalda |
| Duerme | Tumbada boca arriba, la herramienta aparte |
| Está enferma | Sentada en el suelo, las piernas por delante |
| Come | La mano derecha en la boca, con pan |
| Está de duelo | Las dos manos en la cara |
| Discute | El brazo derecho en alto (con el martillo, si es herrero) |
| Celebra | Los dos brazos en alto |

La gente se para en un anillo (`people::PLAZA`) que deja libre el ayuntamiento del kit, un poco mayor que el de
antes. La lámina `poses` las enseña todas.

El resto de los objetos y los edificios sin estado propio (posada y panadería) aún no están colocados en la isla.

## Calidad y vida

**Detalle compartido.** El detalle vive en piezas que usan muchos modelos, así que mejorar una mejora todos:

- `kit::RAMPS` da a cada color su tono más oscuro y más claro dentro de la paleta (`b.shade`, `b.tint`): la sombra de
  un alero, el filo gastado de una herramienta, la suela de un zapato. Un modelo repintado conserva el remate en su
  material.
- `b.soft` es un bloque con los cantos cortados: cabezas, cuerpos y faldas dejan de ser cubos.
- Tejados (`b.gable`): grosor en aleros y hastiales, cumbrera y dos hileras de teja o paja.
- Ventanas: cristal en dos tonos, parteluces, alféizar que sobresale y contraventanas. Puertas: marco, junta entre
  tablas y tirador. Chimeneas: remate más claro y boca tiznada.
- Árboles: copas redondeadas en cinco anillos (oscuras por debajo, claras arriba) y troncos que se abren en la raíz.
- Terrenos: el canto enseña sus estratos y el césped hace un labio sobre el borde.
- Figuras: cejas, ojos con blanco y pupila, nariz, boca y rubor; orejas, cuello, manos, puños, cinturón con hebilla,
  suelas y punteras, y el pelo más claro arriba.
- Herramientas: empuñadura, pomo, virola y caras gastadas.

**Vida en la isla** (`life.rs`, `people.rs`, `yard.rs`), en dibujos sostenidos, doce por segundo:

| Lo que se mueve | De dónde sale |
| --- | --- |
| Humo claro de las chimeneas | De cada hogar en pie (las ruinas no humean); un tercio en primavera y verano, la mitad en otoño y cinco de cada seis en invierno, siempre los mismos hogares |
| Viento en árboles, juncos y arbustos | De las plantas de la isla: nada en el pie, lo más en la copa, y una ráfaga que recorre la isla; rocas, cactus y troncos quemados no se mueven |
| La gente respira al estar parada y gesticula al conversar | De su actividad en la simulación; cada persona a su propio ritmo |
| Las aspas del molino | Del molino que el pueblo tiene por su técnica |
| El fuego de la fragua | De la herrería que el pueblo tiene por su maestro de Artesanía |
| Gaviotas que giran sobre el agua | Del puerto de cada pueblo habitado: la casilla de mar más cercana a su plaza, a seis casillas como mucho |
| Un barco entre dos puertos | De cada carga de grano que la simulación tiene hoy en el mar (`sea_cargo`), en el punto del viaje que le toca |
| Un bote junto a la costa | De cada pesquería terminada, en el agua más cercana a su casilla |

En el catálogo, además, las casas echan humo al animarse (`edificios.gif`).

**La tinta** (`shaders/toon.wesl`) trabaja como un entintador de cómic, y lo hace para todos los modelos a la vez:

- **Peso de línea:** el contorno pesa dos píxeles del lado que da la espalda a la luz y uno del lado iluminado, como un
  pincel que se apoya en la sombra de una forma.
- **Plumeado:** la media tinta se desvanece hacia la sombra con rayas espaciadas en vez de cortarse en seco.
- **Rayado cruzado:** la cara de una forma que da la espalda a la luz lleva un segundo juego de rayas, la mitad de
  denso, cruzando al primero; una sombra arrojada sobre una cara iluminada lleva solo uno.

**De cerca** (`--catalogo <grupo> --pagina N`). Cada página enseña dos modelos casi tres veces más grandes que en la
hoja y girados tres cuartos, para juzgar el dibujo de cada uno cara a cara. Así se rehicieron los animales y los 24
objetos (`animales_de_cerca.png`, `objetos_de_cerca_1.png` a `_3.png`):

- **Animales.** Ya no son cajas: están modelados con formas redondas (`kit/shapes.rs`: una bola facetada y un tubo que
  se afina), con la anatomía que hace leer a cada uno: la cresta, el pico y la cola en abanico de la gallina; la cara
  oscura que sale de la lana de la oveja; el hocico, el collar y las orejas tiesas del perro; el gato sentado con su
  pechera blanca y la cola enroscada.
- **Objetos.** Cada uno ganó lo que cuenta que alguien lo usa: los sacos son de arpillera redonda con el cuello atado y
  una pala en el que está abierto; el carro lleva sacos y heno; el puesto vende hogazas, manzanas, coles, una jarra y
  ristras de cebollas; el pozo tiene brocal, otro cubo y musgo; sobre la hoguera cuelga una olla de un trípode; junto
  a la leña está el tajo con el hacha; el almiar tiene sus hiladas, una bala atada y la horca; el menhir, una ofrenda
  y su corro de piedras; la barca, costuras en la vela, gallardete, timón y la pesca; la tumba, un nombre, hiedra y
  una vela; el dique, sacos terreros, estacas y juncos; el espantapájaros, cara cosida, bufanda y un cuervo encima.
- **Naturaleza** (`naturaleza_de_cerca_1.png`, `_2.png`). Los árboles eran bultos facetados. El pino tiene ahora cinco
  pisos de ramas que caen en puntas, con el tronco y las raíces a la vista, y la nieve se posa en cada piso; el roble
  es un tronco torcido con raíces y tres ramas que sostienen una copa de muchos macizos de hojas, oscuros dentro y
  claros arriba; el árbol de la selva tiene copas en capas y helechos de frondas; el arbusto es un montón de macizos
  con racimos de bayas; el matorral, macizos bajos; la palmera, cocos redondos, frondas secas colgando y anillos en
  el tronco; el tocón, los anillos de sus años, setas y un brote. Juncos, flores, trigo, huerto, cactus, rocas y el
  árbol quemado aguantaron de cerca y no se tocaron.
- **Edificios** (`edificios_de_cerca_1.png`, `_2.png`). La choza tiene la paja en hiladas atadas, pared de zarzo entre
  postes, dintel, una piel colgada y ollas. Casa, casa de dos plantas, posada, panadería y escuela tienen junto a la
  puerta un farol encendido y macetas en flor, y según el caso hiedra, leña apilada o una jardinera bajo la ventana;
  el ayuntamiento, dos faroles, macetas y un tablón de avisos. El mercado vende montones redondos, sacos atados y
  cuelga faroles; el establo tiene veleta, una bala de heno, un abrevadero y una rueda apoyada; el molino, sacos de
  harina y una muela vieja. Capilla, herrería, granero, cabaña de pescadores, faro, torre, obra y ruina aguantaron.
  Ningún modelo pasa de 1500 triángulos: las flores y la hiedra se hicieron baratas para caber.
- **Personajes** (`personajes_de_cerca_1.png`, `_2.png`, `poses_de_cerca.png`). Eran el grupo más logrado. Todos ganan
  hombros que redondean el arranque de la manga, el bajo del pantalón vuelto sobre el zapato y un bolsillo; las
  cabezas descubiertas, la raya y un mechón; la gorra, banda, copa caída y visera; pañuelo y capucha, copa redonda; el
  casco, brillo, protector de nariz y remaches.
- **Terrenos** (`terrenos_de_cerca_1.png`, `_2.png`). Eran losas con cuatro adornos. Ahora llevan modelos del propio
  kit a su tamaño real (`kit::set` dibuja un modelo dentro de otro): una barca de pesca y una gaviota en su roca en el
  mar; una palmera y un bote varado en la costa, con la espuma que va y viene; red tendida, conchas y huellas en la
  playa; una oveja, flores y mariposas en la pradera; espantapájaros, azada y cesta en el campo; pinos de ramas
  caídas, un tocón, un tronco caído con musgo y setas en el bosque; nenúfares, una garza que pesca y un árbol muerto
  en el pantano; un puente de tablas y piedras con su remolino en el río; un carro y un poste en el camino; un cactus
  y unos huesos en el matorral; un mojón y un sendero en las colinas; estratos, una cascada y su poza en el
  acantilado; riscos, neveros y pedrera en la montaña; riscos, ventisqueros y un pino cargado en la cumbre; rescoldos
  y una chimenea sola en la ceniza; salpicaduras en la lava.
- **Desastres** (`desastres_de_cerca_1.png`, `_2.png`). La pira lleva flores y una corona, arde por las cuatro
  esquinas y humea; la boca de lava escupe y humea; en la casa inundada flota un barril, el agua hace crestas y un
  bote ha llegado a la puerta; el campo agrietado tiene la calavera de una res, un arbusto seco y polvo que corre;
  la barricada, adoquines arrancados, una horca y fuego en el barril; la casa calcinada aún humea. Casa en llamas,
  casa bajo la ceniza, columna de humo, plaga, cuarentena y campamento aguantaron.
- **Herramientas** (`herramientas_de_cerca_1.png`, `_2.png`). Aguantaban casi todas. El martillo gana la cuña y dos
  bandas; el cubo, otro aro, un asidero y brillo en el agua; el mortero, una banda, ramitos y el mango gastado; la
  antorcha, sus ataduras; el estandarte, la divisa cosida, un remate y borlas que se mecen; el hatillo es redondo,
  anudado y remendado.
- **Algo vivo sobre lo quieto.** Un gorrión en la valla, una gaviota en el muelle y un cuervo en el espantapájaros
  giran la cabeza; el gallardete ondea, los juncos se mecen y la vela de la tumba tiembla.

**Parajes** (`wild.rs`, grupo `parajes`, `parajes.png`). Lo que enseña la tierra por sí sola, casilla a casilla, según
el terreno que hizo la simulación. Nada se sortea al dibujar: la misma isla lleva siempre lo mismo en el mismo sitio,
y la estación decide qué está (`isla_con_parajes.png`, `costa_con_parajes.png`).

| Dónde | Qué | Cuándo |
| --- | --- | --- |
| Lago | Nenúfares; una garza que pesca | Menos en invierno |
| Río | Pasaderas con su remolino | Siempre |
| Río que baja de terraza a agua más baja | Cascada, una lámina por terraza, mirando al agua de abajo | Siempre |
| La casilla de río más cercana a un pueblo habitado (de 2 a 4 casillas de su plaza) | Puente de tablas, atravesado a la corriente | Mientras el pueblo esté habitado |
| Mar junto a tierra | Roca con su gaviota y la espuma que la lava | Siempre |
| Playa a 3 casillas o menos de un pueblo habitado | Redes al sol y un bote varado | Mientras el pueblo esté habitado |
| Otra playa | Resaca: un tronco, conchas, una estrella de mar | Siempre |
| Bosque y selva | Tronco caído con musgo y setas | Siempre |
| Llanura y estepa | Flores y mariposas | Primavera y verano |
| Desierto | Osamenta | Siempre |
| Pantano | Garza | Menos en invierno |
| Montaña / glaciar | Riscos / hielo | Siempre |
| Cumbre (más alta que todo lo que la rodea) | Mojón | Siempre |

**El paso de los años.** Lo que crece y envejece se ve, y sale del estado de la simulación (la edad de cada persona,
el año y la estación del calendario, el día en que acaba cada obra, la herida de cada herido):

| Qué | Cómo cambia | De dónde sale |
| --- | --- | --- |
| Personas (`edades.png`, grupo `edades`) | Crecen cada año hasta los 18 (un niño de 2 llega a la cadera, uno de 12 al hombro); la cabeza de un niño es grande para su cuerpo; un joven es espigado; de los 40 a los 64 el tronco se ensancha y de los 45 a los 69 hay barriga; desde los 65 se encorvan, adelgazan y pierden algo de altura; canas a los 58, pelo blanco a los 72 y arrugas; los hombres, calvos desde los 60 y con barba desde los 66; desde los 72, bastón | La edad de la persona |
| Heridos | Venda en la cabeza con sangre y un brazo en cabestrillo | La condición `Wound` de la persona |
| Plantas | Cada una nace como plantón (40 % de su tamaño), crece 12 años, vive de 40 a 88 y la releva otro plantón: un bosque nunca tiene una sola edad y cambia en un siglo | El año del calendario |
| Obras | Tres etapas a tercios del plazo: cimientos con el solar replanteado, armazón apuntalado, armazón con cubierta y andamio | El día en que acaba la obra y lo que tarda |
| Crías (decorado) | Corderos y pollitos nacen en primavera a menos de la mitad del tamaño, crecen en verano y otoño y en invierno ya son adultos; los pollitos son amarillos hasta el otoño | La estación |
| Perros y gatos (decorado) | Viven doce años: cachorro, a medio crecer, adulto; el perro encanece en los tres últimos | El año |

**Lo que ahora sale de los registros de escena de la simulación** (`campaign/scene.rs`):

| Qué | Cómo se ve | De dónde sale |
| --- | --- | --- |
| Casas en obras | Cimientos, armazón, armazón con cubierta, según la etapa | `dwellings(town)`, estado `Works` |
| Casas caídas en un desastre | Ruina, hasta que el pueblo la reconstruye (y entonces vuelve a las obras) | Estado `Ruin` |
| Casas vacías | La casa que era, con el aspecto que tenía al quedarse sola, y cada vez peor (`kit/forsaken.rs`); sin humo ni corral | Estado `Empty` y el día en que se dejó |
| Casa que arde, con hollín, quemada o con ceniza | `kit/scorched.rs` sobre la casa de su era; `disaster_flames` y `disaster_smoulder` encima | el suceso, `dwellings(town)`, `soil(town)` (`blows.rs`) |
| Volcán | `disaster_smoulder`, `disaster_lava_vent`, `disaster_cold_vent` | `volcano_watch(town)`, el suceso, `soil(town)` (`havoc.rs`) |
| Guerra y alzamiento | `levy_<era>_<bando>`, `tool_banner`, barcos | `wars()`, `rebellion(town)` (`havoc.rs`, `march.rs`) |
| Caminos y puentes | `wild_bridge`, `wild_bridge_stone`, `wild_bridge_steel` | pueblos y aldeas habitados, era (`roads.rs`) |
| Familias que se mudan | `prop_travois`, `prop_moving_cart`, `prop_luggage_trolley`, `prop_luggage_rover` | sucesos `Relocation` (`journeys.rs`) |
| Muertos de un desastre sin enterrar | `disaster_shroud`: amortajados en la plaza, uno por muerto, hasta 6 | `unburied(town)` |
| Rebaño | Tantas ovejas y corderos como tiene el pueblo (hasta 16 adultas); si el hambre se lo comió, el prado queda vacío | `herd(town)` |
| Gallinas y pollitos | Los del pueblo, repartidos por los corrales que crían | `herd(town)` |

Un pueblo se dibuja con un solar por cada diez personas, como antes; si tiene más casas que solares, las casas se
reparten por igual y cada solar enseña la más nueva de las suyas. El tamaño de una cría lo da la estación (nacen en
primavera); cuántas hay, el rebaño.

**Aldeas** (`campaign.hamlets()`). Cada aldea se dibuja en su propia casilla, en la tierra de su pueblo: hasta tres
solares con las casas que la simulación registra allí (`Dwelling::place`), por las mismas etapas de obra, ruina o
abandono, en los materiales del pueblo y sin segunda planta. Las casas habitadas echan humo; en medio hay un pozo y
cada hogar tiene su corral (las gallinas no: son del pueblo y se cuentan allí). La casilla queda desmontada: sin
árboles, sin cultivo y sin parajes. Sobre cada pueblo habitado flota su nombre, encima del ayuntamiento, y sobre cada aldea el suyo, el que la simulación le dio al fundarla
(`names.rs`): sigue a su casilla al mover la cámara y se guarda cuando la cámara se aleja más de 45.

**Lo que un pueblo aprende** (`kit/works.rs`, grupo `tecnicas`; `tecnicas.png`, `pueblo_con_tecnicas.png`). La capa de
descubrimientos de la simulación tiene 23 técnicas y la vista solo dibujaba cuatro. Cada técnica que faltaba tiene
ahora su edificio o su objeto, que el pueblo tiene mientras conserva la técnica (`yard::WORKS`, `dressing::LEARNT`):

| Técnica | Lo que se ve |
| --- | --- |
| `trade.weights` | Peso público en la plaza, junto al puesto |
| `letters.writing` | Estela escrita en la plaza |
| `agriculture.heavy_plough` | Arados en los campos, en primavera |
| `trade.bookkeeping` | Contaduría |
| `letters.written_law` | Juzgado, con su pórtico y la balanza |
| `letters.printing` | Imprenta, con los pliegos tendidos al aire |
| `craft.steam_engine` | Fábrica de vapor: chimenea que humea, volante que gira, carbón |
| `trade.banking` | Banco |
| `craft.electricity` | Central eléctrica con su torre de alta tensión; farolas en la plaza y en una casa de cada tres |
| `letters.broadcast` | Emisora: mástil con luz roja que parpadea |
| `agriculture.fertilizer` | Silos de abono |
| `craft.computing` | Centro de cálculo, con luces que corren por la fachada |
| `letters.networks` | Repetidor con antenas |
| `trade.global_markets` | Almacén del puerto, con su grúa y la carga que se mece |
| `craft.automation` | Planta automática: cinta con cajas y un brazo que las levanta |
| `agriculture.biotech` | Invernadero |
| `letters.synthesis` | Observatorio, con el telescopio que barre el cielo |

Siguen sin dibujo propio `agriculture.rotation` (cambiaría el color de los campos) y `craft.iron_tools` (la herrería
sale del oficio, no de la técnica). El faro es lo más alto que levanta un pueblo (la emisora mide algo menos) hasta el
aerogenerador de las eras 6-7, que con 22 m lo dobla. En ese aspecto es lo que levanta la técnica de la electricidad.

**Un aspecto por era** (`scenery::look_of`; `siete_aspectos.png`, el mismo pueblo en los siete). La simulación lleva una era
para toda la isla, de siete, y la vista tiene un aspecto para cada una; el número del aspecto es el índice de la era. El
segundo, el agrario, son los modelos de siempre (`building_`, `prop_`):

| Era | Casa | Casa alta del barrio viejo | Ropa de quien no tiene oficio |
| --- | --- | --- | --- |
| 1 Orígenes | Cabaña de troncos y paja, con patio de tierra | Casa larga | Lana sin teñir y manto |
| 2 Agraria | Choza o casa | Casa de dos plantas | Túnica, cinturón, bolsillo |
| 3 Industrial | Casa de ladrillo con pizarra y chimenea | Casa de vecinos sobre una tienda | Él: gorra, chaleco y pañuelo al cuello. Ella: vestido largo, toquilla y pañuelo en la cabeza |
| 4 Electricidad | Casa moderna con antena, garaje y seto | Bloque de pisos con balcones | Chaqueta con solapas y cuello blanco; él, corbata |
| 5 Internet | Casa de vidrio y paneles claros con placas | Bloque de vidrio | Sudadera con bandolera |
| 6 Automatización | Módulo blanco | Módulos apilados | Chaqueta sobre traje claro con una línea de luz |
| 7 Horizonte | Casa solar con cubierta verde, placas y un molinillo | Torre jardín escalonada | Traje de una pieza con costuras de luz |

Las cabañas y el ladrillo humean; de la era 4 en adelante, no. La plaza de los orígenes es de tierra pisada. Ruinas,
andamios no cambian con la era; las casas vacías guardan el aspecto con que se dejaron.

El ayuntamiento y los edificios de oficio también tienen una forma en cada aspecto (`kit/eras.rs`, `origins.rs`,
`network.rs`, `automation.rs`; `eras.png`, `origenes.png`, `internet.png`, `automatizacion.png`; `forms::in_look` elige). Lo
mismo la plaza (`dressing::plaza_of`), en los mismos sitios, para que la gente siga yendo a por agua, a sentarse y a
comprar al mismo lugar, y lo que hay en patios, campos, puerto y obras (`kit/later.rs`, `enseres.png`). Lista
completa, con una columna por era: `kit::forms::FORMS`. Lo que más se ve:

| | 1 | 2 | 3 | 4 | 5 | 6 | 7 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Agua | Cigoñal | Pozo | Bomba de hierro | Fuente | Fuente de botellas | Columna de agua | Punto de agua con placa |
| Asiento | Tronco | Banco de madera | Banco de hierro | Banco de hormigón | Banco solar | Banco modular | Banco curvo |
| Venta | Estera de trueque | Puesto de toldo | Quiosco | Puesto ambulante | Taquillas de paquetes | Robot de venta | Cápsula de venta |
| Mar | Balsa | Barco de vela | Vapor | Motonave | Transbordador | Barco sin tripulación | Barco eléctrico |

Y cada oficio cambia de atuendo con la era (`atuendos.png`, grupo `atuendos`).

El pozo de una aldea cambia como el de la plaza.

**La regla: nada se queda atrás.** Todo edificio u objeto que dibuja un pueblo tiene una forma en los aspectos
(`kit::forms::FORMS`, o un modelo `era<aspecto>_<nombre>`) o está en la lista `TIMELESS` con el motivo por el
que sobrevive a las eras (la capilla, el faro, una estela, una ruina, un bote de remos, los edificios de las técnicas,
que ya son de su era). La prueba `nothing_a_town_draws_is_left_behind_by_its_era` lee el propio código que dibuja: un
objeto nuevo que no esté en ninguna de las dos listas la hace fallar. Animales y plantas (`animal_`, `nature_`) quedan
fuera de la regla: no son de ninguna época.

**La gente de lejos** cambia igual (`wardrobe.rs`): sobre el dibujo de cada personaje se repintan la ropa y lo que lleva en
la cabeza, por era y por oficio, y nunca la piel, el contorno ni lo que lleva en las manos. En la era 2 es el dibujo tal
como se hizo.

**La vida de lo construido** (`kit/stages.rs`, grupo `procesos`, `procesos.png`, `procesos_cerca.png`,
`pueblo_en_obras.png`, `pueblo_viejo.png`). Dos procesos valen para cualquier edificio del kit, sin un segundo modelo:

| Proceso | Qué se ve | De dónde sale |
| --- | --- | --- |
| Levantarse (`raised`, 0 a 8) | El solar con estacas y cordel y la primera hilada; luego lo construido hasta donde han llegado, dentro de un andamio con su tablado, viguetas, escalera y la piedra y la madera que esperan en el suelo | Edificios de oficio y de técnica: el día en que la vista los vio aparecer; suben en una estación (84 días) |
| Envejecer (`weathered`, 0 a 3) | A los 8, 30 y 70 años: la lluvia oscurece el pie de los muros y chorrea bajo el alero, el musgo toma el lado húmedo y el tejado, y al final el liquen aclara la piedra y faltan tejas | Casas: el día en que se acabó cada una (`Dwelling::finished`). Aldeas: su fundación. Ayuntamiento: la edad de la isla. Edificios de oficio: desde que se acabaron. Nada que cambie con la era es más viejo que la era |

Las casas conservan sus etapas modeladas (cimientos, armazón, cubierta, ruina); personas, animales y árboles
ya tenían sus edades. Huertos y pesquerías suben como lo que son, con las fechas de la simulación. Los muebles de la
plaza envejecen con el ayuntamiento y las cosas de cada corral con su casa (`plaza_vieja.png`). `--obra 0-8` y `--desgaste 0-3` enseñan una etapa en todo a la vez; `--luego N` deja pasar días a la vista para ver
levantarse lo que se gana en ellos (`pueblo_levanta_su_mercado.png`). Solo en capturas.

**Las eras y la vida de lo construido** (`stages.rs`). Los edificios de todos los aspectos se levantan por partes y envejecen.
Una era nueva rehace lo que tiene forma propia en ella, y sus años cuentan desde que se acabó de rehacer; la capilla, el
faro y las obras de las técnicas (`forms::is_timeless`) guardan los suyos.

**Una casa vacía se viene abajo poco a poco** (`kit/forsaken.rs`, `casas_vacias.png`). Es una transformación que sirve para la
casa de cualquier era: tablas en la puerta y las ventanas al cerrarse; al año, hierbas y hiedra; a los tres, agujeros en el
tejado; a los seis, el tejado se hunde. A los diez la simulación la retira. Nadie la renueva: si la isla cambia de era, sigue
siendo de la suya. En las aldeas pasa lo mismo (regla `empty_hamlets`, encendida en partidas nuevas). `--casilla N` lleva la cámara
de una captura a una casilla.

**La ropa y los barcos cambian de uno en uno** (`renewal::clothes`, `renewal::ship`; `ropa_cambia.png`, `barcos_cambian.png`).
Cada persona se cambia a su tiempo en los dos años y medio que siguen a una era: antes quien más monedas tenía en su pueblo
el día en que empezó (`Campaign::purse_at_era`), los mayores al final, y quien nace en ella no lleva otra cosa. Un barco es como era el día que zarpó; los
viejos dejan de salir en dos años.

**El cambio de era es una obra** (`renewal.rs`, `pueblo_cambia_de_era.png`). Nada cambia de un día para otro:

| Qué | Cuándo le toca |
| --- | --- |
| Ayuntamiento, plaza y su suelo | Lo primero; cada pueblo empieza entre 0 y 210 días después de la era |
| Casas | Por barrios (las tres de una casilla), del centro hacia fuera, uno cada 42 días |
| Edificios de oficio | Con uno de los seis primeros barrios, siempre el mismo para cada edificio |
| Campos | 252 días después del ayuntamiento |
| Aldeas, huertos y pesquerías | Entre 252 y 546 días después de la era, según su casilla |

Hasta su turno, cada edificio guarda su aspecto y sus años. Luego sube en andamio durante 84 días, sin humo ni corral. Todo
acaba antes de tres años. Lo levantado ya dentro de la era nace con su aspecto; si la era se pierde antes de un turno, esa casa
no llega a cambiar. Se calcula con el día y las eras vividas (`Campaign::era_history`, solo lectura): no se guarda nada, y una
partida cargada enseña las mismas calles a medio hacer.

`--era 1-7` enseña un aspecto sin esperar (solo en capturas). En una partida cambia solo: `tests/era_crossing.rs` juega
la semilla 3 sin esa opción y pasa por las siete eras (años 16, 66, 91, 107, 118 y 124), comprobando en cada cruce que las
calles pasan por los dos aspectos y por el andamio, y que al acabar no queda nada del anterior.

**Gestos e interacciones** (`people.rs`: `Act`, `enliven`; `plaza_viva.gif`, `poses.png`). Lo que hace cada persona
sale de la actividad que le da la simulación; quien está enfermo, hambriento o cargando su ración sigue como antes.

| Actividad en la simulación | Lo que se ve |
| --- | --- |
| Conversar, ayudar | Parejas en la plaza, uno frente al otro: habla uno con la mano y el otro asiente, y se turnan |
| Conversar o ayudar con el ánimo muy alto | Un corro de baile en la plaza: todos giran en el mismo sentido, brazos en alto, cada uno en su sitio del corro |
| Reñir | La misma pareja: quien habla levanta el brazo, el otro replica |
| Gastar | En el puesto del mercado, con una moneda en la mano tendida; luego un bocado |
| Tarea de casa | De su puerta al pozo y vuelta, con un cubo |
| Jugar (niños) | Corren en corro alrededor de un punto de la plaza |
| Holgar | Dos sentados en el banco de la plaza, con las piernas colgando; el tercero, en el suelo a su lado |
| Descansar | Sentados a su puerta |
| Rezar | De rodillas, con las manos juntas |
| Estudiar, aprender | Sentados con un libro abierto |
| Trabajar, con oficio de Artesanía | En la fragua de la herrería del pueblo, de cara al fuego; si el pueblo no tiene herrería, a su puerta |
| Trabajar, con oficio de Medicina | A su puerta, con el mortero |
| Un muerto de su casa sin enterrar | Hasta dos de la casa velan junto a su amortajado, de duelo, hasta el entierro |
| Trabajar, con oficio de Comercio | Tras el puesto, ofreciendo su género |
| Trabajar, con oficio de Fe | En la plaza, predicando con los brazos |
| Trabajar, sin oficio | En los campos, como antes |

Quien sigue un oficio trabaja con el gesto de ese oficio y de su era (`kit/labors.rs`: `labor(oficio, era)`). Un gesto es una lista corta de posturas clave
(`Wield`: dónde va la mano, cuánto se inclina la herramienta y qué hace la otra mano) entre las que se pasa en doce dibujos; las pruebas exigen que el bucle cierre,
que se mueva y que nada se hunda en el suelo. El andar depende de la edad y las heridas (`figures::gait`).

Quien vive en una aldea pasa el día en ella (`hamlet_day`): labra la tierra desmontada de al lado, va por agua a su
pozo, se junta a hablar junto a él y descansa, reza y lee a su puerta. Las casas de una aldea reparten a los hogares
del pueblo igual que las del pueblo.

Las ovejas derivan despacio mientras pastan y las gallinas dan vueltas por el corral (`dressing::strayed`); los
corderos se alejan menos que las ovejas. Vistas de lejos, las personas usan los dibujos del atlas, vestidos según su era.

**Decorado** (`dressing.rs`). Decisión del 25 de diciembre de 2026: se permite decorado que la simulación no lleva.
No es ruido: lo que enseña un hogar lo fija su solar, sigue la estación y crece con el pueblo.

| Dónde | Qué | Cuándo |
| --- | --- | --- |
| Junto a algunas casas | Ropa tendida que se mueve, dos gallinas que picotean | Todo el año menos en invierno |
| Junto a algunas casas | Flores | Primavera y verano |
| Junto a algunas casas | Pila de leña | Otoño e invierno |
| Junto a algunas casas | Un barril, un perro que mueve la cola y hace su ronda, un gato que cambia de sitio para mirar | Todo el año |
| Plaza | Pozo, banco y puesto de mercado, fuera del anillo donde se para la gente | Todo el año |
| Plaza | Brasero encendido / farol | Invierno / resto del año |
| Borde del pueblo | Rebaño de ovejas que pastan: una por cada 40 personas, de 2 a 9 | Todo el año |
| Campos | Espantapájaros | Mientras crece la cosecha |
| Campos | Almiares | En la cosecha |

## El cielo y su luz

`sky.rs` y `shaders/sky.wesl` (`cielo_amanecer.png`, `cielo_luna.png`, `cielo_noche.png`,
`cielo_eclipse.png`: el del primer día del octavo mes del año 3). Todo sale de la fecha de la isla:

| Qué | Cómo se mueve |
| --- | --- |
| Sol | Sale por el este y cruza el norte (la isla está en el sur de su mundo). Alto y con días largos en verano, bajo y con días cortos en invierno |
| Luna | Nueva el día 1 de cada mes y llena a mitad. La fase no está pintada: es una bola que alumbra el sol donde está de verdad |
| Eclipses | Cuando la luna nueva pasa por delante del sol, que no es en todas. La luz baja y se ve la corona |
| Estrellas y Vía Láctea | Giran alrededor del polo sur con las horas, y cada estación enseña otra parte |
| Tres planetas | Cada uno a su paso, cerca del camino del sol |

**La hora del cielo es suya.** Un día de juego dura un segundo o menos y un cielo a ese paso sería un parpadeo. El del cielo dura
tres minutos reales, a cualquier velocidad, y se para con la pausa. La estación sigue la fecha con suavidad, y la luna se pone
en la de la fecha cada mediodía. Por eso la hora que se ve no es la hora de la simulación. El sol y la luna se dibujan más
grandes que los de verdad, para que se lean en píxeles.

**La luz es una sola**: el sol de día y la luna de noche. De ella salen las sombras, el relieve, los brillos y el barniz, el borde
encendido, la luz a través de hojas y piel, las cáusticas y los rayos en la niebla; y su color (blanco a mediodía, cobre con el
sol bajo, azul con la luna) tiñe lo alumbrado y lo que está en sombra por separado. El mar refleja la bóveda. De noche se
encienden las ventanas de cristal y el fuego conserva su color. Con `--hd no` y en las láminas la luz es siempre la misma.

**Mirar arriba**: Re Pág y Av Pág, o arrastrar con el botón derecho.

## Las escenas de una vida

`apps/bevy/src/seats/` monta de cerca lo que vive la persona seguida. Una escena (`Set`) es una lista de objetos (`Prop`), de personas con
su gesto (`Actor`) y un encuadre (`Eye`); las medidas son las del kit, a escala 6. Los muebles (`furniture/`) y las habitaciones (`room.rs`)
tienen una forma por era y solo usan colores de la paleta. Para añadir una: una función en `seats/life/`, su nombre en `Scene` y, si es de
una actividad, su línea en `Scene::of_activity`; las pruebas miran el resto.

Para verlas: `--captura casa.png --panel vida --escena casa [--era 1-7] [--dias N] [--hora H]`. Claves: `despedida duelo boda nacimiento
enfermedad campo puesto taller oficio enfermos descanso paseo vecinos ayuda compras capilla estudio discusion juego escuela patio casa`.

## Cómo verlos

```sh
cargo strata jugar -- --captura lamina.png --catalogo edificios        # una lámina con nombres y alturas
cargo strata jugar -- --captura fila.png --catalogo escala             # uno de cada tipo a su tamaño real
cargo strata jugar -- --captura bucle.png --catalogo desastres --animar 12   # bucle_00.png ... bucle_11.png
cargo strata jugar -- --captura isla.png --pueblo 1 --distancia 9 --crisis si  # los signos de crisis en un pueblo
cargo strata jugar -- --captura guerra.png --hasta guerra --luego 20 --distancia 2   # espera a que ocurra de verdad (incendio, volcan, guerra, alzamiento)
cargo strata jugar -- --captura isla.png --pueblo 1 --distancia 11 --oficios si # los edificios de trabajo
cargo strata jugar -- --captura luna.png --pueblo 4 --distancia 5 --dias 9 --hora 19.2 --mirar 55 --rumbo 80  # el cielo a una hora
```

Las láminas agrandan cada modelo al mismo tamaño; la fila `escala` usa una sola escala para todos. En Linux sin
pantalla, con `xvfb-run -a` delante.

## Pendiente

- Colocar en la isla los objetos del kit, y dar un estado de la simulación a los edificios que aún no
  lo tienen (posada y panadería).
- `building_mill` es un molino de viento y la técnica que lo levanta es el molino de agua.
- Los objetos largos (carro, barcas, valla, dique) están tumbados a lo largo de x; al colocarlos hay que girarlos.
- Las formas compartidas del final de `buildings.rs` merecen su propio archivo (`kit/shapes.rs`).
- En la fila a escala, los nombres de los modelos más pequeños se pisan.

## Las escenas de una familia

`seats/line/` hace lo mismo con todos los que descienden de una persona (`Kin`). La ladera se construye con tres piezas de `terrace.rs`: el
bancal, su muro de piedra seca y el camino con escalera que baja de una persona a su hijo. Los nombres que cuelgan bajo la gente son
`Set::names`. Para verlas: `--captura ladera.png --panel linaje --escena ladera --dias 26880 --cuadros 110`. Claves: `ladera retrato casas
oficios tumbas nace casan muere`; las tres últimas solo se ven si ha pasado en los últimos 28 días.

## Las escenas de un gobierno

`seats/rule/` hace lo mismo con un pueblo (`Reign`: quién gobierna, los grupos, el grano, el tesoro y lo que apremia). Los muebles propios
son la silla, las leyes y los sacos (`furniture/rule.rs`), y el mapa, los estantes del saber y el volcán (`furniture/realm.rs`). Para
verlas: `--captura sala.png --panel gobierno --escena sala --pueblo 2 --dias 13524 --cuadros 110`. Claves: `sala calle granero tesoro
pueblos obras saber nadie` y las que apremian: `rebelion guerra volcan fuego crecida brote mando ley`; pedidas sin que pase nada, el pie
sale vacío.

Fiados y banco (`seats/coffer.rs`, muebles en `furniture/coin.rs`): `--panel gobierno --escena fiados|banco|corrida` y `--panel vida --escena cuentas`. Los bancos abren hacia
el año 80: para verlos con cuentas de verdad, `--dias 29600 --pueblo 4`.

## Las escenas de las historias y del final

`seats/tale/` tiene una función por cada clase de historia de `strata_sim::stories::PATTERNS`; una clase nueva necesita su línea en `scenes!` (hay
una prueba que lo pide). `Told` es la historia con su día: la gente, la era y la estación de entonces. `seats/farewell.rs` son las tres
escenas de la página de cierre. Para verlas: `--captura libros.png --panel historias --escena libros --cuadros 90` (vive hasta que una isla
cuente esa historia, a veces dos o tres minutos) y `--captura fin.png --panel fin --escena ultimo-dia --cuadros 90`. Claves de historia: `dinastia
trono caida huerfano rivales magnate quiebra funeral victoria diques desastre cumbre desgracia aguante empezar juntos enemigos apagada hijos
tronco traicion robos inocente ladron tronos libros`; del final: `ultimo-dia epocas gente`.

## Las escenas de las decisiones

`seats/choice/` tiene una función por asunto (`need.rs` las cartas de necesidad, `door.rs` lo que pasa a la puerta de alguien, `trades.rs` los oficios,
`town.rs` la plaza), que recibe la opción o ninguna. `Board` monta la escena: no pone a nadie dos veces ni a quien ha muerto. Para verlas:
`--decisiones --captura tentacion.png --panel tentacion --escena tentacion:1 --cuadros 110` (sin `:1`, la situación). Panel y clave de escena:
`hambre dolencia puesto-perdido tentacion pedida plaza acusacion gravamen marcharse alzamiento` son iguales; `ascenso` enseña `oferta` o `plaza`, la que llegue antes, `vecino`
enseña `a-la-puerta` y `oficio` enseña `primer-oficio`.

## Las escenas de las personas

`seats/company.rs` pone a quien se sigue con la persona elegida en el panel de su gente. Para verlas: `--captura consolar.png --panel gente --escena trato:consolar
--cuadros 110`. Claves: `trato` y `trato:` con `hablar confiar consolar regalar pedir cortejar casarse discutir rumor`.

## Las imágenes del menú

Junto al menú de inicio se turnan la isla y una escena de cada modo, hechas con las piezas de los asientos y del taller (`cover.rs`,
`cover/cast.rs`). No hay modelos nuevos: una escena nueva de una vida o de un pueblo sale aquí sola si va en `WELCOME` (vidas) o en su
`reel`. Para verlas: `--captura menu.png --modo gobierno:2 --cuadros 100`.

## El taller del laboratorio

`apps/bevy/src/lab/workshop.rs` pone el banco, las bandejas y las cosas de cada pregunta alrededor de las islas; `balance.rs`, las
balanzas. Las cosas son modelos del kit con el lado mayor puesto a 1: una regla nueva necesita la suya en `tool` (hay una prueba que lo
pide). Para verlo: `--captura taller.png --laboratorio 1::3 --cuadros 90` (`0:3` es la página de preguntas con tres elegidas,
`1:0:3` el primer pueblo de cerca). Con menos de unos 60 cuadros la captura puede salir negra: aún no están los materiales.

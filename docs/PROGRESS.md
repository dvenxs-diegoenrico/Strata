# STRATA — progress log

## Un cielo que funciona, y las texturas y luces en todos los modelos (2026-12-26)

**Por qué.** Diego pidió llevar los doce efectos a todos los gráficos y un cielo con sol, luna, estrellas y astronomía al que
sigan todos. Solo cambia la vista: no hay reglas, dados ni partidas guardadas nuevas.

**Construido.**
- **El cielo** (`sky.rs`, `shaders/sky.wesl`; explicado en `docs/MODELOS.md`): sol con estaciones, luna con fases, eclipses,
  estrellas que giran, Vía Láctea y tres planetas, calculados con la fecha de la isla.
- **La luz sale del cielo.** La única luz es el sol o la luna, y sombras, relieve, brillos, bordes, luz a través, cáusticas y
  niebla la siguen. A mediodía el aspecto es el de antes. De noche se encienden las ventanas.
- **Mirar arriba** (Re Pág, Av Pág o botón derecho); está en la guía. Capturas: `--hora`, `--mirar` y `--rumbo`.
- **Efectos en todo**: ríos y lagos también reflejan y tienen cáusticas; las piezas redondas de árboles, objetos, edificios y
  sombreros son lisas y los bloques tienen el canto matado; las láminas enseñan los materiales sin desenfoque ni niebla.

**Corregido.**
- Una raya cruzaba el mar: a más de unas 24 unidades la tinta tomaba por contorno el agua vista casi de canto y la pintaba
  entera de oscuro. Ahora descuenta lo que la propia superficie se aleja (`running` en `toon.wesl`).
- El espejo del mar recortaba el cielo: quitaba lo sumergido inclinando el plano cercano, y eso inclinaba también el lejano. Ahora lo
  quita el sombreador.

**Pruebas que cambian, y por qué.**
- `the_hour_only_shows_while_the_clock_is_paused` se retira: la hora se escondía en marcha porque parpadeaba. La sustituye
  `the_sky_keeps_a_slow_day_whatever_the_speed_of_the_game`, que comprueba que no hay saltos a ninguna velocidad.
- La prueba del plano cercano del espejo se retira con ese plano; queda la que comprueba que el ojo del espejo está bajo el agua.
- La de los tocones mide superficie y no vértices: un tocón redondo tiene más vértices que antes y sigue siendo pequeño.
- La del mar cuenta también ríos y lagos, que ahora van en la misma malla.

**Comprobado.** 684 pruebas en 87 programas, ninguna falla; `fmt` y `clippy` limpios. El eclipse calculado para el día 868 sale ese día en
su sitio. Rehechas las 19 láminas del catálogo; las de cerca y los bucles animados son aún de antes.

**Límites.** La hora que se ve es la del cielo (un día cada tres minutos), no la de la simulación. Las ventanas se encienden todas a la
vez, sin mirar si hay alguien. Solo se ha dibujado con una GPU por software: falta medir la velocidad en una tarjeta de verdad y
abrirlo en el navegador.

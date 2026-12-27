# STRATA — progress log

## Repaso de las ramas: lo que faltaba en `main` (2026-12-27)

Entran la tarjeta de la vista previa, los materiales, el cielo y el espejo del mar (`claude/practical-lovelace-hmpmwu`) y la
nota sobre la alfabetización. De `strata/ipad-web` se traen a mano las tres cosas que `main` no tenía: las marcas del
planificador usan `MarkMaterial` (Safari rechaza el sombreador de `StandardMaterial`), un arrastre que empieza en un panel no
gira la cámara, y el perfil `web` usa LTO `thin`. Sus otros arreglos (puntería y tamaño en pantallas densas) ya estaban.

**Fuera, a propósito.** `claude/trusting-thompson-k0l9aw` (moneda y clima encendidos): falla la prueba M2 de tamaños de
pueblo, 15 de 24 semillas contra 17, y espera a Diego. `strata/land` (`arable`): nació antes de unas 120 entregas de `main` y
habría que rehacerla. Las demás ramas sin fusionar son versiones antiguas de trabajo que ya está aquí por otro camino.

## Por qué baja la alfabetización con `indexation`: no baja nadie, hay más gente

**Pregunta de Diego.** Con la moneda por cabeza la alfabetización era la única cifra que empeoraba (431 → 389 ‰ de
mediana en 100 semillas; 404 → 341 en 24).

**Descartado, midiendo.** (1) Un coste fijo: aprender a leer no cuesta monedas; las únicas reservas en `verbs.json` son
las de ayudar (100) y darse un gusto (150). (2) Que se estudie menos: 10 semillas, por década, adultos que estudian
20-22 ‰ con y sin la capa; oficios de fe 163 y 164 ‰; habilidad de fe por adulto igual. (3) Que los hogares, al tener más,
gasten en vez de estudiar: en hogares con más de 150 monedas estudia el 18 ‰ sin la capa y el 20 ‰ con ella.

**Lo que es.** En las 50 semillas de `docs/audit/game_map_all*_2026-12-26c.json`, semilla a semilla: la proporción baja
de 390 a 369 ‰ de media (−21, error típico 9), pero el número de lectores es el mismo: 971 contra 950 (−21, error típico
26, indistinguible de cero), con 110 habitantes más (2 469 → 2 579). La capa evita muertes de hambre, que son de hogares
pobres donde se lee menos (151 ‰ contra 192 ‰ en el resto), y esos vecinos de más cuentan en el denominador. La mediana
exagera la caída porque la distribución es ancha (cuartiles 269-404-477 contra 272-355-441): la media baja 21, la
mediana 49.

**Decisión.** No se toca ninguna regla: no hay nada roto. Si se quiere que la isla lea más, la palanca es la escuela de
los pueblos rezagados (Cenizal y Puerto se quedan en 0-28 % en la semilla 7 con las dos reglas), no la moneda.

## Ciclos del clima: los años secos llegan juntos (capa `climate`, bandera 27; fuera del juego y de «all»)

# Partidas de 200 años y un aspecto por era

Estado: **aprobado por Diego el 2026-12-26**. Plan: `docs/superpowers/plans/2026-12-26-partidas-de-200-anios.md`.

## Qué y por qué

Las partidas nuevas duran 200 años en vez de 100, y cada una de las siete eras tiene su propio aspecto. Hoy la partida
termina antes de las dos últimas eras: de 42 semillas de 100 años, ninguna pasó de Internet. Diego quiere, a la larga,
partidas sin final; esto es el primer paso.

Medido con las reglas del juego en una copia desechable (8 semillas × 300 años; ninguna isla se extinguió):

| Era | Año típico | Rango |
|---|---|---|
| Red eléctrica | 87 | 77–106 |
| Internet | 111 | 99–128 |
| Automatización | nunca | — |
| Horizonte Strata | 142 | 121–165 |

## Fuera de alcance

- Partidas sin final, elegir la duración, y acelerar la carga.
- Alargar partidas ya guardadas: siguen acabando en el año 100.
- Encender `price_signal`, `arable` o `charters`, y cambiar el ritmo de los descubrimientos.

**Sería un fracaso** que una partida guardada cambiara de historia, o que una era se quedara sin verse.

## Enfoques

1. **200 años para todas las partidas nuevas. Elegido por Diego.** Una sola duración que equilibrar; hasta la semilla más
   lenta deja unos 35 años de última era.
2. El jugador elige 100, 200 o 300. Más flexible, pero cada duración se equilibra y se prueba aparte.
3. Sin final. Es la meta. Cargar repite la partida entera, así que antes hay que guardar la isla y no solo las órdenes.

## Diseño

### 1. La duración es un dato de la partida
- `World` guarda su último mes. Las comprobaciones que hoy usan `END_MONTH` y `END_DAY` (fin de partida, comercio, barcos,
  avisos de sequía, actividades, validación al cargar) leen ese dato. Así, «sin final» será otro valor y no otra búsqueda.
- **Guardado:** una bandera nueva en la palabra de capas extra y, solo con ella, una palabra más en la cabecera con el
  último mes. Sin la bandera son 100 años, así que los guardados de hoy se leen y se escriben igual, byte a byte.
- Bit 20: `price_signal` y `arable` ya usan el 18 y el 19 en sus ramas, y así ningún orden de llegada a `main` choca.
- Al cargar se rechaza una duración que no sea 100 o 200 años.
- El motor mensual antiguo sigue en 100 años.
- `strata-report`, `strata-audit` y `strata-crisis` aceptan hasta 200 años, con 100 por defecto para que los informes
  de siempre sean comparables.
- Los textos del menú y del tutorial dicen 200 años. La meta del tutorial (500 habitantes, 7 generaciones...) es hoy
  solo texto: ninguna regla la comprueba, y este trabajo no lo cambia.

### 2. La era de la automatización se puede ver
Pide la misma técnica final de medicina (T6) que el Horizonte, y cuando llega ya está todo lo demás: la isla la salta.
En las partidas de 200 años pedirá medicina T5. Con lo medido empezaría hacia el año 124, unos 18 antes del Horizonte.
Las partidas de 100 años conservan la regla de ahora.

### 3. Revisión del equilibrio
50 semillas × 200 años con dos pasadas idénticas, y un informe nuevo en `docs/audit/`. Se mira población, hambre,
motines, finales, eras y tiempo de simulación y de carga. Si algo sale mal se le enseña a Diego antes de tocar reglas.

### 4. Tres aspectos nuevos (de cuatro a siete)

| Era | Aspecto |
|---|---|
| Orígenes | **nuevo**: madera, paja, patios de tierra, lana sin teñir |
| Agraria y cívica | el primero de hoy: cal, teja roja, plaza empedrada |
| Industrial | el de hoy |
| Red eléctrica | el de hoy |
| Internet | **nuevo**: vidrio y paneles claros, antenas, primeras placas solares, bicis, pantallas en la plaza |
| Automatización | **nuevo**: casas modulares blancas, invernaderos, robots en el campo |
| Horizonte | el último de hoy: tejados verdes y sol |

Cada uno cubre casas, edificios, plaza, patios, campos, barcos y ropa, de cerca y de lejos. La prueba que impide que
algo se quede atrás pasa a exigir siete formas o una razón en la lista de cosas sin época.

## Pruebas
- Todas las partidas congeladas siguen idénticas byte a byte, y una guardada hoy acaba en el año 100.
- Una partida de 200 años guardada en el año 150 se carga y acaba igual; hay una congelada nueva.
- Un barco puede zarpar en el año 99 de una partida de 200, y no en una de 100.
- Una partida de 200 años pasa por las siete eras; la vista las dibuja sin usar la opción de vista previa.
- Los siete aspectos pasan las pruebas de tamaño, separación y formas.

## Orden
Cuatro entregas, cada una con sus pruebas: duración, era de la automatización, equilibrio y aspectos. **El juego no pasa
a 200 años hasta que Diego vea el informe de equilibrio.**

## Decisiones mías, para corregir
- Las partidas ya empezadas no se alargan.
- El aspecto de hoy pasa a la era agraria, y es la de los orígenes la que recibe uno nuevo y más humilde.
- La era de la automatización se arregla bajando un requisito, no frenando el Horizonte.

## Riesgo
Los años tardíos se simulan más despacio (300 años cuestan unas seis veces lo que 100) y cargar repite la partida.
Falta medir cuánto tarda una de 200 en el juego y en el navegador; si es demasiado, se habla antes de encenderla.

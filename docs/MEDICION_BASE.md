# Medición de la base (origin/main 9865322) antes de M1

Informe: `strata-report --seed S --years 100 --houses --demography --careers --trade --state --justice
--rumors --unrest --polity --council --rebellion --diplomacy --migration --funerals --floods --spoilage --stories`
(dificultad por defecto `Gentle`). Semillas 42, 1, 2, 3, 4, 5.

| semilla | población | muertes hambre | precio final (min-max) | Gini ‰ | pactos (rotos) | leyes distintas | gravámenes distintos | legitimidad mín | votos rechazados | diques | crecidas |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 42 | 1675 | 412 | 20-20 | 639 | 99 (99) | 1 | 1 | 1000 | 0 | 0 | 58 |
| 1 | 1782 | 410 | 20-20 | 649 | 127 (127) | 2 | 1 | 1000 | 0 | 0 | 62 |
| 2 | 1809 | 310 | 20-20 | 683 | 82 (82) | 2 | 1 | 1000 | 0 | 0 | 66 |
| 3 | 1803 | 471 | 20-22 | 735 | 134 (134) | 2 | 1 | 1000 | 0 | 0 | 47 |
| 4 | 1763 | 309 | 20-20 | 669 | 71 (71) | 2 | 1 | 1000 | 0 | 0 | 51 |
| 5 | 1796 | 343 | 20-20 | 666 | 62 (62) | 2 | 1 | 1000 | 0 | 0 | 35 |

## Confirmado en las 6 semillas
- 100 % de los pactos se rompen; 0 diques tras 35-66 crecidas; gravamen idéntico y legitimidad 1000 en todos los pueblos;
  0 votaciones rechazadas; Gini 639-735.
- Graneros llenos al final (520k-916k de grano por pueblo, unos 300 días) con 310-471 muertes por hambre: es pobreza, no falta de grano.

## Matices respecto al prompt
- **El precio no es plano toda la historia.** Semilla 42: 20 (año 5) -> 23 (año 10) -> 31-35 (año 25) -> 21-37 (año 50) -> 20-23 (año 75) -> 20 (año 100).
  Hay tensión en las décadas 1-5; luego el stock se acumula y el precio cae al suelo. El suelo (20) solo es "plano" al final.
- **El hambre está repartida, no solo al final** (semilla 42, acumulado): 147 (año 10), 217 (25), 275 (50), 310 (75), 412 (100).
  Un tercio en la primera década (arranque) y 102 en el último cuarto (desigualdad creciente).
- **Las filas de relaciones uniformes no son universales**: dispersión por fila 4, 1, 1, 46, 3, 0 (semillas 42, 1, 2, 3, 4, 5).
  Es fuerte en la 42 y la 5; la 3 sí diferencia pueblos.
- **El spoilage empeora el hambre** (A/B `all` vs `all,-spoilage`, 4 semillas, 100 años): muertes por hambre 375 vs 251 (+49 %),
  pactos 103 vs 10, tesorerías 971 vs 207, grano podrido 120,8 M vs 0. Hoy la capa de spoilage destruye grano sin crear escasez real del mercado.
- Cosecha estimada >= ~145 % del consumo (stock casi constante con ~0,26 M/año podridos y ~0,16 M/año perdidos en crecidas por pueblo,
  frente a ~0,94 M/año consumidos). No es una medición directa de la cosecha: falta instrumentarla.

## Código
- `data/world/world.json` tiene `pricing` y `production` que **ningún `.rs` lee**; `campaign/ledger.rs::quote` fija `min: 20`, `step 8`,
  `max 68` (Gentle) en el código. Contradice "no hard-codear contenido" y es el sitio natural del suelo de precio relativo.
- Inicio: `grain = población * 85` días-ración, pero a los 5 años ya hay unos 360 días de reserva (tope `granaryDays` 350).

## Sin medir todavía
- Series anuales (precio, reserva, hambre por causa pobreza/escasez): `strata-report` solo da el estado final y el acumulado.
- Muertes por hambre con grano disponible vs sin él: hace falta instrumentar el motor (propuesto para M1).

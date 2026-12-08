# To-do de Strata

Este tablero sigue el alcance jugable de [DESIGN.md](DESIGN.md). La [guía de desarrollo](DESARROLLO.md) explica cómo compilar y verificar cada cambio.

## Entregas

| Avance | Estado | Referencia |
| --- | --- | --- |
| Primera partida guiada, isla ampliada y lugares por pueblo | Integrado en main | `fea512a`. |
| Panel de linaje y reportes de Eager Bell en Rust | Integrado en main | `ea1d830`. |
| Alertas agrupadas, sequía visible y mortalidad en Abasto | Integrado en main | `ef8f5ae`, merge `5f826b3`. |
| Pronóstico, pozos, riego y elección de sucesor | Integrado en main | `f1d45e2`, merge `5f826b3`. |
| Decisiones de Modo Vida: tarjeta de hambre con costes, riesgos y consecuencias en la Crónica | Probado, pendiente de aprobación | Rama `strata/decisiones-vida`. |
| Oficios v1: cuatro escalas con seis rangos, plazas, requisitos, caída y apelación | Probado, pendiente de aprobación | Rama `strata/oficios`. |
| 0.13.0 · Traslado asistido de un hogar durante una sequía | Probado, pendiente de aprobación | [Rama de revisión](https://github.com/dvenxs-diegoenrico/Strata/tree/strata/migracion). |
| 0.14.0 · Tres islas, rutas marítimas de grano y marcador personal | Probado, pendiente de aprobación | [Rama de revisión](https://github.com/dvenxs-diegoenrico/Strata/tree/strata/archipielago). |
| Comercio marítimo de los mercaderes (replay versión 11) | Probado, pendiente de aprobación | Rama local `strata/comercio-maritimo`, sin subir. Activado solo con `strata-report --trade`. |
| Tesorerías y gravámenes de pueblo (replay versión 12) | Integrado en main | Hito 8 de `PROGRESS.md`. Activo por defecto en el juego junto con oficios y comercio. |
| Ley, crimen y justicia (replay versión 13) | Rama `strata/justicia` | Hito 9 de `PROGRESS.md`. Activo por defecto en juegos nuevos. |
| Rumores (replay versión 14) | Rama `strata/rumores` | Hito 10 de `PROGRESS.md`. Activo por defecto en juegos nuevos. |
| Descontento y motines (replay versión 15) | Rama `strata/politica` | Hito 11 de `PROGRESS.md`. Activo por defecto en juegos nuevos. |
| Gobernantes, legitimidad y ley del gravamen (replay versión 16) | Rama `strata/gobierno` | Hito 12 de `PROGRESS.md`. Activo por defecto en juegos nuevos. |

## Próximos avances

- [x] **Traslado asistido por sequía** (§3.5). Comparar destinos y trasladar un hogar entero. Se comprobaron el cambio de población, las monedas, el parentesco, la causa en Crónica y la restauración del replay. La prueba de escritorio verifica el bloqueo de un destino seco y el seguimiento tras llegar. La confirmación admite un traslado por pueblo de origen cada siete días.
- [x] **Archipiélago y rutas de grano** (§3.6 y §7). Se comprobó la ubicación de los cinco pueblos y sus lugares, el marcador personal, el barco en tránsito en 2D y relieve, y la entrega diferida. El replay v8 reconstruye la carga en tránsito y registra la llegada. Para repetir la prueba visual, usa `strata-native --smoke-archipelago <directorio-existente>`.
- [x] **Comercio marítimo de los mercaderes** (§7), primera versión. Un mercader de Comercio con rango 3 o más compra grano en su pueblo, lo envía a otra isla y cobra a la llegada al precio de ese día, con un flete que cobran los hogares de los rangos 1 y 2. Conserva la moneda y el grano, usa noticias con un mes de retraso (así puede perder) y limita el recargo a 2x. Activo por defecto en el juego desde el hito 8. La caída del 16 % de población en modo histórico tenía una causa clara (los mercaderes vaciaban la caja que paga los jornales) y se corrigió con un colchón de jornales; ahora la población histórica es igual a la de sin comercio (ver `PROGRESS.md`, hito 7). Activarlo por defecto en el juego queda como decisión de producto. Fuera de esta versión: libro de órdenes, aranceles o embargos del jugador y otros bienes.
- [x] **Tesorerías y gravámenes** (§7.7 y §6.3), primera versión. Cada pueblo tiene una tesorería; la llenan un gravamen mensual sobre la riqueza de los hogares por encima de 15 000 monedas, un gravamen sobre herencias grandes y un arancel del 5 % a los mercaderes; la vacían limosnas (pagan la ración de un hogar sin dinero) y obras (refuerzan la caja que paga los jornales). Conserva la moneda y la tesorería no se convierte en un nuevo acaparamiento. Con 12 semillas: -26 % de muertes por hambre en modo benigno y +30 % de población en modo histórico. Pendiente: evasión y control, otros impuestos (cabeza, tierra, ventas, diezmo), decretos del jugador sobre las tasas y gráfico de movilidad social.
- [x] **Ley, crimen y justicia** (§6.4), primera versión: hurto y evasión de impuestos, castigados por una guardia que paga la tesorería (más dinero, más vigilancia). Moral según rasgos y valores. Pendiente: cárcel, testigos y rumores, violencia, contrabando, decreto del jugador sobre el presupuesto de la guardia y su vista en la interfaz.
- [x] **Rumores** (§4.4 y §6.6), primera versión: tras un hurto la víctima sospecha; si nadie vio al ladrón puede acusar a un vecino inocente (rumor falso). Los rumores se cuentan por la red de opiniones, se creen con la confianza de quien los cuenta, empeoran la opinión y la fama del nombrado y se apagan si nadie los repite. Pendiente: rumores de precios y escasez (hoy sólo opiniones), propaganda, periódicos y su vista en la interfaz.
- [x] **Descontento y motines** (§8.3), primera versión: cada pueblo tiene un nivel de descontento que sube con el hambre, los gravámenes y la brecha entre ricos y pobres, y baja con las limosnas y obras; protestas y motines en que los pobres reparten parte de lo que tienen los acomodados. Pendiente: gobernantes, facciones, leyes, legitimidad, huelgas, rebelión, diplomacia y guerra (§8.1-8.5) y su vista en el mapa.
- [x] **Gobernantes y legitimidad** (§8.1-8.2), primera versión: cada pueblo tiene un gobernante (hereda el hijo adulto mayor o se designa al hogar más rico), una legitimidad que baja con el descontento y los motines, destitución si cae demasiado, y una ley del gravamen que fija el gobernante según sus valores (equidad frente a riqueza). Pendiente: grupos de interés, catálogo de leyes y vías (decreto, voto, referéndum, revolución), guerra civil, diplomacia y guerra.
- [ ] **Migración autónoma** (§3.5 y §5.2). Los hogares evalúan agua, abasto, espacio y vínculos. Una crisis prolongada puede impulsar salidas graduales. Comparar una misma semilla con la regla activada y desactivada, medir población y mercados, y probar la carga de partidas anteriores.
- [ ] **Funerales y reputación familiar** (§5.4 y §12.4). Añadir un acto social con participantes reales, una biografía breve basada en eventos y un efecto trazable sobre sus vínculos. La sucesión jugable ya tiene su propia pantalla.
- [x] **Decisiones de Modo Vida** (§11.2 y §11.6). Primera tarjeta, la del hambre: cuatro alternativas con coste, banda de riesgo y valor al que sirven, intuición del personaje y consejo de su pareja. Las consecuencias llegan a la ficha y a la Crónica con su causa; el replay pasa a la versión 9. Dos tarjetas (hambre y enfermedad), deuda y reputación por audiencia (familia, pueblo) visibles en la ficha, préstamos con interés y un solo aplazamiento. Pendientes: más tarjetas como datos nuevos y consejeros que dependen de los oficios. Para reproducir la prueba, ejecuta `strata-native --smoke-card <directorio-existente>`.
- [x] **Oficios, contratos y progresión** (§7 y §17.2), primera versión. Cuatro escalas (Comercio, Artesanía, Fe, Medicina), rangos 1 a 6 con plazas, edad, habilidad, capital, patrocinio y reputación del pueblo; el sueldo sube con el rango sin cambiar la masa salarial. Caída por hambre o mala fama con tarjeta de tres salidas. Quedan los rangos 7 a 10 (solo títulos), las tarjetas de Códice y los puentes entre escalas.
- [ ] **Otros desastres** (§3.5). Añadir un desastre con señales previas, recursos afectados y una decisión jugable. El protocolo de aviso debe distinguir un pronóstico de una urgencia.

## Cómo retomar un avance

1. Lee la tarea y su sección de diseño. Actualiza aquí el estado, la rama y el criterio de aceptación.
2. Trabaja en una rama `strata/*`. Si cambias reglas que afectan el resultado de una partida, revisa el formato del replay y prueba partidas de las versiones anteriores.
3. Antes de presentar un avance, ejecuta `cargo fmt --all --check` y `cargo test --workspace --locked --release`. Comprueba en el juego la acción y su consecuencia. Adjunta la prueba o captura y anota cualquier pendiente. Para reproducir la prueba del traslado, ejecuta `strata-native --smoke-relocation <directorio-existente>`.
4. Cuando se apruebe un avance, sube su rama, actualiza `main` desde GitHub, fusiona el cambio y verifica el commit remoto. Registra el commit de integración en este tablero. Un avance en revisión puede compartirse en su rama.

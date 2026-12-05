# To-do de Strata

Este tablero sigue el alcance jugable de [DESIGN.md](DESIGN.md). La [guía de desarrollo](DESARROLLO.md) explica cómo compilar y verificar cada cambio.

## Entregas

| Avance | Estado | Referencia |
| --- | --- | --- |
| Primera partida guiada, isla ampliada y lugares por pueblo | Integrado en main | `fea512a`. |
| Panel de linaje y reportes de Eager Bell en Rust | Integrado en main | `ea1d830`. |
| Alertas agrupadas, sequía visible y mortalidad en Abasto | Integrado en main | `ef8f5ae`, merge `5f826b3`. |
| Pronóstico, pozos, riego y elección de sucesor | Integrado en main | `f1d45e2`, merge `5f826b3`. |
| 0.13.0 · Traslado asistido de un hogar durante una sequía | Probado, pendiente de aprobación | [Rama de revisión](https://github.com/dvenxs-diegoenrico/Strata/tree/strata/migracion). |
| 0.14.0 · Tres islas, rutas marítimas de grano y marcador personal | Probado, pendiente de aprobación | [Rama de revisión](https://github.com/dvenxs-diegoenrico/Strata/tree/strata/archipielago). |

## Próximos avances

- [x] **Traslado asistido por sequía** (§3.5). Comparar destinos y trasladar un hogar entero. Se comprobaron el cambio de población, las monedas, el parentesco, la causa en Crónica y la restauración del replay. La prueba de escritorio verifica el bloqueo de un destino seco y el seguimiento tras llegar. La confirmación admite un traslado por pueblo de origen cada siete días.
- [x] **Archipiélago y rutas de grano** (§3.6 y §7). Se comprobó la ubicación de los cinco pueblos y sus lugares, el marcador personal, el barco en tránsito en 2D y relieve, y la entrega diferida. El replay v8 reconstruye la carga en tránsito y registra la llegada. Para repetir la prueba visual, usa `strata-native --smoke-archipelago <directorio-existente>`.
- [ ] **Comercio marítimo de los mercaderes** (§7). Usar existencias y precios para proponer intercambios entre pueblos que paguen el viaje. Probar conservación de bienes y moneda. Los envíos marítimos actuales se solicitan en Abasto.
- [ ] **Migración autónoma** (§3.5 y §5.2). Los hogares evalúan agua, abasto, espacio y vínculos. Una crisis prolongada puede impulsar salidas graduales. Comparar una misma semilla con la regla activada y desactivada, medir población y mercados, y probar la carga de partidas anteriores.
- [ ] **Funerales y reputación familiar** (§5.4 y §12.4). Añadir un acto social con participantes reales, una biografía breve basada en eventos y un efecto trazable sobre sus vínculos. La sucesión jugable ya tiene su propia pantalla.
- [ ] **Decisiones de Modo Vida** (§11.2 y §11.6). Implementar una decisión contextual completa con alternativas, coste, riesgo y consecuencias que aparezcan en la ficha y en la Crónica.
- [ ] **Oficios, contratos y progresión** (§7 y §17.2). Definir primero una trayectoria jugable completa y comprobar cómo cambia el ingreso, las opciones y el prestigio.
- [ ] **Otros desastres** (§3.5). Añadir un desastre con señales previas, recursos afectados y una decisión jugable. El protocolo de aviso debe distinguir un pronóstico de una urgencia.

## Cómo retomar un avance

1. Lee la tarea y su sección de diseño. Actualiza aquí el estado, la rama y el criterio de aceptación.
2. Trabaja en una rama `strata/*`. Si cambias reglas que afectan el resultado de una partida, revisa el formato del replay y prueba partidas de las versiones anteriores.
3. Antes de presentar un avance, ejecuta `cargo fmt --all --check` y `cargo test --workspace --locked --release`. Comprueba en el juego la acción y su consecuencia. Adjunta la prueba o captura y anota cualquier pendiente. Para reproducir la prueba del traslado, ejecuta `strata-native --smoke-relocation <directorio-existente>`.
4. Cuando se apruebe un avance, sube su rama, actualiza `main` desde GitHub, fusiona el cambio y verifica el commit remoto. Registra el commit de integración en este tablero. Un avance en revisión puede compartirse en su rama.

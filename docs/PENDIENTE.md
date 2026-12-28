# Lo que falta de DESIGN.md

Auditoría del repositorio contra `docs/DESIGN.md` (revisión tras el hito 19). «Hecho» significa que existe código con pruebas y
replay; «parcial» que existe una primera versión descrita en `PROGRESS.md`; «falta» que no hay código (búsqueda en
`packages/`, `apps/` y `tools/`).

## Resumen por sección

| § | Tema | Estado |
| --- | --- | --- |
| 2.1 | Modos de juego | **Vida**: hecho. **Observador**: de hecho (cámara y tiempo), sin modo propio. **Dinastía**: parcial (elegir heredero al morir, panel de linaje). **Patrón**: falta. **Laboratorio**: v1 por CLI. Escenarios con par: falta. |
| 2.3 | Control del tiempo | Parcial: pausa y 4 velocidades. Faltan «saltar a la próxima decisión/hito», piloto automático con umbral, bifurcar una semilla. |
| 2.4 | Metas (necesidades, ambiciones, oportunidades, amenazas) | Falta el panel de 3 metas y 3 pistas. Existen alertas y tarjetas. |
| 3.1-3.2 | Generación de mapa, estado por casilla | Parcial: isla de relieve y 5 pueblos (`terrain.rs`). Faltan placas, ríos, 14 biomas, recursos geológicos, fertilidad por casilla, bosque, contaminación, propiedad, presets de mapa. |
| 3.3 | Clima | Parcial: rendimiento anual y sequía con pronóstico. Faltan estaciones con ventanas de siembra, ciclo tipo El Niño, deriva climática. |
| 3.4 | Ecología (pesca, caza, bosque) | Falta. |
| 3.5 | Desastres | Hecho: sequía, **crecida**. **Epidemia (SIR)**, **volcán** e **incendio**: hechos. Faltan terremoto, langosta/plaga, tormenta/tsunami, meteoro; fase de rumor previa a cada uno. |
| 3.6 | Edificios como objetos, ruinas, caminos | Falta (hay casas decorativas y lugares por pueblo). |
| 4.1-4.2 | Cuerpo, personalidad, valores, rarezas | Hecho en gran parte (rasgos, 10 valores, rarezas, genes, hambre, condiciones). Faltan energía/sueño/estrés/dolor y afinidad de sexo/fertilidad por curva completa. |
| 4.3 | ~45 habilidades en 7 familias | Parcial: habilidad dentro de oficios (`careers.rs`); sin catálogo ni decaimiento. |
| 4.4 | Creencias | Parcial: solo sospechas de robo y su difusión. Faltan creencias de precios, propaganda, noticias, creencias falsas generales. |
| 4.5 | Memoria y emoción | Parcial: opiniones -100..100 y estado de ánimo. Faltan memorias episódicas (~40) y rencores heredados. |
| 4.6 | IA de utilidad, deliberación estacional | Hecho en versión simple (verbos semanales). Falta la deliberación de grandes decisiones (migrar, convertirse, unirse a rebelión). |
| 4.7 | Niveles de detalle T0-T3 y cohortes | Falta (todo se simula individualmente, ~1 100 habitantes). |
| 5 | Etapas de vida, familia, parentesco | Hecho (nacimientos, linaje, herencia, adopción parcial). Faltan hijos ilegítimos ocultos, adopción, familias de crianza. |
| 5.2 | Tipos de relación y cortejo | Parcial (matrimonios, opiniones). Faltan tipos (mentor, rival, amante...), cortejo, aventuras. |
| 5.3 | Educación | Falta. |
| 5.4-5.5 | Muerte, funerales, herencia | Hecho: causas, funerales, herencia fija. Faltan leyes de herencia alternativas, testamento, disputas, puntos de legado y reliquias. |
| 5.6 | Ambiciones | Falta. |
| 6.1-6.2 | Cultura y religión | Falta (sin sliders de normas, tenets, profetas, cismas, ideologías). |
| 6.3 | Instituciones | Falta salvo tesorerías de pueblo y la Fe como oficio. Sin gremios, iglesias, bancos, ejército, tribunales como agentes. |
| 6.4 | Ley, crimen, justicia | Parcial: robo y evasión, guardia, multas. Faltan juicio con jueces y abogados, cárcel, crimen organizado, mercado negro, prohibiciones. |
| 6.5-6.6 | Clase y movilidad; rumores y prensa | Rumores parcial (§4.4). Falta clase calculada, estadísticas de movilidad, periódico. |
| 7.1 | ~60 bienes y cadenas de producción | Falta: solo grano. |
| 7.2 | Mercados con libro de órdenes | Parcial: un precio de grano por pueblo; comercio marítimo de mercaderes. Faltan libro de órdenes, controles de precios, monopolios. |
| 7.3-7.4 | Dinero, bancos, crédito | Parcial: moneda entera conservada, deudas de tarjeta. Faltan bancos, reservas, préstamos con tasa y colateral, apalancamiento, seguros. |
| 7.5-7.6 | Empresas y trabajo | Parcial (plazas de oficios, salarios). Faltan empresas con P&L, sindicatos, huelgas. |
| 7.7 | Impuestos | Parcial: gravamen a la riqueza, sucesión, arancel. Faltan cabeza, tierra, ingreso, ventas, diezmo; gasto en ejército y tribunales. |
| 7.8 | Economía en la sombra | Falta (contrabando, falsificación, usura, extorsión). |
| 8.1-8.3 | Gobiernos, leyes, inestabilidad | Hecho en primera versión (gobernantes, grupos, estatutos, decreto/voto/referéndum, motines, guerra civil). Faltan formas de gobierno distintas, partidos, elecciones, revolución con cambio de régimen. |
| 8.4-8.5 | Diplomacia y guerra | Primera versión (relaciones, pactos, guerra por rondas). Faltan alianzas, matrimonios reales, tributo, vasallaje, espionaje, ejércitos en el mapa, batallas con desglose, movilización con efecto económico, secuelas (veteranos, viudas, canciones). |
| 8.6 | Espionaje e intrigas | Falta. |
| 9 | Conocimiento y tecnología (~150 técnicas) | Empezado: capa de descubrimientos (`campaign/discoveries.rs`, `data/world/discoveries.json`) con técnicas por pueblo que se pierden sin quien las practique y eras nombradas por lo que la isla sabe; no está en el juego por defecto. Faltan la mayoría de las técnicas. |
| 10 | Oficios | Parcial: 4 escalas × 6 rangos (el diseño pide 42 en 8 familias y rangos 1-10), caída y apelación. Faltan Códice de mecánicas ocultas, política de oficina y rivales. |
| 11.1 | Rueda de ~120 verbos | Parcial: 5 actividades y verbos de opinión. |
| 11.2-11.6 | Tarjetas, esquemas, negociación, contratos | Tarjetas: una (hambre). Faltan esquemas, negociación, contratos con cláusulas; reputación por audiencia. |
| 12.1 | Grafo causal | Hecho (eventos con `cause`, botón «¿Por qué?»). Falta el filtro por importancia y la compactación por décadas. |
| 12.2-12.3 | Cribador de historias (~40 patrones) y director | Parcial: 26 patrones y panel `H`; faltan ~14 patrones (profeta, venganza, héroe improbable, apuesta fallida...: piden reglas que aún no existen), seguimiento de historias y director. |
| 12.4 | Generación de texto | Parcial: crónica y biografías en funerales. Faltan obituarios, epitafios, ladridos, leyendas, narrador LLM. |
| 12.5 | Herramientas de historia | Parcial (crónica, linaje, ficha de persona). Faltan línea de tiempo, diario de historias. |
| 13 | Laboratorio (mutadores, gemelos, lotes, barridos, informes, vídeo) | **v1 hecho** (`strata-lab`: capas como mutadores, gemelos, lotes, titulares, código compartible) y **en el juego** (menú → Laboratorio: de 1 a 5 preguntas, islas gemelas, veredictos con su suerte). Faltan mutadores numéricos, barridos, titulares por década y vídeo. Existen el replay y `strata-report` como base (semilla + órdenes) y la comparación manual con/sin regla. |
| 14.1 | Siete niveles de zoom | Parcial: mapa de isla y relieve 3D, persona. Faltan planeta, calle, interior y «mente». |
| 14.4 | Audio | Parcial: ambiente según lugar, hora y estación, y llamadas de la vida seguida. Faltan música por capas, oficios que suenan y voces. |
| 14.5 | Accesibilidad | Parcial; sin revisión formal (paletas, texto escalable). |
| 15 | Arquitectura | Se cumple (Rust puro, flujos RNG, orden fijo, replays versionados). Falta el DSL de reglas y el lenguaje de datos general; las capas políticas usan JSON por sistema. |
| 15.7 | Presupuesto de rendimiento / 20 000+ agentes | Falta medir; hoy ~1 100. |
| 16 | Modos de fallo | Detectores parciales (conservación de dinero, tests de hambre). Falta el panel de métricas y la ejecución nocturna de 200 semillas. |
| 17.1 | Hitos 8-14 del diseño | 8 (creencias/crimen) y 9 (política) en primera versión; **10 (narrativa), 12 (LOD), 13 (Dinastía/Patrón/Códice), 14 (creador de vídeo) sin empezar**. |

## Hallazgos que conviene investigar antes de seguir

1. **(Resuelto en el hito 20, activando `--spoilage`)** **El grano se acumulaba sin límite** (300-800 días de consumo a los pocos años). Por eso las crecidas casi no cambian el hambre y la
   migración tampoco. Falta deterioro del grano almacenado (§7.1 «los bienes se estropean») y/o consumo más elástico.
2. **(Medido de nuevo con la conservación activa: crecidas +6 % muertes por hambre; migración -1 %, ruido.)** **Las capas recientes no tienen efecto económico fuerte**: la guerra no moviliza trabajo, la migración no ayuda al hambre, la
   reputación familiar es solo un contador.
3. **Solo un bien (grano)**: las cadenas del §7.1 son la mayor distancia entre el diseño y el código.

## Orden propuesto (de menor a mayor riesgo, cada uno en su rama y replay)

1. Deterioro del grano y hallazgo 1 (rápido, arregla la señal de varias capas).
2. Cribador de historias y diario (hito 10): usa el grafo ya existente, no cambia la simulación.
4. Más desastres (terremoto, langosta) siguiendo el patrón de crecidas.
5. Segundo bien y cadenas de producción, bancos y préstamos.
6. Cultura y religión; tecnología viva.
7. LOD y cohortes (hito 12) cuando haya más de ~5 000 habitantes.

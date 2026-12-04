# Migración nativa de Strata

## 0.6.0: cámara y bendiciones

- El juego y el motor forman un workspace Cargo en la raíz. La rama
  local de trabajo es `rust/native-island`.
- El mapa se puede arrastrar y acercar hasta 5×. La vista cercana muestra
  más habitantes reales de cada pueblo y conserva la selección individual.
- Cosecha, resguardo y familias tienen coste, duración y efectos propios.
  Sus animaciones se dibujan sobre el pueblo al aplicar el decreto. El
  replay incluye los decretos nuevos y acepta los formatos anteriores.

## 0.5.0: padrón y familias

- La ficha principal de cada pueblo tiene su propio panorama en vivo y
  color de acento. Cambia al seleccionar el pueblo desde el mapa y
  conserva las acciones y los datos del pueblo seleccionado.
- El padrón permite recorrer el archivo completo o limitarlo al pueblo,
  los seguidos o una familia. Filtra vivos, menores de un año y fallecidos;
  la búsqueda usa nombre o identificador individual.
- El archivo de parentesco lee progenitores, pareja registrada e hijos
  directamente del motor. Las fichas muestran hitos de nacimientos,
  fallecimientos y decisiones del jugador a partir de los registros reales.
- El guardado de escritorio conserva la lista de seguidos y el habitante
  activo junto al replay. Los archivos de versiones previas siguen abriendo.
- Se recuperó el catálogo y el hash de nombres del prototipo TypeScript.
  Al cargar una partida anterior puede cambiar el nombre visible, pero el
  identificador de linaje, sus relaciones y sus resultados se mantienen.

## 0.4.0: lugares y estado visible

- Seis puntos del trazado original tienen fichas con un acercamiento de
  la escena en vivo. Mercado y campos muestran datos del motor y exponen
  acciones ya existentes. Puente y taller son lugares de exploración.
- La vista usa hasta dos habitantes por pueblo y conserva al seguido si
  está vivo. La figura cambia según edad, actividad, cosecha o escasez.
  Las caminatas representan la actividad; no hay rutas simuladas.
- El calendario y el clima cambian la paleta del mapa y los cultivos.
  Pausar congela las animaciones del mapa y avanzar un mes actualiza las
  poses y el entorno. La simulación mantiene las reglas de 0.3.0.

## 0.3.0: del panel a la partida

- Menú nativo de inicio con nueva partida, carga, regreso al mundo y
  confirmación para iniciar otra partida.
- El mapa ahora lee `island_layout.json` y las celdas, fotogramas y
  transformaciones UV de `manifest.json`. Se dibujan agua animada, barcas,
  edificios y figuras de residentes. Los paseos son de presentación, con
  un elenco vinculado a IDs de habitantes vivos del motor.
- La rama `claude/life-choose` y `docs/VIEW_BRIDGE.md` informaron la
  primera tarjeta de actividad. El jugador puede elegir descanso o
  trabajo adicional en la cosecha una vez por mes y ver el resultado en
  la crónica. El catálogo y la frecuencia semanal del original quedan
  pendientes.
- El formato de replay añadió las actividades y sigue aceptando partidas
  0.2.0. La demo continúa en 2D y usa el arte original empaquetado.

## Base 0.2.0

Revisión 0.2.0. Se compararon las referencias de GitHub con las ramas
locales. La demo original de referencia es `hd2d-viewer@27271b3`. Hay
variantes jugables en las ramas de simulación y de Life, y documentos con
propuestas que todavía no forman parte de esas variantes.

| Rama / referencia | Qué aporta | Estado del port nativo |
| --- | --- | --- |
| `main@b411257`, `Design.md` | Diseño original | Visión de largo plazo |
| `claude/amazing-gates-wh8qjj@b37a703`, `docs/DESIGN.md` y plan de expansión | Arquitectura determinista, hojas de ruta y consolidación | Portados RNG, hash y calendario; réplica nativa de comandos y persistencia |
| `claude/charming-faraday-veuh9l@2ba6a07`, especificación M5, `docs/PROGRESS.md` y datos JSON | Economía, decisiones, demografía, salud, casas y linajes | Mercado agregado y demografía mensual; pendientes hogares, economía individual, mente, medicina, casas y herencia |
| `claude/life-choose@9b8bab7`, `docs/VIEW_BRIDGE.md` | Decidir la próxima actividad de alguien y consultar sus consecuencias | Explicación del mercado a partir de datos registrados; pendientes acciones semanales y grafo causal general |
| `claude/eager-bell-i2dk8m@a0281df`, `docs/STRATA_OVERVIEW.md`, `tools/demo` | Variante Lifeline para iPad y perspectiva de una vida | Pendientes interfaz táctil y paridad con las acciones de Lifeline |
| `hd2d-pipeline`, `hd2d-merged`, `claude/practical-lovelace-hmpmwu` y `hd2d-viewer` | Arte empaquetado, diorama, shaders y animación | La demo reutiliza el mapa 2D y los retratos. Pendiente portar el visor HD-2D, luego las herramientas de producción de arte |

## Reglas y diferencias de 0.2.0

- El calendario coincide con el de TypeScript: 24 h por día, 7 días por
  semana, 28 días por mes y 336 días por año. La demo conserva pasos
  mensuales. No ejecuta todavía los sistemas diarios y semanales de M5.
- Se trasladó la fórmula de precio de `packages/sim/src/economy/formulas.ts`.
  Las constantes siguen `data/world/world.json`. La reserva se mide con
  respecto a la ventana de cosecha. El mercado nativo usa dos cuentas
  agregadas por pueblo, con salarios y ventas mediante transferencias
  enteras. Los hogares individuales y la revisión semanal requieren el
  siguiente corte de simulación.
- Las compras descuentan existencias, el poder adquisitivo y el clima
  influyen en el abasto, y el panel ¿Por qué? usa la cosecha y las compras
  registradas por el propio motor. Aún no hay IDs de causas generales.
- La partida es un replay binario little-endian con versión de reglas y
  suma de comprobación. Registra semilla, población inicial, fecha final
  y decretos ordenados. El host de escritorio hace el I/O. Es un formato
  Rust independiente del snapshot TypeScript.

## Orden para acercarse a la paridad

1. Llevar el motor a pasos diarios y semanales, validar la carga de datos
   originales y migrar hogares, cuentas, salarios y raciones individuales.
   Usar escenarios compartidos de TypeScript para fijar resultados.
2. Portar necesidades, selección de verbos y modo Vida. Enlazar comandos,
   acciones y consecuencias con eventos estables y ofrecer el historial en la UI.
3. Completar M5 desde su especificación: concepción, mortalidad por causa,
   genes, enfermedad, medicina y salud pública, herencia y casas. Validar
   las historias de varios siglos del CLI y la viabilidad por semilla.
4. Portar el diorama según el contrato de `ART_BIBLE.md` §21; la escena
   debe leer el estado del simulador. Validar escalar la simulación por
   separado del dibujo y probar las versiones de escritorio y táctil.
5. Crecer hacia carreras, eras, política y descubrimientos conforme al
   plan de expansión. Son fases de diseño y no deben contarse como
   funcionalidad portada.

# Strata · Crónica de la isla

La campaña de Strata se ejecuta en Rust, en escritorio y en navegador con
WebAssembly. El ejecutable nativo incorpora los mapas, los retratos y los
datos del juego. Puedes jugarlo sin conexión.

## Jugar

Abre **Guía de juego** en el menú o **Guía** durante la partida. También puedes
pulsar **G**. La simulación permanece en pausa mientras lees y recupera su
ritmo anterior al cerrar la guía.

- En **Nueva partida**, elige una casilla resaltada y pulsa **Fundar aquí**.
  Los otros pueblos se establecen automáticamente. En Puerto puedes colocar
  un huerto cerca de agua dulce o una pesquería junto a agua con peces. La
  cuadrilla hace una obra a la vez. Puedes volver con **Obras**.
  Alterna entre **Mapa 2D** y **Relieve 3D** durante la planificación para
  revisar la misma casilla antes de confirmar.
- El menú prepara una semilla al azar para la próxima partida. Pulsa **Semilla
  al azar** para obtener otra, o escribe un número (también sirve `0`) para
  reconstruir un mapa. El mundo tiene 128 × 128 hexágonos y puede tener una
  isla dominante, dos islas grandes, una cadena de islas o un archipiélago
  disperso. La vista previa muestra la distribución y el potencial de cada
  casilla al señalarla.
- El clima determina qué biomas predominan. Los ríos y los lagos favorecen el
  cultivo hasta a cuatro casillas de distancia. En ríos, lagos y costas se
  puede pescar. **Abasto** indica el bono de agua dulce y el pescado servido
  a los hogares.
- El tiempo queda en pausa mientras eliges dónde fundar y construir.
  **Empezar partida** pone el reloj a **1 día/s**. Pulsa espacio para pausar,
  cambia el ritmo con **1–4** o avanza un día o un mes manualmente. En avance
  lento, una escasez de tres días puede abrir Abasto una vez por episodio
  en toda la isla, con al menos 28 días entre pausas. En avance rápido, el aviso queda en el mapa. En **Abasto**
  puedes cambiar de pausas a solo avisos.
- Las partidas nuevas abren en el **Mapa 2D**. Las caras iluminadas y las
  cimas indican el relieve calculado con la misma semilla. Las costas, ríos y biomas
  coinciden con el esquema del menú, y el juego los dibuja con las texturas,
  edificios y vegetación originales. Pulsa un pueblo para consultar su panorama, abasto y
  decretos. Puedes acercarte con la rueda, los botones **+ / −** o un gesto
  de pinza. El botón **Relieve 3D** abre otro ángulo del mismo terreno. En
  relieve puedes usar **Girar** y **Territorios**.
- Sigue una figura en el mapa o busca a cualquier habitante en **Padrón**
  (**P**). **Seguidos** (**S**) guarda una lista de personas y **Familia**
  muestra su parentesco directo. Abre **Ver ficha** para conocer su
  hogar, monedas, salud, ánimo, necesidades y actividad.
- En **Crónica**, pulsa **Linaje y estadísticas** o la tecla **F** para ver
  la descendencia, la población por década y las causas de muerte.
- Si fallece la persona que sigues, el reloj se detiene en **Despedida**.
  Desde ahí puedes abrir su acta en **Crónica** o pasar a seguir a uno
  de sus descendientes vivos.
- **Elegir actividad** muestra el efecto y el coste estimado antes de confirmar.
  La confirmación programa una decisión en la próxima jornada semanal
  de esa persona. **Ir a la decisión** avanza a esa jornada y muestra el
  resultado. Las opciones dependen de su edad. **Crónica** (**C**)
  muestra sucesos de la isla y de la vida seguida. En cada ficha de la
  crónica puedes abrir su causa cuando está registrada.
- **Abasto** distingue la falta de grano de la de monedas. Puedes traer grano
  de otro pueblo. Entre islas zarpa un barco con el grano y lo entrega en dos
  o tres días. **Rutas marítimas** muestra los corredores y el número de
  barcos en viaje. Por 1 punto de providencia, puedes repartir grano del
  almacén durante siete días a hogares que no pueden pagar. Avanza un día
  desde el panel para comparar la cobertura. También muestra la cosecha
  perdida por sequía, las personas con hambre grave y las muertes por hambre.
  El panel indica el efecto del terreno sobre la cosecha y el potencial de
  madera, piedra y metal del pueblo.
- **Clima** avisa de sequías naturales hasta dos estaciones antes. Cada
  pueblo tiene un pozo que pierde agua durante la sequía y se recarga con
  las lluvias. Regar consume 20 unidades de agua y mejora la cosecha durante
  siete días.
- En las campañas nuevas, un río en la casilla del pueblo o en un hexágono
  vecino mantiene el riego aunque falten lluvias. Un lago vecino reduce la
  pérdida de cosecha y el consumo de agua del pozo durante la sequía.
- **Debug · F8** abre un inspector de solo lectura. **Pueblo** muestra la
  protección, el clima bruto y efectivo, el pozo y la cosecha. En **Casilla**,
  pulsa un hexágono del mapa 2D para ver sus coordenadas, bioma y recursos.
  En escritorio puedes copiar los datos de la selección como JSON.
- Durante una sequía, sigue a un habitante del pueblo y abre **Clima →
  Trasladar hogar**. Compara destinos con agua, alimento y espacio antes de
  confirmar. El hogar entero se muda con sus monedas. Hay un traslado
  asistido por pueblo de origen cada siete días.
- **Ubicar** centra el mapa sobre la vida seguida. La flecha dorada distingue
  a esa persona. **Islas** vuelve a encuadrar los cinco pueblos del archipiélago.
- **Bendiciones** ofrece cosecha, resguardo y familias. **Sequía** reduce
  la producción. Cada pueblo admite un decreto activo.
- La campaña puntúa cuatro metas al final de cien años. Al menos 500
  habitantes, siete generaciones, un récord de 25 años sin hambruna y
  alcanzar el nivel T3 de salud pública.
- **Guardar** y **Cargar** conservan la campaña, la persona seguida y la
  lista de seguidos. En Windows la partida vive en
  `%LOCALAPPDATA%\Strata Demo\partida.strata`. En la web queda guardada en
  el navegador para el mismo origen.

## Compilar

Desde la raíz del repositorio, con Rust estable y las herramientas de
compilación del sistema:

```sh
cargo run --release --locked -p strata-native
cargo test --workspace --release --locked
```

Desde la parte 7 del paso a Bevy, `cargo strata windows`, `mac` y `web`
empaquetan el juego de Bevy; lo que sigue describe esos comandos.

### Windows

Con Inno Setup y el SDK de Windows instalados:

```powershell
cargo strata windows
```

### macOS

En una Mac con Xcode Command Line Tools:

```sh
cargo strata mac
```

Se genera un DMG para la arquitectura de esa Mac. El empaquetador utiliza
firma ad hoc para pruebas locales y acepta `STRATA_SIGNING_IDENTITY`
para firmar con Developer ID antes de notarizar.

### Navegador

Con el target wasm de Rust:

Desde la parte 7 del paso a Bevy, `cargo strata web` empaqueta el juego
de Bevy (ver `docs/DESARROLLO.md`). Este juego sigue compilando para el
navegador con:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --locked -p strata-native --target wasm32-unknown-unknown
```

## Desarrollo

`packages/sim-rust` contiene el motor de campaña, las tablas y el
replay. `apps/native` contiene la interfaz de Macroquad y sus
adaptadores de guardado. El comando de diagnóstico ejecuta el mismo
motor sin gráficos:

```sh
cargo run --release --locked -p strata-sim --bin strata-report -- --seed 42 --years 100 --houses
```

La [guía de migración](../../docs/RUST_MIGRATION.md) indica qué se validó
contra la referencia TypeScript y dónde difieren las reglas.

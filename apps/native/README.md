# Strata · Crónica de la isla

La campaña de Strata se ejecuta en Rust, en escritorio y en navegador con
WebAssembly. El ejecutable nativo incorpora los mapas, los retratos y los
datos del juego. Puedes jugarlo sin conexión.

## Jugar

Abre **Guía de juego** en el menú o **Guía** durante la partida. También puedes
pulsar **G**. La simulación permanece en pausa mientras lees y recupera su
ritmo anterior al cerrar la guía.

- Inicia una campaña con una semilla y dificultad. Puedes pausar con
  espacio, cambiar la velocidad con **1–3** o avanzar un día o un mes.
- Selecciona un pueblo para ver su panorama, el abasto y los decretos. En
  el mapa ilustrado puedes arrastrar y acercar con la rueda, los botones
  **+ / −** o un gesto de pinza. **Relieve 3D** abre el terreno generado por
  la semilla. Gira con el botón derecho o con **Girar** y cambia la luz,
  los territorios o los interiores desde el mapa.
- Sigue una figura en el mapa o busca a cualquier habitante en **Padrón**
  (**P**). **Seguidos** (**S**) guarda una lista de personas y **Familia**
  muestra su parentesco directo. Abre **Ver ficha** para conocer su
  hogar, monedas, salud, ánimo, necesidades y actividad.
- **Elegir actividad** programa una decisión en la próxima jornada semanal
  de esa persona. Las opciones dependen de su edad. **Crónica** (**C**)
  muestra sucesos de la isla y de la vida seguida. En cada ficha de la
  crónica puedes abrir su causa cuando está registrada.
- **Bendiciones** ofrece cosecha, resguardo y familias. **Retener lluvias**
  reduce la producción. Cada pueblo admite un decreto activo.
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
cargo run --release --locked
cargo test --workspace --release --locked
```

### Windows

Con Inno Setup y el SDK de Windows instalados:

```powershell
powershell -File apps/native/packaging/windows.ps1
```

### macOS

En una Mac con Xcode Command Line Tools:

```sh
bash apps/native/packaging/macos.sh
```

Se genera un DMG para la arquitectura de esa Mac. El script utiliza
firma ad hoc para pruebas locales y acepta `STRATA_SIGNING_IDENTITY`
para firmar con Developer ID antes de notarizar.

### Navegador

Con Node y el target wasm de Rust:

```sh
rustup target add wasm32-unknown-unknown
node apps/native/packaging/web.mjs dist/strata-web
python -m http.server 8080 --directory dist/strata-web
```

Abre `http://localhost:8080`. Sirve el archivo `.wasm` con el MIME
`application/wasm`. El empaquetado copia el runtime de la versión fijada
por Cargo. Node y el servidor se utilizan para preparar y servir los
archivos, respectivamente.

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

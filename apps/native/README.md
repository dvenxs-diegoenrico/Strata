# Strata · Demo nativa

Demo de escritorio en Rust basada en Strata, revisión `27271b3`.
El ejecutable incluye el mapa y los retratos de Strata. Se puede jugar sin
internet y sin instalar Rust, Node o Python.

## Jugar

El menú permite iniciar o cargar una partida. Al empezar hay 1,100 habitantes
en cinco pueblos. Haz clic en un pueblo para consultar su mercado o en una
figura animada para seguir a un habitante concreto. Pausa con espacio,
cambia la velocidad con 1, 2 y 3 o vuelve al menú con Esc.

Los marcadores numerados abren seis lugares con un acercamiento de la zona.
Usa las flechas de la tarjeta para recorrerlos. Los colores de los campos
responden a la temporada y a las sequías. Cada pueblo muestra hasta dos
figuras en la vista general. Al acercarte con la rueda o con **+ / −**
aparecen más vecinos según la población local. Arrastra con el botón
izquierdo para recorrer el mapa. **Isla** encuadra la costa ampliada y los
islotes. Haz clic en el panorama para centrar el pueblo. Se da prioridad al habitante
seguido y su pose responde a la actividad resuelta en el último mes.

**Padrón** (P) abre los registros del pueblo. Cambia a **Toda la isla**
para consultar la población completa, busca por nombre o número, o
filtra por vivos, menores de un año o fallecidos. **Familia** permite
recorrer progenitores, pareja y descendientes directos. **Seguidos** (S)
guarda en una lista a las personas que quieras volver a consultar.
La partida conserva quién tienes marcado y la ficha activa.

- **Bendiciones** abre tres decretos con efectos y animaciones propias.
  Cosecha aumenta la producción un 45 % durante doce meses por un punto.
  Resguardo reduce el riesgo de muerte natural por seis meses y cuesta un
  punto. Familias eleva del 22 % al 34 % la probabilidad de un nacimiento
  elegible durante doce meses y cuesta dos puntos.
- **Retener lluvias** reduce la producción a la mitad durante doce meses y
  concede dos puntos. Cada pueblo admite un decreto activo.
- **Otra persona** cambia a quién sigues. Si esa persona tiene descendientes
  directos vivos, aparece **Seguir a su hijo**.
- **Elegir actividad** aplica una decisión el mes siguiente. Descansar reduce
  el riesgo individual de muerte natural y disminuye el trabajo. Ayudar en
  la cosecha aumenta el trabajo si el habitante está en edad laboral.
- **¿Por qué?** muestra cómo el clima y el decreto afectaron la cosecha,
  cuántas raciones compró el pueblo y qué cotización dejó el mercado.
- **Guardar** escribe una partida local. **Cargar** reconstruye el mismo mes
  y el mismo mundo desde la semilla, sus decretos y las actividades elegidas.
  Conserva la lectura de guardados 0.2.0. En Windows el archivo está en
  `%LOCALAPPDATA%\Strata Demo\partida.strata`.
- Intenta llegar a cien años con al menos 500 habitantes. El récord de años
  sin hambruna y la generación más larga son objetivos adicionales.

## Alcance

`packages/sim-rust` contiene el modelo de simulación; `apps/native` contiene
la interfaz de Macroquad y el empaquetado. El modelo avanza por meses y
simplifica la economía, las decisiones y la demografía del prototipo
TypeScript. Tiene cotizaciones, salarios y ventas agregados por pueblo,
guardado propio y recuperación determinista. Todavía quedan la medicina,
los hogares y el visor 3D original. El generador aleatorio, el hash y el
calendario tienen correspondencia con TypeScript, aunque el guardado
binario pertenece al modelo nativo. Véase `docs/RUST_MIGRATION.md`.

## Compilar

Con Rust estable y las herramientas de compilación del sistema, desde la
raíz del paquete:

```sh
cargo run --release --locked
cargo test --workspace --release --locked
```

En Windows x64 usa la cadena de herramientas de Rust para MSVC y el SDK
de Windows. Con Inno Setup 6.7 disponible, puedes compilar y empaquetar
desde la raíz con:

```powershell
powershell -File apps/native/packaging/windows.ps1
```

En una Mac con Xcode Command Line Tools:

```sh
bash apps/native/packaging/macos.sh
```

El script genera un DMG para la arquitectura de esa Mac. Usa firma ad hoc
para pruebas locales. Para distribuir públicamente, configura una firma
Developer ID con `STRATA_SIGNING_IDENTITY` y notariza el DMG con Apple.

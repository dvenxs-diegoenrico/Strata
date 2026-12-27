# Strata · Crónica de la isla

La campaña de Strata se ejecuta en Rust con Bevy, en 3D, en escritorio y en el navegador (WebGPU). El ejecutable
incorpora el arte y los datos del juego, así que se juega sin conexión.

## Jugar

```sh
cargo strata jugar        # o: cargo run --release --locked
```

- **Menú:** escribe una semilla o pide una al azar, y elige la dificultad. La isla de fondo cambia con la semilla y
  una ficha dice su forma, su clima y lo que da la casilla bajo el cursor.
- **Nueva partida:** elige una de las casillas resaltadas y pulsa **Fundar aquí**. Los otros pueblos se fundan
  solos. Después, en **Obras de Puerto** (**T**), la cuadrilla levanta un huerto cerca de agua dulce o una pesquería
  junto a agua con peces, una obra a la vez.
- **Cámara:** arrastra con el botón izquierdo o usa **Q** y **E** para girar, la rueda para acercar, **WASD** o las
  flechas para mover el foco.
  En una tableta, un dedo pulsa y gira la vista, y dos dedos la acercan o la deslizan.
- **Laboratorio:** en el menú, elige de una a cinco preguntas («¿Y si no hubiera comercio?»). Cada una vive en su isla
  junto a otra con las reglas de siempre. Elige la velocidad, mira todas las islas o un mismo pueblo en las dos, y deja que
  la cámara vaya a las noticias. Al acabar hay tres veredictos con cuánto los explicaría la suerte. En
  cualquiera de esas islas puedes quedarte a vivir.
- **Tiempo:** espacio pausa y **1** a **4** cambian la velocidad. El reloj espera mientras eliges dónde fundar.
- **Paneles:** **V** vida, **B** decretos, **R** abasto, **C** crónica, **H** historias, **F** linaje, **P** censo
  (**S** marca a la persona abierta como seguida), **O** gobierno, **G** guía e **I** inspector. **Esc** cierra el
  panel o, sin panel, abre el menú. Con las obras o el inspector abiertos, un clic en la isla elige la casilla.
- **Abasto:** grano por pueblo, envíos por tierra o en barco, raciones y, en sequía, la mudanza de un hogar a otro
  pueblo con cupo.
- **Vida:** si muere la persona que sigues, el reloj se detiene en la despedida y puedes seguir su linaje. Las cartas
  de decisión pausan el reloj y se pueden dejar para la semana siguiente.
- **Guardar:** **F5** guarda y **F9** carga la campaña, la vida seguida y la lista de seguidos. En escritorio la
  partida vive en la carpeta de datos del usuario, en `Strata Demo/partida.strata`; en la web, en el almacenamiento
  del navegador.

## Empaquetar

```sh
cargo strata web          # versión para navegador en dist/strata-web (necesita wasm-bindgen)
cargo strata servir       # la sirve en http://127.0.0.1:8080
cargo strata windows      # instalador con Inno Setup
cargo strata mac          # DMG en una Mac con Xcode Command Line Tools
```

El empaquetador de macOS firma ad hoc para pruebas locales y acepta `STRATA_SIGNING_IDENTITY` para firmar con
Developer ID antes de notarizar. En Linux, Bevy necesita `libwayland-dev` y `libxkbcommon-dev` para compilar.

## Desarrollo

`packages/sim-rust` contiene el motor de campaña, las tablas y el replay; `packages/panels`, el texto de los
paneles y la partida guardada; `apps/bevy`, la vista. [docs/BEVY_PORT.md](../../docs/BEVY_PORT.md) cuenta cómo se
pasó del juego anterior en macroquad, retirado el 13 de diciembre de 2026. El diagnóstico corre el mismo motor sin
gráficos:

```sh
cargo run --release --locked -p strata-sim --bin strata-report -- --seed 42 --years 100 --houses
```

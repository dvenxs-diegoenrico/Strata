# Repercusiones: cómo reacciona el mundo a cada cosa

Mapa de acoplamientos entre capas (causa → efecto). Una característica nueva no está terminada
hasta que se pregunta: *¿qué más toca esto?* Estado a la capa «secuelas» (versión 28).

## Cadenas ya conectadas

| Causa | Efectos que hoy produce |
|---|---|
| Sequía / clima | cosecha, precio, hambre, migración, descontento, **riesgo de incendio ×3** |
| Hambre | muertes, hurtos, descontento, migración, **contagio más fácil (infección)** |
| Crecida | grano ahogado, limo, **campos y casas** (daños), **resentimiento** |
| Incendio | grano quemado, muertos, **campos y casas**, **resentimiento**, pueblo a salvo 5 años |
| Volcán | grano sepultado, muertos, ceniza → suelo fértil 20 años, **casas y campos**, resentimiento |
| Epidemia | muertos, huérfanos y funerales, **brazos enfermos (cosecha)**, cuarentena (cuesta cosecha), **contagio por barco**, resentimiento |
| Casas destruidas | menos nacimientos, no caben recién llegados, menos almacén, **huida (migración)** hasta reconstruir |
| Resentimiento | **descontento** (50 % al mes), **legitimidad del gobernante**, **hurtos**, huida; se desvanece 40 %/mes |
| Defensa (diques, cortafuegos, evacuar, cuarentena) | menos daño y menos resentimiento, **crédito de legitimidad** |
| Pacto entre pueblos | **socorro de grano** al aliado golpeado, embargo/guerra cortan barcos |
| Barco que llega de un pueblo enfermo | puede **importar el brote** salvo cuarentena en el puerto |
| Reconstrucción | la hacienda paga jornales a los hogares: **dinero circula**, se detiene si no alcanza |

## Huecos conocidos (aún sin conectar)

- Desastre → **rumores y culpables** (chivos expiatorios, presagios) por la red de opiniones.
- Desastre → **grupos de interés** (concejo): quién exige diques, quién se opone al gasto.
- Pérdida de cosecha/casas → **deudas y quiebras** de los hogares.
- Guerra → campos y casas (hoy solo muertos), refugiados y enfermedad de campaña.
- Hambre → **fuerza de trabajo** (hoy el hambre mata pero no resta brazos).
- Epidemia → **médicos y precio de medicina**, puertos que rechazan barcos sospechosos.
- Socorro → **relación diplomática** (gratitud, deuda de favores).
- Reconstrucción → oficios (carpinteros) y materiales; hoy es solo dinero.
- Muerte masiva → herencias en cadena y funerales que arruinan al hogar.

## Resultado explicado a medias (aislado con ablaciones, 8 semillas, 60 años, todas las capas)

Sin la capa: protestas 2 464, motines 742, muertes por hambre 2 323, población 11 302.

1. **Los hurtos nivelan.** Con resentimiento pero sin que el robo enfade a nadie, el efecto neto era
   *menos* descontento (protestas 2 236, motines 545): un hurto pasa monedas del rico al pobre. Quitar
   solo el bonus de hurtos devolvía todo a la línea base (2 589 / 804). Eslabón que faltaba: **el robo
   asusta al pueblo**. Ahora cada hurto del mes suma presión de descontento (`theftWeight`), y con ello
   protestas 2 390 y motines 715, a −3 % y −4 % de la línea base. Test aislado sin desastres.
2. **Socorro y huida no son la causa**: sin diplomacia o sin migración el efecto sigue; apagar la
   huida deja nacimientos 18 223 y población 10 038.
3. **Queda sin explicar**: con la capa, población −11 % (10 030), nacimientos −8 %, muertes por hambre
   −17 %, muertes por epidemia +8 %, emigrantes +21 %. La población baja según la presión de
   descontento añadida (sin ella 11 438, solo resentimiento 10 829, con miedo al robo 10 030), pero
   el código no ata el descontento a los nacimientos; el camino es indirecto y no se ha encontrado.
   Se deja anotado, no se retoca para que cuadre.

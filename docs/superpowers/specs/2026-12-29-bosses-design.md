# Quién lleva un taller, y cómo (diseño)

Aprobado por Diego el 2026-12-29: las familias pueden comprar talleres, y cada jefe lleva el suyo según su manera de ser, que sale de su carácter y de lo que ha vivido. Solo talleres: hay que
volver a preguntar antes de llevar esta manera de ser a otra cosa.

## Por qué
Hoy ningún taller tiene jefe: el pueblo es el dueño, una fórmula pone el precio y la ganancia va al tesoro. Este paso les da dueño y deja sitio para que un taller llegue a ser una empresa
(`2026-12-27-companies-design.md`).

## Formas de hacerlo
1. **El taller es una propiedad más** (`HoldingKind::Workshop`), junto a campos y casas. Comprar, vender, heredar, el impuesto, la riqueza y las cartas de ofertas ya existen. **Elegida.**
2. Un dueño anotado solo en el taller: menos código al principio, pero repite la herencia, la venta y las cartas.
3. Talleres siempre del pueblo, con jefe: no hay nada que tener ni que dejar a los hijos.

## Cómo funciona
- **Dueño.** El pueblo abre los primeros, como ahora, y los pone a la venta. Quien tiene de sobra compra uno; si es posible, quien trabaja en él. Lo que gana va a sus dueños por partes, y lo que falta lo ponen ellos.
- **Quién manda.** El dueño, si vive en el pueblo, es adulto y está sano. Si no, el encargado: quien mejor conoce el oficio entre los que trabajan allí, y antes que nadie alguien de la casa. En los del
  pueblo manda siempre el encargado. Cuando el dueño enferma o muere, el taller sigue abierto y la crónica lo dice.
- **Su manera** (dureza, 0 a 100) es la codicia que ya usan los alquileres y el crédito, más lo que ha vivido en talleres:

| | duro | en medio | bueno |
|---|---|---|---|
| Sueldo | por debajo del habitual | el habitual | por encima |
| Precio (sobre los sueldos habituales) | más caro | el de siempre | más barato |
| A quién toma | a quien menos cobra | a quien más sabe | a quien más sabe, y si saben parecido, a quien lo necesita |
| Quien falta por enfermedad o duelo | no cobra esos días y, si son muchos, otro ocupa su sitio | se le guarda el sitio, a media paga | se le guarda el sitio y cobra entero |
| Un mes malo | despide | aguanta | pone de lo suyo |

- **Lo que queda.** Quien trabaja piensa mejor o peor del jefe cada mes, por cómo le trata. Con muy mala opinión se va, y no vuelve con él. Haber trabajado para alguien duro o bueno cambia cómo
  se lleva luego un taller propio; cerrar uno endurece, y años buenos ablandan. Se va borrando.
- **Aprendices.** Un joven de 14 a 17 años aprende con un maestro con nombre. Al hacerse mayor tiene sitio allí antes que otros, y hereda el
  taller si su dueño muere sin familia. Si acaba mal con quien le enseñó y tiene horno en casa, hornea para la calle y le quita clientes: es su rival, y la crónica lo dice.
- **El jugador** decide en cartas cuando manda: qué hacer con quien falta, qué hacer en un mes malo y a quién toma. Lo que se puede dejar al carácter se deja como en las demás.

## Lo que no entra
Horarios, puestos del mercado, clientes fijos, varios talleres del mismo tipo en un pueblo, sociedades.

## Reglas
Opción `bosses`, segunda palabra de banderas (18 y 19 se han dejado a `survival` y `refuge`), con sus datos en `data/world/bosses.json`. Pide `goods` y `holdings`. Sin dados. No crea ni destruye moneda.
Cada partida guardada conserva sus reglas. Encendida en el juego y en `all` cuando esté medida.

## Qué se mide
24 islas de 50 años con la regla y sin ella: cuántos talleres pasan a familias y cuántas generaciones los conservan, sueldos y precios por manera de ser, cierres, hambre, motines, reparto de la riqueza.

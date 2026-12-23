---
name: Cobro Claro
description: El mes es una línea y cada cobro, una estación.
colors:
  fondo: '#f7f9f9'
  tinta: '#16242b'
  suave: '#4d5f68'
  raya: '#d5dddf'
  linea: '#de5f0b'
  panel: '#f2822e'
  sobre-panel: '#1d1206'
  boton: '#1d1206'
  sobre-boton: '#ffffff'
  foco: '#0b5c86'
  fondo-oscuro: '#10191e'
  tinta-oscuro: '#e8eef0'
  suave-oscuro: '#a4b5bc'
  raya-oscuro: '#2b3a42'
  linea-oscuro: '#f28a3c'
  panel-oscuro: '#43230d'
  sobre-panel-oscuro: '#ffe6d3'
  boton-oscuro: '#ffe6d3'
  sobre-boton-oscuro: '#43230d'
  foco-oscuro: '#8fd0f5'
typography:
  titular:
    fontFamily: 'Overpass, sans-serif'
    fontSize: '2.125rem'
    fontWeight: 800
    lineHeight: 1.08
    letterSpacing: '-0.02em'
  dia:
    fontFamily: 'Overpass, sans-serif'
    fontSize: '1.375rem'
    fontWeight: 800
    lineHeight: 1
  monto:
    fontFamily: 'Overpass, sans-serif'
    fontSize: '1.125rem'
    fontWeight: 700
    fontFeature: 'tnum'
  nombre:
    fontFamily: 'Overpass, sans-serif'
    fontSize: '1rem'
    fontWeight: 600
    lineHeight: 1.4
  apoyo:
    fontFamily: 'Overpass, sans-serif'
    fontSize: '0.9375rem'
    fontWeight: 400
    lineHeight: 1.4
  menor:
    fontFamily: 'Overpass, sans-serif'
    fontSize: '0.875rem'
    fontWeight: 400
  pantalla:
    fontFamily: 'Overpass, sans-serif'
    fontSize: '1.75rem'
    fontWeight: 800
    lineHeight: 1.15
  seccion:
    fontFamily: 'Overpass, sans-serif'
    fontSize: '1.25rem'
    fontWeight: 800
    lineHeight: 1.25
rounded:
  marca: '0.125rem'
  boton: '1.5rem'
  estacion: '50%'
spacing:
  '1': '0.25rem'
  '2': '0.5rem'
  '3': '0.75rem'
  '4': '1rem'
  '5': '1.5rem'
  '6': '2rem'
  '7': '3rem'
components:
  boton:
    backgroundColor: '{colors.boton}'
    textColor: '{colors.sobre-boton}'
    rounded: '{rounded.boton}'
    padding: '0 1.25rem'
    height: '3rem'
  panel:
    backgroundColor: '{colors.panel}'
    textColor: '{colors.sobre-panel}'
    padding: '0.5rem 1rem 1.5rem'
---

# Sistema de diseño: Cobro Claro

Los valores viven en `apps/web/src/estilos/tokens.css`. La pantalla de referencia es
`design/propuestas/1-linea.html`. Si algo no coincide, mandan los tokens.

## Overview

**Idea central: «La línea».** El mes se lee como una línea de transporte. Hoy es el punto de
partida, cada cobro es una estación, cada día sin cobros deja una marca y la última parada es el
total. La distancia entre dos cobros se ve antes de leer la fecha.

La pantalla empieza con una frase que responde qué, cuándo y cuánto: «Mañana te cobran $ 42.153».
La línea sale de ese panel y ordena todo lo demás. Es una señal de orientación: directa, legible
de lejos y sin dramatismo.

**Rasgos principales:**

- Un solo color fuerte, el naranja, y un solo recorrido vertical.
- Fechas a la izquierda, montos a la derecha y nada que compita con ellos.
- Superficies planas, separadas por espacio y líneas finas.

## Colors

Neutros fríos con un naranja de señalización. El tema sigue al del sistema.

| Token                 | Claro     | Oscuro    | Uso                                 |
| --------------------- | --------- | --------- | ----------------------------------- |
| `--color-fondo`       | `#f7f9f9` | `#10191e` | Fondo de la página                  |
| `--color-tinta`       | `#16242b` | `#e8eef0` | Texto, montos y borde de estaciones |
| `--color-suave`       | `#4d5f68` | `#a4b5bc` | Texto de apoyo                      |
| `--color-raya`        | `#d5dddf` | `#2b3a42` | Separadores                         |
| `--color-linea`       | `#de5f0b` | `#f28a3c` | La línea y la sección actual        |
| `--color-panel`       | `#f2822e` | `#43230d` | Panel del próximo cobro             |
| `--color-sobre-panel` | `#1d1206` | `#ffe6d3` | Texto sobre el panel                |
| `--color-boton`       | `#1d1206` | `#ffe6d3` | Fondo del botón principal           |
| `--color-sobre-boton` | `#ffffff` | `#43230d` | Texto del botón principal           |
| `--color-foco`        | `#0b5c86` | `#8fd0f5` | Contorno de foco                    |

La selección de texto invierte tinta y fondo con `--color-seleccion` y
`--color-sobre-seleccion`.

**Regla del naranja.** El naranja marca el recorrido y el próximo cobro. No se usa para texto
sobre el fondo: en claro solo alcanza 3,5:1, suficiente para una forma, no para leer.

**Regla de la segunda señal.** Todo estado lleva texto y, además, icono o forma. El color nunca
va solo.

Contraste mínimo: 4,5:1 en texto y 3:1 en formas con significado.

## Typography

Una sola familia: **Overpass**, inspirada en la señalización vial, con licencia SIL OFL. El
archivo y su licencia están en `apps/web/src/estilos/fuentes`. Incluye tildes, eñe, diéresis y
los signos de apertura.

| Papel            | Token              | Teléfono    | Desde 60rem | Peso |
| ---------------- | ------------------ | ----------- | ----------- | ---- |
| Titular          | `--texto-titular`  | `2.125rem`  | `2.75rem`   | 800  |
| Pantalla         | `--texto-pantalla` | `1.75rem`   | `2.25rem`   | 800  |
| Sección          | `--texto-seccion`  | `1.25rem`   | igual       | 800  |
| Día              | `--texto-dia`      | `1.375rem`  | igual       | 800  |
| Total del mes    | `--texto-total`    | `1.25rem`   | igual       | 800  |
| Monto            | `--texto-monto`    | `1.125rem`  | `1.25rem`   | 700  |
| Marca            | `--texto-marca`    | `1.125rem`  | igual       | 800  |
| Explicación      | `--texto-explica`  | `1.0625rem` | igual       | 400  |
| Nombre           | `--texto-nombre`   | `1rem`      | `1.1875rem` | 600  |
| Precio y avisos  | `--texto-apoyo`    | `0.9375rem` | igual       | 400  |
| Día de la semana | `--texto-menor`    | `0.875rem`  | igual       | 400  |
| Navegación       | `--texto-nav`      | `0.75rem`   | `1rem`      | 400  |

Los avisos usan el tamaño de apoyo con peso 600.

**Regla de las cifras.** Todos los números usan `font-variant-numeric: tabular-nums`. Los montos
se alinean a la derecha y nunca se parten en dos líneas.

## Layout

- **Teléfono:** una columna con margen de 1rem. La navegación queda fija abajo.
- **Desde 60rem:** panel fijo de 24rem a la izquierda y la línea a la derecha, con 56rem de ancho
  máximo. El precio original pasa a su propia columna, junto al costo real.
- **Columnas de la línea:** fecha (2.25rem), estación (1.5rem) y contenido.
- **Escala de espacio:** 0.25, 0.5, 0.75, 1, 1.5, 2 y 3rem, de `--espacio-1` a `--espacio-7`.

**Regla del espacio.** Márgenes, separaciones y rellenos usan `--espacio-1` a `--espacio-7`; no se escriben
valores a mano. Bajo el título de una sección, el contenido empieza a `--espacio-2`: la primera fila de una
lista no suma relleno arriba.

**Regla del tiempo.** Cada día sin cobros ocupa 1rem de línea y termina con un corte. Los huecos
no se recortan ni se igualan.

Todo lo que se toca mide al menos 44 px (`--alto-tactil`). Un enlace dentro de una frase lleva la clase
`en-linea`, que agranda la zona sin separar las líneas.

## Elevation & Depth

No hay sombras ni capas. La profundidad la dan el panel de color y las líneas de 1 px. La barra
inferior se separa del contenido con una de esas líneas.

## Shapes

Cada forma significa algo, por eso los radios son distintos:

- **Círculo:** un cobro normal.
- **Rombo:** el fin de una prueba gratis.
- **Barra:** hoy.
- **Cuadrado lleno:** el fin de mes.
- **Botón:** extremos redondos de 1.5rem.

Las filas y el panel tienen esquinas rectas. Las estaciones llevan un borde de 0.25rem.

## Components

- **Panel del próximo cobro.** Frase con fecha y monto, una explicación breve y una sola acción.
- **Botón principal.** 3rem de alto, texto con peso 600. Uno por pantalla.
- **Acción simple.** Icono y texto, sin fondo ni borde, como «Agregar».
- **Fila de cobro.** Nombre y costo real en la primera línea; precio original y «Desglose» en la
  segunda. Toda la fila abre el desglose.
- **Desglose.** Precio convertido, impuestos, comisión y costo real. Solo el último va en negrita.
- **Aviso.** Icono y texto con peso 600 dentro de la fila, como «Subió de MXN 169 a MXN 199».
- **Última parada.** Fin de mes y suma de los cobros.
- **Navegación.** Cuatro secciones. La actual lleva más peso y una barra naranja en el teléfono, o
  un subrayado en escritorio.
- **Iconos.** Trazo de 2 px con extremos redondos, en el color del texto. Siempre acompañan a una
  palabra.

**Foco.** Contorno de 3 px separado 2 px. Dentro del panel usa `--color-sobre-panel`.

**Movimiento.** Solo gira la flecha del desglose, en 180 ms. Con menos movimiento, la duración es
cero.

**Pantallas sin panel.** En el teléfono, el panel naranja solo aparece en Cobros. Las demás
empiezan con su título. En escritorio, el panel con el próximo cobro acompaña siempre.

**Campos.** Etiqueta arriba, 3rem de alto, borde de 1 px en `--color-suave` y radio de 0.125rem.
Con error, el borde pasa a 2 px en `--color-tinta` y debajo van icono y texto. No hay rojo.

**Diálogos.** Solo para confirmar o para una pregunta que cambia el resultado. Borde de 2 px, sin
sombra, sobre `--color-velo`.

**Franjas de aviso.** Van arriba del contenido, con icono, texto y una acción. Los mensajes de
éxito se retiran solos a los seis segundos.

**Varios cobros el mismo día.** Comparten una estación y una fecha; cada uno conserva su fila. Si hay cobros
hoy, el número del día sale una sola vez, junto a la barra.

**Barras de gasto.** Todas miden lo mismo y se llenan en `--color-tinta`, con el porcentaje escrito.

**Estados.** Vacío: qué verás aquí y una acción. Cargando: una frase. Error: qué pasó y qué hacer.
Mientras guarda, el botón se atenúa y lo dice.

## Tono de los textos

- Español neutro, de tú, con frases cortas y mayúscula solo al inicio.
- Primero el hecho, después qué se puede hacer: «Tu prueba gratis termina mañana: si no quieres
  seguir, cancela hoy».
- Sin alarma, sin culpa y sin signos de exclamación en los avisos de cobro.
- Los botones dicen qué hacen: «Ver cómo cancelar», no «Aceptar».
- Si falta un dato, se dice. Nunca se escribe cero en su lugar.
- En el titular, «te cobran» no se separa: si no cabe, el monto baja a su propia línea.
- El importe lleva el signo y un espacio que no se parte: «$ 1.250.000». Las otras monedas usan su
  código: «USD 8,99».
- La tasa se muestra con su fecha y su fuente.

## Do's and Don'ts

### Do:

- **Do** mostrar la fecha y el costo real juntos en cada cobro.
- **Do** separar las filas con espacio y una línea de 1 px.
- **Do** usar los tokens; un valor nuevo se agrega primero a `tokens.css`.
- **Do** revisar cada pantalla a 360 px y 1280 px, en claro y en oscuro.

### Don't:

- **Don't** poner una caja por fila ni tarjetas dentro de tarjetas.
- **Don't** usar degradados, brillos, vidrio esmerilado ni sombras.
- **Don't** agregar un segundo color fuerte ni escribir texto naranja sobre el fondo.
- **Don't** usar morado con azul, ni fondo crema con serif y terracota.
- **Don't** abrir con una fila de cajas de números grandes.
- **Don't** poner etiquetas pequeñas en mayúsculas sobre las secciones ni centrar todo.
- **Don't** usar emojis como iconos ni iconos dentro de cuadrados redondeados.
- **Don't** dar el mismo radio a todos los elementos ni cambiar el significado de una estación.
- **Don't** abreviar un monto en la lista.
- **Don't** animar la entrada de la página.

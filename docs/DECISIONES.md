# Decisiones técnicas

## Workspace de Cargo y de npm en la raíz

Un solo `Cargo.lock` y un solo `package-lock.json`, y todos los comandos se lanzan desde
la raíz. La futura app de Android podrá usar el mismo motor.

## wasm-bindgen-cli directo, con destino `web`

Genera un módulo ES que Vite entiende sin complementos. La librería y la herramienta
deben tener la misma versión, por eso está fijada en `=0.2.130`.

## Rust 1.100.1 fijado en `rust-toolchain.toml`

Todos compilan con el mismo compilador y rustup instala solo clippy, rustfmt y el destino
`wasm32-unknown-unknown`.

## TypeScript 6 y no 7

`svelte-check` 4.8.2 marca como experimental su soporte de TypeScript 7. Revisar cuando
sea estable.

## Vitest con jsdom para la prueba de punta a punta

Carga el `.wasm` real, monta `App.svelte` y comprueba el texto en el DOM, sin necesitar un
navegador instalado.

## Prettier y `.gitattributes`

Prettier revisa el formato de TypeScript y Svelte. Los finales de línea se fijan en LF para
que `core.autocrlf` en Windows no haga fallar la revisión.

## El título de la página sale de `textos.ts`

Un complemento pequeño de Vite lo inserta en `index.html`, así los textos de la interfaz
siguen en un solo archivo.

## El texto de prueba vive en el motor

Es la excepción temporal a la regla de textos, solo para probar WebAssembly. El motor ya
devuelve datos; `saludo` se elimina cuando se cambie la interfaz.

## `jiff` para las fechas

Solo usa fechas civiles, sin zonas horarias ni reloj. `Fecha` lo envuelve y viaja como
texto `AAAA-MM-DD`.

## `tsify` con `Ts<T>` y característica `typescript` en el motor

Los tipos de TypeScript salen de las mismas estructuras de Rust. Sin la característica, el
motor no depende de `wasm-bindgen`.

## Importes como `bigint`

Un `number` pierde precisión por encima de 2^53 y es coma flotante.

## Monedas declaradas en una macro

Agregar una moneda es una línea en `moneda.rs`; la web obtiene los decimales con `monedas()`.

## Los rangos incluyen ambos extremos

Próximo cobro, cobros entre fechas y pruebas que terminan cuentan también el día de partida.

## Un aviso sigue pendiente hasta el día del cobro

Desde `cobro - anticipación` hasta el cobro, así no se pierde si la app estuvo cerrada. Con
7 y 1, el día anterior hay dos. El identificador es `id|fecha|días`.

## Anticipación máxima de 365 días

Evita que un valor absurdo genere millones de avisos con ciclos cortos.

## Prorrateo con el mes gregoriano medio

Un mes son 146097/4800 días (30,44). Se redondea cada suscripción, la mitad hacia arriba, y
luego se suma, para que las partes coincidan con el total.

## El prorrateo cuenta lo que ya empezó a cobrarse

Entran las suscripciones activas cuyo primer cobro es de ese mes o anterior; una prueba que
termina después no suma.

## Redondeo del costo real

Se calcula con fracciones exactas y cada línea se redondea una sola vez a la unidad mínima,
la mitad hacia arriba. El total es la suma de las líneas ya redondeadas.

## `rust_decimal` para entrar y `num-rational` para calcular

Tasas y porcentajes viajan como texto y se leen como decimal exacto. Dividir entre una tasa
no siempre cabe en decimales, por eso el cálculo intermedio usa fracciones.

## Qué significa cada base de cálculo

`precio_base` es el precio convertido sin impuestos. `precio_con_impuestos` suma, para un
impuesto, los que van sobre el precio base; para una comisión, todos los impuestos.

## Los impuestos ya incluidos se separan, no se suman

Si el precio o la tasa ya traen un cargo, se descuenta para hallar el precio base y se
muestra en su línea. Los céntimos sobrantes quedan en el precio, así el total no cambia.

## La tasa indica qué cargos incluye y con qué porcentaje

El dólar tarjeta de DolarApi trae el 30 % de percepción, pero no el IVA. Por eso no basta
con un sí o no: el IVA se suma y la percepción no se repite. Da igual que usar el oficial.

## Un porcentaje sin verificar detiene el cálculo

El motor devuelve `porcentaje_ausente` en vez de suponer cero. La persona puede escribirlo.

## Tasa vieja a partir de cuatro días

Tres días cubren un fin de semana, cuando las tasas oficiales no cambian.

## DolarApi como fuente automática

Permite llamadas desde el navegador y cubre ocho de los diez países. Recomienda una consulta
cada tres horas por serie, y ese es el mínimo entre consultas. Se usa el precio de venta.

## TRM para Colombia

DolarApi también publica un dólar de mercado, pero llevaba doce días sin actualizarse el 22
de diciembre de 2026. La TRM es la oficial y estaba al día.

## Números de DolarApi leídos como texto

Se toma el texto original del JSON, sin pasar por coma flotante. En navegadores que no lo
permiten se usa el texto del número, exacto hasta 15 dígitos.

## Cargos opcionales en los perfiles

El ISD de Ecuador solo se cobra al superar un monto anual exento. Empieza apagado para no
inflar el costo de la mayoría.

## `ajv` para validar `datos/paises.json`

El esquema es un archivo JSON Schema estándar y solo se usa en las pruebas, así que no pesa
en la web.

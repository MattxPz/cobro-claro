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

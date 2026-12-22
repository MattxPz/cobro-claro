# Estado

## Hecho

- Workspace con `crates/motor`, `crates/motor-wasm` y `apps/web`.
- Motor de cobros: modelo, monedas, fechas de cobro, pruebas gratis, avisos y totales del
  mes, con pruebas de casos difíciles y de propiedades.
- Las funciones del motor están expuestas en WebAssembly con tipos de TypeScript generados.
- Comandos `dev`, `build`, `test` y `check` en la raíz.
- README provisional, licencia MIT y archivos de configuración.

## Falta

- Guardar las suscripciones y diseñar la interfaz. La web aún solo muestra `saludo`.
- Conversión a la moneda local (tasas de cambio).
- Mostrar o enviar los avisos y recordar cuáles ya se vieron.
- App de Android.

## Para la próxima sesión

- `saludo` es temporal: elimínalo junto con `App.svelte` actual al hacer la interfaz.
- En TypeScript los importes son `bigint` y las fechas, cadenas `AAAA-MM-DD`.
- Los errores del motor se lanzan como objetos `ErrorMotor`; la interfaz pone el texto.
- Cambiar código Rust no recarga la web sola: ejecuta `npm run wasm`.
- Si se actualiza `wasm-bindgen`, hay que reinstalar `wasm-bindgen-cli` con esa versión.
- En Windows, si no se encuentra `cargo`, abre una terminal nueva para que tome el `PATH`.

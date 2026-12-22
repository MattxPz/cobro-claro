# Estado

## Hecho

- Workspace con `crates/motor`, `crates/motor-wasm` y `apps/web`.
- Prueba de punta a punta: la web muestra el texto de `motor::saludo` vía WebAssembly.
- Comandos `dev`, `build`, `test` y `check` en la raíz.
- README provisional, licencia MIT y archivos de configuración.

## Falta

- Modelo del dominio en el motor: suscripciones, cobros, fechas y monedas.
- Conversión a la moneda local, avisos antes de cada cobro y diseño de la interfaz.
- App de Android.

## Para la próxima sesión

- `saludo` es temporal (ver `docs/DECISIONES.md`).
- Cambiar código Rust no recarga la web sola: ejecuta `npm run wasm`.
- Si se actualiza `wasm-bindgen`, hay que reinstalar `wasm-bindgen-cli` con esa versión.
- El repositorio aún no tiene commits y la rama local se llama `master`.

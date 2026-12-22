# Estado

## Hecho

- Workspace con `crates/motor`, `crates/motor-wasm` y `apps/web`.
- Motor de cobros: modelo, monedas, fechas de cobro, pruebas gratis, avisos y totales del
  mes, con pruebas de casos difíciles y de propiedades.
- `costo_real` en el motor: conversión pasando por el dólar, impuestos, comisión de la
  tarjeta y desglose completo. `antiguedad_tasa` dice cuántos días tiene una tasa.
- Tasas en `apps/web/src/tasas`: DolarApi, tasa manual, elección entre varias tasas y
  última tasa guardada en `localStorage`. Se usa con `crearServicioTasas`.
- Perfiles de diez países en `datos/paises.json`, con esquema en `paises.schema.json`.
  `cargosDe` en `apps/web/src/paises.ts` aplica los cambios de la persona.
- Las funciones del motor están expuestas en WebAssembly con tipos de TypeScript generados.
- Comandos `dev`, `build`, `test` y `check` en la raíz.
- README provisional, licencia MIT y archivos de configuración.

## Falta

- Guardar las suscripciones y diseñar la interfaz. La web aún solo muestra `saludo`.
- Conectar tasas, perfiles y `costo_real` a la interfaz, y guardar los porcentajes
  editados.
- Confirmar en fuente oficial el IVA a servicios digitales de Bolivia y Venezuela. Están en
  `sin_verificar` y el motor devuelve `porcentaje_ausente` hasta que la persona lo escriba.
- Mostrar o enviar los avisos y recordar cuáles ya se vieron.
- App de Android.

## Para la próxima sesión

- `saludo` es temporal: elimínalo junto con `App.svelte` actual al hacer la interfaz.
- Ecuador usa el dólar y Perú no está en DolarApi: Perú solo funciona con tasa manual.
- DolarApi pide citar el servicio: la interfaz debe mostrar `fuente` junto a la tasa.
- El 22 de diciembre de 2026 DolarApi fechaba el dólar de Brasil el 1 de diciembre aunque su
  valor cambiaba ese día. La app lo mostrará como tasa vieja; se respeta la fecha recibida.
- Venezuela aprobó en primera discusión (9 de diciembre de 2026) una reforma del IVA que
  grava los servicios digitales. Revisar si ya salió en Gaceta Oficial.
- El 16 % de México sale de una compilación del SAT de 2021; falta contrastarlo con el texto
  vigente de la Cámara de Diputados, que no respondió.
- Los porcentajes cambian: revisa `fecha_verificacion` antes de publicar.
- En TypeScript los importes son `bigint` y las fechas, cadenas `AAAA-MM-DD`.
- Los errores del motor se lanzan como objetos `ErrorMotor`; la interfaz pone el texto.
- Cambiar código Rust no recarga la web sola: ejecuta `npm run wasm`.
- Si se actualiza `wasm-bindgen`, hay que reinstalar `wasm-bindgen-cli` con esa versión.
- En Windows, si no se encuentra `cargo`, abre una terminal nueva para que tome el `PATH`.

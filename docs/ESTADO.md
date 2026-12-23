# Estado

## Hecho

- Workspace con `crates/motor`, `crates/motor-wasm` y `apps/web`.
- Motor de cobros: modelo, monedas, fechas de cobro, pruebas gratis, avisos y totales del
  mes, con pruebas de casos difíciles y de propiedades.
- `costo_real` en el motor: conversión pasando por el dólar, impuestos, comisión de la
  tarjeta y desglose completo. `antiguedad_tasa` dice cuántos días tiene una tasa.
- Historial de precios en `historial.rs`: corregir un precio, registrar un cambio, guardar las
  tasas de un cobro pasado, variación desde el precio anterior y en 12 meses, y desglose del
  aumento entre servicio y tipo de cambio.
- Cuentas compartidas en `compartido.rs`: repartos con fecha, división del costo real, pagos
  parciales, pagos pendientes y saldos por persona y moneda.
- `mensajeParaPedirPago` en `apps/web/src/mensajes.ts` arma el texto para pedir un pago. No
  envía nada.
- Tasas en `apps/web/src/tasas`: DolarApi, tasa manual, elección entre varias tasas y
  última tasa guardada en `localStorage`. Se usa con `crearServicioTasas`.
- Perfiles de diez países en `datos/paises.json`, con esquema en `paises.schema.json`.
  `cargosDe` en `apps/web/src/paises.ts` aplica los cambios de la persona.
- Las funciones del motor están expuestas en WebAssembly con tipos de TypeScript generados.
- Identidad visual «La línea»: `PRODUCT.md`, `DESIGN.md`, tokens y tipografía Overpass en
  `apps/web/src/estilos`. La pantalla de referencia es `design/propuestas/1-linea.html`.
- Comandos `dev`, `build`, `test` y `check` en la raíz.
- README provisional, licencia MIT y archivos de configuración.

## Falta

- Guardar las suscripciones y construir la interfaz con `DESIGN.md`. La web aún solo muestra
  `saludo` y todavía no importa `tokens.css`.
- Diseñar lo que `DESIGN.md` marca sin definir: formularios, errores, carga, listas vacías,
  varios cobros el mismo día y meses con muchos cobros.
- Conectar tasas, perfiles y `costo_real` a la interfaz, y guardar los porcentajes
  editados.
- Confirmar en fuente oficial el IVA a servicios digitales de Bolivia y Venezuela. Están en
  `sin_verificar` y el motor devuelve `porcentaje_ausente` hasta que la persona lo escriba.
- Guardar cada `CobroCompartido` y diseñar las pantallas de historial y cuentas compartidas.
- Mostrar o enviar los avisos y recordar cuáles ya se vieron.
- App de Android.

## Para la próxima sesión

- La propuesta lee `tokens.css`: un cambio en los tokens también la cambia. Sus servicios,
  precios y tasas son inventados.
- `Suscripcion` ya no tiene `precio` ni `moneda`: usa `precios`, ordenados por fecha. El
  primero debe regir desde el primer cobro o antes.
- Para dividir un cobro: calcula `costo_real` con el `monto`, la `moneda` y las `tasas` del
  `Cobro`, y pasa el resultado a `dividir_cobro`. Guarda lo que devuelve: es el registro de la
  deuda y no se debe volver a calcular.
- Las funciones que editan devuelven una copia nueva; la web debe guardarla.
- Quien sale de una cuenta se quita del reparto nuevo, pero sigue en `participantes` para
  conservar su nombre en los cobros anteriores.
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

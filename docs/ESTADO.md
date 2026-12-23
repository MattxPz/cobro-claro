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
- Pantallas en `apps/web/src/pantallas`: primer uso, próximos cobros, agregar y editar, detalle,
  compartir, gastos, compartidas y ajustes. El estado vive en `estado.svelte.ts`.
- `panorama.rs` y `entrada.rs` en el motor: agenda por mes con días vacíos, próximo día de cobro,
  gastos por categoría en la moneda propia, tasas de cobros recientes, división de lo pendiente y
  lectura de montos escritos.
- Calendarios en `calendario.rs`: el mismo día cada mes, cada 30 días u otro ciclo deducido de dos
  fechas. «Me cobraron otro día» ajusta el último cobro sin tocar los anteriores.
- Datos en IndexedDB detrás de la interfaz `Almacen`, con versión, migraciones y copia en JSON.
- Sugerencias de servicios con categoría en `datos/servicios.json`, sin logotipos ni precios.
- Pruebas en navegador real con Playwright en `apps/web/e2e`.
- Comandos `dev`, `build`, `test` y `check` en la raíz.
- README provisional, licencia MIT y archivos de configuración.

## Falta

- Abrir la app sin internet: los datos están en el dispositivo, pero falta un service worker para
  que la página cargue sin conexión.
- Mostrar o enviar los avisos y recordar cuáles ya se vieron.
- Corregir un precio antiguo del historial: hoy solo se corrige el vigente.
- Escribir a mano la tasa de un cobro pasado.
- Deshacer un pago marcado por error y cambiar el nombre de una persona.
- Confirmar en fuente oficial el IVA a servicios digitales de Bolivia y Venezuela. Mientras tanto,
  el costo se muestra sin ese impuesto y con un aviso.
- Probar con personas, con TalkBack y en un teléfono real de gama media.
- App de Android.

## Para la próxima sesión

- El ciclo vigente es el del último elemento de `calendarios`, o `ciclo` si no hay ninguno. En la
  web se lee con `cicloDe`.
- Cambiar solo el ciclo cuenta desde el último cobro. Cambiar la fecha del primer cobro reinicia el
  calendario completo y puede volver a generar deudas compartidas en las fechas nuevas.
- `prepago` en `datos/servicios.json` solo muestra una nota; no decide el ciclo.
- La interfaz no calcula: si necesita una fecha o un monto nuevo, se agrega al motor.
- Todo se guarda como un solo documento. Al cambiar su forma, sube `VERSION` en
  `datos/formato.ts`, agrega la migración y una prueba.
- La tasa de un cobro se guarda sola si la app se abre ese día o hasta tres días después. Sin dos
  cobros con tasa no hay desglose del aumento.
- Los cobros compartidos se generan al abrir la app. Si el cobro es antiguo, usan la tasa actual.
- La pantalla de referencia `design/propuestas/1-linea.html` lee `tokens.css`.
- `npm run test` necesita el navegador de Playwright: `npx playwright install chromium`.
- `Suscripcion` ya no tiene `precio` ni `moneda`: usa `precios`, ordenados por fecha. El
  primero debe regir desde el primer cobro o antes.
- Para dividir un cobro: calcula `costo_real` con el `monto`, la `moneda` y las `tasas` del
  `Cobro`, y pasa el resultado a `dividir_cobro`. Guarda lo que devuelve: es el registro de la
  deuda y no se debe volver a calcular.
- Las funciones que editan devuelven una copia nueva; la web debe guardarla.
- Quien sale de una cuenta se quita del reparto nuevo, pero sigue en `participantes` para
  conservar su nombre en los cobros anteriores.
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

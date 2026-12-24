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
  última tasa guardada con los demás datos. Se usa con `crearServicioTasas`.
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
- Pausas con fecha en `pausas.rs`: los cobros de una pausa no se cuentan ni crean deudas. Al reactivar se
  elige el mismo día de siempre u otro.
- `correccion.rs` mueve deudas y tasas guardadas cuando se corrige el primer cobro.
- Datos en IndexedDB detrás de la interfaz `Almacen`, con versión, migraciones y copia en JSON.
- Sugerencias de servicios con categoría en `datos/servicios.json`, sin logotipos ni precios.
- Pruebas en navegador real con Playwright en `apps/web/e2e`.
- Web instalable y útil sin internet: manifiesto, iconos en `apps/web/public/iconos`, service worker
  en `apps/web/sw.js` y aviso de versión nueva. `apps/web/instalable.ts` los genera al compilar.
- Política de contenido estricta. Solo permite conectarse a los ocho orígenes de DolarApi de
  `src/tasas/origenes.ts`.
- Avisos por calendario en `#/calendario`: archivo `.ics` con los cobros de 12 meses, costo estimado y
  alarma. El formato está en `icalendar.ts` y las fechas salen de `cobros_para_calendario`.
- GitHub Actions: `revision.yml` revisa cada pull request y `web.yml` revisa y publica `main`.
- App de Android con Tauri 2 en `apps/android`, sobre la misma web y el mismo motor. GitHub ya compila y
  firma el APK. El primero se cerraba al abrir en un Samsung S26 Ultra porque `tauri.conf.json` configuraba el
  plugin de avisos. El 24 de diciembre de 2026 se quitó esa configuración. En un emulador con Android 16, una
  copia del APK sin ella abrió y mostró un aviso de prueba. **Falta compilar el APK corregido y probarlo en el
  teléfono.**
- Avisos del teléfono en `#/avisos`: días, hora, suscripciones, monto oculto y prueba. El motor da
  los avisos de 60 días con `avisos_programados`; `avisos.ts` redacta y `android.ts` programa.
- `android.yml` genera a mano el APK firmado para arm64. Antes, `firma.mjs` comprueba la clave. `ajustar.mjs` adapta el proyecto nativo y
  `comprobar.mjs` revisa identificador, permisos, arquitectura y firma.
- Avisos por correo opcionales: Worker en `crates/correo` con D1 y tarea cada 15 minutos. Confirmación
  y baja con botón, baja en un clic, límites por correo y por origen, y cierre de registros al 80 % del
  cupo. **Probado en local con un proveedor falso; todavía no se ha desplegado.**
- En Ajustes se elige notificación, correo, ambas o ninguna. La web lo maneja en `src/correo`.
- `docs/PRIVACIDAD.md` explica qué guarda el servidor y por cuánto tiempo.
- Comandos `dev`, `build`, `test` y `check` en la raíz.
- `version.yml` crea un borrador de versión con el APK firmado y su SHA-256 al subir una etiqueta. **Pasa
  actionlint, pero no se ha ejecutado.** El número se cambia con
  `npm version X.Y.Z --no-git-tag-version`.
- README con capturas reales y datos inventados, guías de contribución, conducta y seguridad, plantillas de
  issues, `CHANGELOG.md` y `docs/PRIMERAS_TAREAS.md`.
- Licencia MIT y archivos de configuración.

## Falta

- Confirmar que la publicación vuelve a pasar en GitHub. Falló dos veces por pruebas que dependían de la
  velocidad y de la zona horaria del equipo; ya no. La web en línea es la anterior a los avisos por correo.
- Desplegar el servidor de correo: dominio en Resend, base D1, secretos y la variable
  `SERVIDOR_CORREO` en GitHub. Los pasos están en `docs/CORREO.md`.
- Tras desplegar, revisar en Cloudflare la CPU de la tarea con envíos reales. El plan gratis da 10 ms;
  si se acerca, baja `POR_LOTE` en `tarea.rs`.
- Ver los correos en Gmail, Outlook y un teléfono, en claro y en oscuro.
- Riesgo conocido: con 10 registros por red, ocho redes agotan el cupo diario de registros del correo.
  Evitarlo pide un captcha o aprobar registros a mano.
- Avisar al servidor cuando un correo rebota o se marca como no deseado: hoy se sigue intentando.
- Retirar del calendario los cobros de una suscripción cancelada: hay que borrarlos a mano.
- Compilar el APK corregido e instalarlo en el teléfono.
- Probar en un teléfono: que la app abra; avisos con su icono y color, con la app cerrada, tras reiniciar y
  sin internet; botón de volver, teclado, barras, tema, texto ampliado, archivos y conservación de datos al
  actualizar.
- Corregir un precio antiguo del historial: hoy solo se corrige el vigente.
- Escribir a mano la tasa de un cobro pasado.
- Deshacer un pago marcado por error y cambiar el nombre de una persona.
- Confirmar en fuente oficial el IVA a servicios digitales de Bolivia y Venezuela. Mientras tanto,
  el costo se muestra sin ese impuesto y con un aviso.
- Probar con personas, con TalkBack y en un teléfono real de gama media.

## Para la próxima sesión

- El correo siempre sale un día antes del cobro. Cada aviso guarda una sola fecha, la del envío, y el
  texto dice «mañana».
- No cambies `SECRETO` en el servidor: los enlaces de baja ya enviados dejarían de servir.
- La clave del correo vive en `localStorage`, fuera del documento de datos, para que la copia de
  seguridad no la lleve.
- El servidor rechaza campos que no conoce. Si agregas uno, cambia `validacion.rs` y PRIVACIDAD.md.
- Las pruebas del Worker usan `build/`: ejecuta `npm run test -w crates/correo`, que lo compila antes.
- El identificador `io.github.mattxpz.cobroclaro`, `useHttpsScheme` y la clave de firma no se
  cambian: Android trataría la app como otra o perdería los datos.
- El contador de `android.yml` forma parte del número interno del APK de prueba. Si se renombra, empieza de
  cero: sube antes la versión.
- `tauri-plugin-notification` está fijado. Antes de subirlo, revisa que `batch` siga guardando
  `sourceJson`: de eso depende que los avisos sobrevivan a un reinicio.
- No agregues `plugins.notification` a `tauri.conf.json`: la app compila, pero se cierra al abrir. El icono y su
  color van en cada aviso, en `android.ts`.
- Que GitHub genere el APK no prueba que abra: ningún paso lo ejecuta. Ábrelo en un emulador o teléfono antes de
  publicarlo.
- Tauri exige que `icono-512.png` sea RGBA. Si se vuelve a exportar u optimizar, conserva el canal de
  transparencia; una prueba lo vigila.
- `apps/android/gen` se genera en GitHub y no se versiona. Si la plantilla de Tauri cambia,
  `ajustar.mjs` se detiene y dice qué buscar.
- `apps/android` queda fuera del workspace de Cargo para que revisar el motor no exija las
  librerías gráficas de Tauri.
- El service worker solo se registra en la compilación. `npm run dev` no lo usa ni aplica la política
  de contenido; para probarlos, usa `npm run build` y `npx vite preview` en `apps/web`.
- Una fuente de tasas nueva se agrega en `dolarapi.ts` y en `origenes.ts`; una prueba los compara.
- No uses estilos ni guiones en línea en `index.html`: la política los bloquea.
- Las acciones de GitHub están fijadas por hash. Los nombres y versiones están en
  `docs/DECISIONES.md`; al actualizar una, cambia también esa lista.
- Si cambia `wasm-bindgen`, cambia también su versión en `revision.yml`.
- El ciclo vigente es el del último elemento de `calendarios`, o `ciclo` si no hay ninguno. En la
  web se lee con `cicloDe`.
- Cambiar solo el ciclo cuenta desde el último cobro. Cambiar la fecha del primer cobro reinicia el
  calendario completo y mueve las deudas a las fechas nuevas.
- Una suscripción que no está activa debe tener una pausa abierta: usa `pausar` y `reanudar`, no cambies
  `estado` a mano.
- GitHub ejecuta las pruebas en Linux, con 4 núcleos y en hora UTC. Antes de recargar o cerrar una página en
  una prueba, espera a que se vea lo guardado.
- El navegador de las pruebas usa siempre la hora de Bogotá (`playwright.config.ts`). En las del Worker, elige
  horas que sigan siendo de mañana con y sin horario de verano.
- `prepago` en `datos/servicios.json` solo muestra una nota; no decide el ciclo.
- La interfaz no calcula: si necesita una fecha o un monto nuevo, se agrega al motor.
- Todo se guarda como un solo documento. Al cambiar su forma, sube `VERSION` en
  `datos/formato.ts`, agrega la migración y una prueba.
- La tasa de un cobro se guarda sola si la app se abre ese día o hasta tres días después. Sin dos
  cobros con tasa no hay desglose del aumento.
- Los cobros compartidos se generan al abrir la app. Si el cobro es antiguo, usan la tasa actual.
- Si cambia la pantalla de Cobros o Gastos, vuelve a tomar las imágenes de `docs/capturas` con servicios
  inventados.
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

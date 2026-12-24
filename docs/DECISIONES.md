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

## El precio vive en un historial

`precios` reemplaza a `precio` y `moneda`. Corregir exige una fecha existente y registrar, una
nueva, para que un error no parezca un aumento. Los cambios futuros se pueden registrar antes.

## El prorrateo usa el precio del último cobro

En un plan anual, un aumento a mitad de año no cambia lo que ya se pagó.

## Variación de precio

Compara el precio vigente hoy con la entrada anterior y con el vigente hace 12 meses. Los
porcentajes llevan dos decimales. Desde un precio de cero hay diferencia, pero no porcentaje.

## Método para separar el aumento

Se comparan dos cobros, con precios `P0` y `P1` y tipos de cambio `T0` y `T1`:

- Aumento: `P1 × T1 − P0 × T0`, con cada monto ya redondeado a la unidad mínima.
- Por el servicio: `(P1 − P0) × (T0 + T1) / 2`, redondeado.
- Por el tipo de cambio: el aumento menos la parte del servicio.

El promedio reparte por igual el efecto conjunto, sin favorecer a ninguna causa. La resta
garantiza la suma exacta; su redondeo queda en la parte del cambio. Si el tipo de cambio es
igual, todo el aumento es del servicio.

## El desglose del aumento no incluye impuestos ni comisión

Un cambio de impuestos sería una tercera causa. Se usa el precio convertido, y a la tasa se le
descuentan los cargos que ya trae.

## Qué cobros compara el desglose

El último cobro hasta hoy, contra el último anterior al precio actual y contra el último de
hace 12 meses o más. Si falta un cobro o su tasa, el resultado es `sin_datos`.

## Unidades sobrantes al dividir

Cada parte se redondea hacia abajo y las unidades que faltan van, de una en una, a las
fracciones mayores. Los empates siguen el orden de la lista: en partes iguales, los primeros.

## Con montos fijos, el pagador asume el resto

El costo real cambia cada mes con la tasa. El pagador no lleva monto fijo y cubre la
diferencia. Si los montos superan el cobro, el motor devuelve un error.

## Un cobro dividido es un registro cerrado

`CobroCompartido` guarda total, pagador y partes. Corregir un precio o cambiar el reparto no
toca deudas ya generadas. La parte del pagador nace pagada.

## Saldo por persona y moneda

Es lo que le deben menos lo que debe. No se convierte entre monedas, y los saldos de cada
moneda suman cero.

## El texto para pedir el pago vive en `textos.ts`

El motor devuelve nombre, servicio e importe exacto; la web solo da formato. Así los textos
visibles siguen en un solo archivo.

## Identidad «La línea»

Responde qué, cuándo y cuánto en la primera frase, y deja ver los días entre un cobro y otro. Se
descartaron un calendario, que abreviaba los montos en el teléfono, y una tabla, más densa.

## Overpass guardada en el proyecto

Tiene licencia SIL OFL, cifras tabulares y los signos del español. Es un solo archivo variable de
39 KB, útil con mala conexión.

## `tokens.css` es la única fuente de valores visuales

La web y la pantalla de referencia usan el mismo archivo, así no se separan con el tiempo.

## La agenda y los totales se calculan en el motor

La línea necesita días vacíos, totales en la moneda propia y qué precio subió. Un cobro sin tasa
devuelve `no_disponible` y se cuenta aparte, así no suma cero ni detiene a los demás.

## Lectura de montos escritos

El motor recibe el separador decimal del país. Si «8.99» no puede ser un separador de miles, se lee
como decimal. Cuando hay un separador, el formulario muestra cómo se guardará.

## Un solo documento en IndexedDB

Con decenas de suscripciones basta, y cada cambio es atómico: importar una copia reemplaza todo o
nada. `Almacen` tiene tres operaciones, fáciles de repetir en Android.

## La copia usa `{ "entero": "123" }` para los importes

JSON no tiene enteros grandes. Al importar, el motor valida las suscripciones y las deudas con las
mismas reglas de siempre, y los enlaces deben ser `http` o `https`.

## Un porcentaje sin verificar se omite y se avisa

El motor no supone cero. La interfaz quita ese cargo y dice en cada pantalla que falta.

## Centavos ocultos en ARS, COP y CLP

Los costos estimados se muestran en enteros; las deudas compartidas, exactas. Un desglose puede
diferir en una unidad a la vista.

## Números de Brasil en `pt-BR`

`es-BR` escribe «1,250.50», al revés de como se usa en Brasil. Las fechas siguen en español.

## Rutas con `#`

Funcionan en cualquier alojamiento estático sin configurar el servidor.

## Playwright para las pruebas de punta a punta

jsdom no tiene IndexedDB ni diálogos. Las pruebas usan la versión compilada, una fecha fija y una
respuesta simulada de DolarApi.

## El ciclo se pregunta con fechas

Casi nadie sabe si le cobran cada mes o cada 30 días, pero sí reconoce la fecha. Con «Cada mes» se
muestran las dos próximas fechas de cada regla y viene marcado el mismo día. Se muestran dos porque
desde un mes de 30 días la primera coincide.

## Deducir el ciclo de dos fechas

Si encajan los meses, gana esa regla. Con 28 o 30 días exactos también puede ser por días, y solo
entonces se pregunta.

## Los calendarios se guardan con fecha

`Calendario` tiene desde cuándo rige, desde qué fecha cuenta y su ciclo. La fecha de la que cuenta
va aparte para que un retraso de una vez vuelva al día habitual, aunque sea el 31.

## «Me cobraron otro día» solo ajusta el último cobro

Se toma el cobro previsto más cercano. Si llegó a los 30 días exactos del anterior, se sugiere esa
regla. La tasa y la deuda compartida de ese cobro pasan a la fecha real.

## No se decide el ciclo por el nombre del servicio

Una misma operadora puede vender prepago y pospago. La app muestra una nota y la persona elige.

## Versión 2 de los datos

`calendarios` es opcional, así que los datos de la versión 1 sirven igual. El número sube para que
una versión vieja de la app no abra la copia y pierda los ajustes.

## Service worker propio

Guarda todos los archivos de la compilación y borra la versión anterior al activarse. Son pocas
líneas y evita sumar Workbox. La versión es la huella del contenido.

## La persona decide cuándo actualizar

La versión nueva espera instalada hasta que se toca «Actualizar», para no recargar un formulario a
medias.

## Rutas relativas

`base: './'` y las rutas con `#` permiten servir la misma compilación en cualquier subruta.

## Política de contenido en una etiqueta `meta`

GitHub Pages no permite configurar cabeceras. Por eso no se puede usar `frame-ancestors`, que los
navegadores ignoran en una etiqueta. `wasm-unsafe-eval` solo habilita WebAssembly.

## Un evento por cobro en el calendario

Las reglas de repetición fallan con el día 31 y no admiten cambios de precio. Los eventos son de
todo el día y avisan a las 9.

## Identificador de cada evento

Es la suscripción, el mes y el número de cobro dentro de ese mes. Así, si la fecha se corre unos
días, el calendario mueve el evento en vez de duplicarlo. La secuencia sube en cada exportación.

## Validación del archivo `.ics`

`ical.js` lo lee en las pruebas junto con las reglas de líneas y propiedades obligatorias. El 22 de
diciembre de 2026 una exportación de 595 eventos se validó también con ical4j 4.2.5, sin errores.

## `web.yml` reutiliza `revision.yml`

En `main` la revisión se ejecuta una sola vez, y se publica la misma compilación que pasó las
pruebas. Cada trabajo tiene solo los permisos que usa.

## Acciones fijadas por hash

- `actions/checkout` 7.0.1
- `actions/setup-node` 7.2.0
- `actions/upload-pages-artifact` 5.0.1
- `actions/deploy-pages` 5.0.1
- `actions/setup-java` 6.3.0
- `actions/upload-artifact` 7.0.2
- `actions/download-artifact` 8.0.2
- `Swatinem/rust-cache` 2.9.3

## Plugin oficial de notificaciones, y no el de la comunidad

Se leyó el código de `tauri-plugin-notification` 2.8.1 y de `tauri-plugin-notifications` 0.4.6. El
segundo parte del primero y guarda mejor lo programado, pero:

- Su `build.gradle.kts` incluye Firebase siempre, aunque el README diga que solo con una opción.
- Declara exportado el receptor que publica los avisos, así que otra app podría llamarlo.
- Tiene una fracción del uso y un solo mantenedor.

## Los avisos se envían con `batch`

`sendNotification`, la vía documentada del plugin oficial, no guarda lo programado y se pierde al
reiniciar. La orden `batch` sí lo guarda si recibe `sourceJson`. No está en la documentación, por
eso la versión del plugin está fijada y una prueba lo comprueba.

## El icono va en cada aviso, y no en `tauri.conf.json`

La parte de Android de `tauri-plugin-notification` 2.8.1 lee `icon` e `iconColor` de la configuración, pero la
de Rust no acepta ninguna y cierra la app al abrir. Por eso `android.ts` los envía con cada aviso. Una prueba
impide que la configuración vuelva.

## Todo se reprograma al abrir la app

Si Android detiene la app a la fuerza, borra las alarmas pero no la lista guardada. Después de la
primera vez solo se cambia lo distinto. Un aviso con menos de una hora de retraso se respeta.

## El monto no se escribe en el aviso

Android puede mostrar el texto completo en la pantalla bloqueada aunque el aviso sea privado, y el
plugin no permite una versión pública aparte. Por eso el monto solo aparece si la persona lo activa.

## Sin alarmas exactas

No se pide el permiso, así que desde Android 12 el sistema puede mover el aviso unos minutos. En
versiones anteriores el plugin usa alarmas exactas, que allí no requieren permiso.

## Tope de 400 avisos

Android limita a 500 las alarmas por app. Se programan los más próximos.

## Sin copia automática de Android

`allowBackup` está desactivado: la app dice que los datos se quedan en el dispositivo. Para cambiar
de teléfono se usa la copia de seguridad propia.

## Cuatro permisos

Internet para las tasas, notificaciones, arranque para restaurar los avisos y mantener despierto el
teléfono mientras se publica uno. `comprobar.mjs` detiene la compilación si aparece otro.

## Proyecto nativo generado y ajustado con un script

No hay código Kotlin propio. El script agrega la firma, los iconos, el color de arranque y las reglas
que impiden que la optimización rompa el plugin de avisos.

## Rust cabe en el plan gratis de Workers

El 22 de diciembre de 2026 el Worker pesaba 1,1 MB (419 KB comprimido) y el límite es 64 MiB. Redactar
50 correos toma menos de 2 ms de los 10 ms de CPU. El resto es el costo de cada viaje a D1 y a Resend,
por eso las consultas van agrupadas.

## El correo sale siempre un día antes

Solo se guarda una fecha por aviso. Con anticipaciones distintas habría que guardar también la del
cobro para poder escribirla.

## Un correo por persona y día, con envíos anotados antes

`envios` tiene una fila única por persona y día, creada antes de enviar y con los servicios ya fijos.
Cada lote usa su identificador como `Idempotency-Key`, así que repetirlo no duplica. Resend recuerda la
clave 24 horas y los reintentos terminan a mediodía.

## Ante la duda, no repetir

Si un lote dudoso cambió entre intentos, Resend responde `invalid_idempotent_request` y se da por
enviado. Es mejor perder un aviso que mandarlo dos veces.

## Los enlaces se derivan de un identificador aleatorio

El enlace de baja va en cada correo, pero la base solo guarda su huella. Se recalcula con HMAC a partir
del identificador y de `SECRETO`, que no está en la base. Así el contenido no cambia en un reintento.

## Una sola lista por correo

Confirmar en otro dispositivo reemplaza la lista anterior. Una solicitud sin confirmar no toca el
registro que ya existe, y su enlace de baja solo borra esa solicitud.

## El mensaje de confirmación no lleva nombres de servicios

Los escribe quien llena el formulario, y podría usarlos para mandar textos a otra persona.

## Mismo resultado para todo correo

Siempre se responde `202` con una clave, también si el buzón llegó a sus tres mensajes diarios. Las
variantes con `+` y los puntos de Gmail cuentan como el mismo buzón.

## Los registros nuevos se cierran al 80 %

Se cuentan los correos del día, los del mes, los avisos pendientes de hoy y el día más cargado de los
próximos 60. Lo que queda es para quienes ya confirmaron.

## Las zonas horarias se calculan en el servidor

Es la excepción a la regla de fechas en el motor, que no tiene reloj. Se usa `jiff` con su base de
zonas incluida.

## Sin registro de cada visita

`invocation_logs` está desactivado porque guarda la dirección completa, con la clave de los enlaces.

## Miniflare para probar el Worker

Ejecuta el mismo runtime de Cloudflare con D1 en local. El proveedor falso imita las claves de
idempotencia, los límites y los errores documentados de Resend.

## Las pausas se guardan con fecha

`pausas` dice desde cuándo y hasta cuándo no se cobra. Esos días no hay cobros, deudas ni avisos, y lo
cobrado antes sigue contando en el mes. La pausa empieza al día siguiente, salvo si se cancela el día
en que termina la prueba gratis.

## Al reactivar se pregunta cuándo vuelven a cobrar

Con «El mismo día de siempre» sigue el calendario anterior: solo se saltaron cobros. Con «Otro día»
empieza un calendario desde esa fecha. Si la fecha escrita coincide con el día habitual, cuenta como lo
primero.

## Versión 4 de los datos

Las suscripciones ya pausadas no tenían fecha. Se toma el día siguiente a su última deuda conocida, el
inicio del reparto si no hay deudas o, sin reparto, el inicio del mes actual.

## Corregir el primer cobro mueve lo ya registrado

Cada deuda y cada tasa guardada pasa al cobro del mismo mes o, si no hay, al más cercano dentro de
medio ciclo. Si ninguno corresponde, conserva su fecha: es mejor que borrar un pago.

## La comisión solo se suma al pagar en otra moneda

Es lo que el banco cobra por la conversión. El motor la descarta cuando el precio ya está en la moneda
propia.

## Un guardado a la vez entre pestañas

Cada cambio espera un cerrojo del navegador (`navigator.locks`) y se aplica sobre lo último guardado,
no sobre la copia en memoria. Sin cerrojos se mantiene el orden dentro de la pestaña.

## Se pide almacenamiento persistente al guardar

Sin ese permiso, el navegador puede borrar los datos si falta espacio o si la web pasa tiempo sin
abrirse. Firefox lo pregunta; los demás deciden solos.

## La versión vive en `package.json`

`npm version` cambia el número y `version.mjs` lo copia a los `Cargo.toml` y sus candados. Tauri lo lee del
mismo archivo. Los demás `package.json` no llevan versión porque no se publican.

## El número interno de Android sale de la versión

Es `(mayor × 10.000 + menor × 100 + parche) × 1.000 + intento`. La versión publicada usa el intento 999 y las
compilaciones a mano, el contador de GitHub. Así una versión siempre se instala encima de sus pruebas y de
las anteriores.

## `version.yml` reutiliza `android.yml`

Subir una etiqueta ejecuta las mismas pruebas y la misma compilación que se hace a mano. Se detiene si el
número no coincide, si falta su sección en `CHANGELOG.md` o si el cambio no está en `main`. Solo crea un
borrador: publicar es decisión de una persona.

## Las pruebas de costo no dependen de los impuestos vigentes

Fijan sus propios porcentajes. Así, corregir un impuesto es cambiar un dato, sin tocar pruebas.

## La clave de firma se comprueba antes que nada

`firma.mjs` abre la clave, firma con ella y compara su huella al empezar `android.yml`. Un secreto mal
copiado se detecta en segundos, y no después de las pruebas y la compilación. Cada fallo dice qué secreto
corregir, sin mostrar su contenido.

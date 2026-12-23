# Primeras tareas

Seis tareas reales y pequeñas para conocer el proyecto. Cada una se puede publicar como un issue con la
etiqueta `good first issue`: el título va en el encabezado y el resto es la descripción.

Antes de empezar, lee [CONTRIBUTING.md](../CONTRIBUTING.md). Las dos primeras no necesitan instalar nada.

## 1. Citar una fuente vigente para el IVA de México

**Qué pasa.** El 16 % es correcto según una compilación del SAT de enero de 2021. Es una fuente oficial, pero
vieja, y su enlace no usa `https`.

**Dónde.** `datos/paises.json`, país `"MX"`, cargo `"iva"`.

**Qué hacer**

1. Busca el texto vigente de la Ley del IVA en el sitio de la Cámara de Diputados o del SAT.
2. Confirma el porcentaje general y el artículo 18-D, que trata los servicios digitales del extranjero.
3. Cambia `fuentes`, `fecha_verificacion` y `nota`. Si el porcentaje fuera otro, cámbialo también.

**Listo cuando** el enlace abre un documento oficial vigente y el pull request copia la frase que lo confirma.

**Necesitas:** leer una ley. Nada de código.

## 2. Agregar servicios de tu país a las sugerencias

**Qué pasa.** Al escribir el nombre de una suscripción, la app sugiere servicios conocidos y pone su
categoría. Faltan muchos locales. En `educacion`, por ejemplo, hay nueve y casi todos son internacionales.

**Dónde.** `datos/servicios.json`.

**Qué hacer**

1. Elige entre tres y diez servicios que se paguen por suscripción en tu país.
2. Agrégalos a su categoría con el nombre que usa cada marca. No pongas precios ni logotipos.
3. Comprueba que no estén ya en otra categoría.

**Listo cuando** la revisión automática pasa y el pull request incluye el sitio oficial de cada servicio.

**Necesitas:** conocer los servicios. Nada de código.

## 3. Avisar cuando el año está mal escrito

**Qué pasa.** Se puede guardar una suscripción con el año 0026, por ejemplo al escribir la fecha con prisa.

**Cómo verlo.** En «Agregar suscripción», escribe el 8 de diciembre del año 0026 como primer cobro y guarda.
Se acepta sin decir nada.

**Dónde.** `apps/web/src/pantallas/Formulario.svelte`, en la función `enviar`, y el texto en
`apps/web/src/textos.ts`.

**Qué hacer**

1. Si el año es menor que 2000, muestra un error en el campo de la fecha, igual que cuando falta.
2. Agrega una prueba en `apps/web/e2e/recorridos.spec.ts`. La que señala los errores del formulario sirve de
   ejemplo.

**Listo cuando** la fecha se marca con un mensaje claro, el foco va a ese campo y `npm run test` pasa.

**Necesitas:** TypeScript básico.

## 4. Señalar el campo cuando falta la fecha al compartir

**Qué pasa.** Al compartir una suscripción sin fecha, el error aparece al final del formulario. El campo no se
marca y un lector de pantalla no lo relaciona con el mensaje.

**Cómo verlo.** En «Compartir», borra «Desde qué fecha» y guarda.

**Dónde.** `apps/web/src/pantallas/Compartir.svelte`, en la función `guardar` y en el campo con `id="desde"`.

**Qué hacer**

1. Guarda el error de la fecha aparte y pásalo a `Campo` con la propiedad `error`.
2. Lleva el foco al campo, como ya se hace con los montos.
3. Agrega una prueba que compruebe `aria-invalid`.

**Listo cuando** el campo muestra el error debajo y recibe el foco.

**Necesitas:** TypeScript básico y ganas de aprender Svelte.

## 5. No reutilizar un monto fijo en otra moneda

**Qué pasa.** Si alguien paga un monto fijo de 5.000 pesos y después cambias tu moneda a dólares, el
formulario propone 5.000 dólares.

**Cómo verlo.** Comparte una suscripción con montos fijos, cambia tu moneda en Ajustes y vuelve a «Cambiar
reparto».

**Dónde.** `apps/web/src/pantallas/Compartir.svelte`, en la función `valoresPrevios`.

**Qué hacer**

1. Si la moneda guardada no es la actual, deja los montos vacíos.
2. Agrega una prueba con ese caso.

**Listo cuando** los campos salen vacíos al cambiar de moneda y conservan el valor si no cambió.

**Necesitas:** TypeScript básico.

## 6. Quitar del WebAssembly tres funciones que la web no usa

**Qué pasa.** `avisos_pendientes`, `pruebas_por_terminar` y `totales_del_mes` se exponen a JavaScript, pero
solo las usa una prueba. Pesan en la descarga y confunden a quien lee el código.

**Dónde.** `crates/motor-wasm/src/lib.rs` y `apps/web/test/motor.test.ts`.

**Qué hacer**

1. Quita las tres funciones de `motor-wasm` y los tipos que dejen de importarse.
2. Quita sus pruebas de `motor.test.ts`. Las de `crates/motor/tests` ya cubren esos cálculos: no las toques.
3. No borres nada de `crates/motor`.

**Listo cuando** `npm run check` y `npm run test` pasan, y el pull request dice cuánto bajó
`motor_wasm_bg.wasm`.

**Necesitas:** Rust básico.

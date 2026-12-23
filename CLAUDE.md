# Cobro Claro

## Propósito

App de código abierto que avisa a personas de Latinoamérica antes de cada cobro de sus
suscripciones y les muestra el costo real en su moneda. Primero será una web y después
una app de Android. Ambas comparten un motor de cálculo en Rust.

## Estructura

- `crates/motor`: librería de Rust pura, sin acceso a red, disco ni reloj.
- `crates/motor-wasm`: capa fina que expone el motor a JavaScript con wasm-bindgen.
- `crates/correo`: Worker de Cloudflare para los avisos por correo opcionales. Sus textos están en
  `src/textos.rs`.
- `apps/web`: Svelte 5, TypeScript estricto y Vite.
- `apps/web/src/textos.ts`: textos visibles de la interfaz.
- `apps/web/src/wasm`: generado por `npm run wasm`; no se edita ni se versiona.
- `version.mjs`: copia el número de versión de `package.json` a Rust. No lo cambies en otro lugar.
- `docs/PRIVACIDAD.md`: qué datos se guardan, en lenguaje simple.
- `docs/ESTADO.md`: qué está hecho, qué falta y qué debe saber la próxima sesión.
- `docs/DECISIONES.md`: cada decisión técnica con su motivo, en dos o tres líneas.

## Comandos (en la raíz)

- `npm run dev`: compila el motor a WebAssembly y arranca el servidor web.
- `npm run build`: genera la web en `apps/web/dist`.
- `npm run test`: pruebas de Rust y de la web.
- `npm run check`: formato, clippy sin advertencias y tipos de TypeScript.
- `npm run wasm`: recompila el motor; úsalo si cambias Rust con `dev` en marcha.

Requisitos: rustup, Node 22.19 o posterior, `wasm-bindgen-cli` 0.2.130
(`cargo install wasm-bindgen-cli --version 0.2.130 --locked`) y `worker-build` 0.9.0
(`cargo install worker-build --version 0.9.0 --locked`).

## Reglas

- El código no lleva comentarios de ningún tipo: ni en Rust, TypeScript, Svelte, CSS o
  HTML, ni en archivos YAML o TOML. Tampoco comentarios de documentación. Borra los que
  traigan las plantillas. Si una herramienta exige una directiva con forma de
  comentario, avisa al usuario.
- No ejecutes `git commit` ni `git push`, y no crees ramas, etiquetas ni pull requests.
  El usuario lo hace a mano.
- Haz solo lo que pide la tarea actual.
- Antes de fijar versiones o usar una librería, consulta su documentación oficial actual.

## Convenciones

- Nombres del dominio en español sin tildes ni eñes: `suscripcion`, `cobro`, `moneda`.
- Dinero siempre en enteros de la unidad mínima. Nunca números de coma flotante.
- Toda la lógica de fechas y dinero va en `crates/motor`. La interfaz solo muestra
  resultados.
- Textos visibles en español neutro, reunidos en un solo archivo.
- Al terminar cada sesión se actualiza `docs/ESTADO.md`.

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

Es la excepción temporal a la regla de textos, solo para probar WebAssembly. Al añadir la
primera función real, `saludo` se elimina y el motor devolverá datos, no frases.

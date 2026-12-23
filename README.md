# Cobro Claro

> En desarrollo. Los costos son estimaciones y los datos se guardan solo en tu dispositivo.

App de código abierto que avisa a personas de Latinoamérica antes de cada cobro de sus
suscripciones y les muestra el costo real en su moneda.

## Requisitos

- [rustup](https://rustup.rs) (en Windows, además, las herramientas de C++ de Visual Studio)
- Node 22.12 o posterior
- `cargo install wasm-bindgen-cli --version 0.2.130 --locked`
- Para las pruebas: `npx playwright install chromium`, después de `npm install`

## Uso

```sh
npm install
npm run dev
```

Otros comandos: `npm run build`, `npm run test` y `npm run check`.

La web se puede instalar y funciona sin internet después de la primera visita. Se publica en GitHub
Pages desde `main` cuando pasa la revisión.

Hay una app de Android en desarrollo en `apps/android`. Su APK se compila a mano desde GitHub Actions.

## Privacidad

No hay analítica ni rastreadores. La app solo se conecta a [DolarApi](https://dolarapi.com) para
consultar tasas de cambio.

## Licencia

[MIT](LICENSE)

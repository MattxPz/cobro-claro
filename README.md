# Cobro Claro

> En desarrollo. Los costos son estimaciones y los datos se guardan solo en tu dispositivo.

App de código abierto que avisa a personas de Latinoamérica antes de cada cobro de sus
suscripciones y les muestra el costo real en su moneda.

## Requisitos

- [rustup](https://rustup.rs) (en Windows, además, las herramientas de C++ de Visual Studio)
- Node 22.19 o posterior
- `cargo install wasm-bindgen-cli --version 0.2.130 --locked`
- Para las pruebas y el servidor de correo: `cargo install worker-build --version 0.9.0 --locked`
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

## Avisos por correo

Son opcionales y necesitan un servidor propio: un Worker de Cloudflare con D1, en `crates/correo`, que
envía con Resend. Sin él, la app funciona igual y la opción no aparece.

En `crates/correo`, después de crear las cuentas y verificar un dominio en Resend:

1. `npx wrangler login` y `npx wrangler d1 create cobro-claro-correo`.
2. En `wrangler.toml`, agrega el `database_id` que muestra el comando y completa `DIRECCION_PUBLICA`,
   `REMITENTE` y `ORIGENES`.
3. `npx wrangler d1 migrations apply cobro-claro-correo --remote` y `npx wrangler deploy`.
4. `npx wrangler secret put RESEND_API_KEY` y `npx wrangler secret put SECRETO`, con un texto aleatorio
   de 32 caracteres o más.
5. Compila la web con `VITE_SERVIDOR_CORREO` igual a la dirección del Worker. En GitHub Actions sale de
   la variable `SERVIDOR_CORREO` del repositorio.

## Privacidad

No hay analítica ni rastreadores. La app se conecta a [DolarApi](https://dolarapi.com) para consultar
tasas de cambio y, solo si activas los avisos por correo, a su servidor. Los detalles están en
[docs/PRIVACIDAD.md](docs/PRIVACIDAD.md).

## Licencia

[MIT](LICENSE)

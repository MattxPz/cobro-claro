# Cobro Claro

Te dice qué suscripciones te van a cobrar, cuándo y cuánto cuestan de verdad en tu moneda: con el tipo de
cambio, los impuestos de tu país y la comisión de tu tarjeta. Está pensada para Latinoamérica y no pide
cuenta. [English summary](#english-summary).

![Pantalla de cobros: mañana cobran 52.312 pesos por Cine Lucero y una línea vertical muestra los cinco cobros de enero, con su suma.](docs/capturas/cobros-claro.png)

_Los servicios de las capturas son inventados._

- Muestra los próximos cobros en una línea de tiempo, con el desglose de cada costo.
- Avisa antes de cada cobro: con una notificación en Android, con tu calendario o por correo.
- Marca cuándo termina una prueba gratis y cuándo sube un precio.
- Divide una suscripción entre varias personas y lleva la cuenta de quién debe.
- Suma cuánto gastas al mes, también con planes anuales o semanales.

Tiene perfiles de Argentina, Bolivia, Brasil, Chile, Colombia, Ecuador, México, Perú, Uruguay y
Venezuela. Los costos son estimaciones: tu banco puede usar otra tasa u otros cargos. En Bolivia y
Venezuela falta confirmar el IVA, y la app lo dice.

|                                                                                           |                                                                                                                        |
| ----------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------- |
| ![Cobros en un teléfono, con el próximo cobro arriba.](docs/capturas/telefono-cobros.png) | ![Gastos de enero en un teléfono, con el total del mes y el reparto por categoría.](docs/capturas/telefono-gastos.png) |

## Usarla en la web

**[Abrir Cobro Claro](https://mattxpz.github.io/cobro-claro/)**

Funciona sin internet después de la primera visita, y tu navegador permite instalarla.

## Descargarla para Android

El APK está en la [última versión publicada](https://github.com/MattxPz/cobro-claro/releases/latest).
Necesita Android 7 o posterior y un procesador ARM de 64 bits. Como no viene de Google Play, el teléfono
pedirá permiso para instalarlo.

Para comprobar la descarga, compara su suma SHA-256 con la que aparece en esa página:

```sh
sha256sum cobro-claro-1.0.0.apk
```

En Windows: `Get-FileHash cobro-claro-1.0.0.apk`.

## Privacidad

- Tus datos se guardan en tu dispositivo. No hay cuentas, anuncios ni analítica.
- La app consulta tasas de cambio en [DolarApi](https://dolarapi.com), sin enviarle tus datos.
- Los avisos por correo son opcionales y son lo único que usa un servidor propio.

Los detalles están en [docs/PRIVACIDAD.md](docs/PRIVACIDAD.md). Si limpias los datos del navegador, los
pierdes: en Ajustes puedes exportar una copia.

## Ejecutarla en tu computador

Necesitas:

- [Git](https://git-scm.com) y [Node](https://nodejs.org) 22.19 o posterior.
- [rustup](https://rustup.rs). En Windows, también las
  [herramientas de C++ de Visual Studio](https://visualstudio.microsoft.com/visual-cpp-build-tools/).

La versión de Rust se instala sola la primera vez.

```sh
git clone https://github.com/MattxPz/cobro-claro.git
cd cobro-claro
cargo install wasm-bindgen-cli --version 0.2.130 --locked
npm install
npm run dev
```

Abre la dirección que muestra la terminal, normalmente `http://localhost:5173`.

Para ejecutar las pruebas hacen falta dos herramientas más:

```sh
cargo install worker-build --version 0.9.0 --locked
npx playwright install chromium
npm run check
npm run test
```

`npm run build` deja la web lista en `apps/web/dist`. El servidor de correo es opcional: sin él, la app
funciona igual. Se explica en [docs/CORREO.md](docs/CORREO.md).

## Cómo está hecha

| Carpeta             | Qué contiene                                             |
| ------------------- | -------------------------------------------------------- |
| `crates/motor`      | Fechas y dinero, en Rust, sin números de coma flotante   |
| `crates/motor-wasm` | El motor convertido a WebAssembly                        |
| `apps/web`          | La interfaz, con Svelte y TypeScript                     |
| `apps/android`      | La app de Android, con Tauri                             |
| `crates/correo`     | El servidor opcional de avisos, en Rust, para Cloudflare |
| `datos`             | Impuestos por país, con su fuente oficial, y servicios   |

## Contribuir

Lo más fácil es revisar los impuestos de tu país: se cambia un dato y se cita la fuente oficial. Los pasos
están en [CONTRIBUTING.md](CONTRIBUTING.md), y hay ideas pequeñas en
[docs/PRIMERAS_TAREAS.md](docs/PRIMERAS_TAREAS.md). Para un fallo de seguridad, lee
[SECURITY.md](SECURITY.md).

## English summary

Cobro Claro shows people in Latin America which subscriptions will charge them, when, and what each one
really costs in their own currency, including exchange rate, local taxes and card fees. It covers ten
countries, splits shared subscriptions, and reminds you before each charge. Data stays on your device;
there are no accounts, ads or analytics. The interface and the documentation are in Spanish.
[Open the web app](https://mattxpz.github.io/cobro-claro/) or build it with the commands above.

## Licencia

[MIT](LICENSE). La tipografía Overpass tiene licencia
[SIL OFL](apps/web/src/estilos/fuentes/OFL-overpass.txt).

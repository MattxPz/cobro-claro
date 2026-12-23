# Cómo contribuir

Gracias por ayudar. No hace falta saber programar para corregir un impuesto: es lo más útil y lo más fácil.

## Actualizar los impuestos de un país

Los datos están en [`datos/paises.json`](datos/paises.json). Puedes editarlo desde GitHub, sin instalar nada:
abre el archivo, toca el lápiz y propón el cambio.

1. Busca tu país por su código, por ejemplo `"CL"`.
2. Cambia lo que haga falta en el cargo:

   | Campo                | Qué escribir                                                   |
   | -------------------- | -------------------------------------------------------------- |
   | `porcentaje`         | El número entre comillas y con punto decimal: `"19"` o `"3.5"` |
   | `fuentes`            | Uno o más enlaces a la norma o a la autoridad tributaria       |
   | `estado`             | `"verificado"` si la fuente lo confirma                        |
   | `fecha_verificacion` | El día en que lo comprobaste: `"2027-01-15"`                   |
   | `nota`               | Qué norma lo dice, con su artículo, y a qué se aplica          |

3. En la descripción, copia la frase de la norma que confirma el porcentaje.

**Qué cuenta como fuente oficial:** la ley, el diario oficial o el sitio de la autoridad tributaria. Una
noticia, un blog o la página de un banco ayudan a encontrarla, pero no bastan.

**Si no puedes confirmarlo,** deja `"porcentaje": null` y `"estado": "sin_verificar"`. La app lo avisa en vez
de inventar un número.

Si prefieres no editar el archivo, usa la plantilla
[Corregir datos de un país](https://github.com/MattxPz/cobro-claro/issues/new?template=datos-de-pais.yml).

## Preparar el proyecto desde cero

1. Instala [Git](https://git-scm.com), [Node](https://nodejs.org) 22.19 o posterior y
   [rustup](https://rustup.rs). En Windows, también las
   [herramientas de C++ de Visual Studio](https://visualstudio.microsoft.com/visual-cpp-build-tools/).
2. Haz una copia del repositorio en tu cuenta con «Fork» y descárgala:

   ```sh
   git clone https://github.com/TU-USUARIO/cobro-claro.git
   cd cobro-claro
   ```

3. Instala las herramientas y las dependencias:

   ```sh
   cargo install wasm-bindgen-cli --version 0.2.130 --locked
   cargo install worker-build --version 0.9.0 --locked
   npm install
   npx playwright install chromium
   ```

4. Arranca la web:

   ```sh
   npm run dev
   ```

5. Crea una rama, haz el cambio y comprueba todo antes de enviarlo:

   ```sh
   git switch -c mi-cambio
   npm run check
   npm run test
   ```

Si cambias código Rust con `npm run dev` en marcha, ejecuta `npm run wasm` en otra terminal.

## Reglas

- **El código no lleva comentarios.** Ni en Rust, TypeScript, Svelte, CSS, HTML, SQL, YAML o TOML, y tampoco
  de documentación. Si algo necesita explicarse, usa un nombre más claro o una función más pequeña. El motivo
  de una decisión va en [`docs/DECISIONES.md`](docs/DECISIONES.md).
- El dinero se guarda en enteros de la unidad mínima. Nunca en números de coma flotante.
- La lógica de fechas y dinero va en `crates/motor`, con una prueba. La interfaz solo muestra resultados.
- Los nombres del dominio van en español, sin tildes ni eñes: `suscripcion`, `cobro`, `moneda`.
- Los textos visibles van en `apps/web/src/textos.ts`, en español neutro y de tú.
- Los valores visuales salen de `apps/web/src/estilos/tokens.css`. Antes de cambiar una pantalla, lee
  [`DESIGN.md`](DESIGN.md).
- Usa datos inventados en pruebas y capturas. No subas claves ni datos de personas.

## Enviar el cambio

Abre un pull request pequeño, con un solo tema. Explica qué cambia, por qué y cómo lo probaste; si se ve en
pantalla, agrega una captura. Las pruebas se ejecutan solas. Si es un cambio grande, abre antes una
[idea](https://github.com/MattxPz/cobro-claro/issues/new?template=idea.yml) para conversarlo.

¿Buscas por dónde empezar? Mira [`docs/PRIMERAS_TAREAS.md`](docs/PRIMERAS_TAREAS.md).

Al participar aceptas el [código de conducta](CODE_OF_CONDUCT.md) y que tu aporte se publique con la
[licencia MIT](LICENSE).

## Para quien publica versiones

El número vive en `package.json` y de ahí pasa a Rust y a Tauri:

```sh
npm version 1.0.1 --no-git-tag-version
```

Agrega la sección de esa versión a [`CHANGELOG.md`](CHANGELOG.md), confirma los cambios en `main` y sube una
etiqueta con el mismo número, como `v1.0.1`. GitHub ejecuta las pruebas, compila el APK firmado y prepara un
borrador para revisar antes de publicar.

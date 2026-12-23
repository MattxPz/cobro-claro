import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const RAIZ = import.meta.dirname;
const FINAL = 999;
const SEMVER = /^(\d+)\.(\d{1,2})\.(\d{1,2})$/;

const leer = (archivo) => readFileSync(join(RAIZ, archivo), 'utf8');

function terminar(mensaje) {
  console.error(mensaje);
  process.exit(1);
}

const { version } = JSON.parse(leer('package.json'));
const partes = SEMVER.exec(version)?.slice(1).map(Number);
if (!partes) {
  terminar(`La versión de package.json no tiene la forma 1.2.3: ${version}`);
}

const enTabla = (tabla) =>
  new RegExp(
    `(\\[${tabla.replaceAll('.', '\\.')}\\]\\n(?:[^[\\n]*\\n)*?version = ")[^"]+`,
  );
const enCandado = (paquete) => new RegExp(`(name = "${paquete}"\\nversion = ")[^"]+`);

const copias = [
  ['Cargo.toml', enTabla('workspace.package')],
  ['Cargo.lock', enCandado('correo')],
  ['Cargo.lock', enCandado('motor')],
  ['Cargo.lock', enCandado('motor-wasm')],
  ['apps/android/Cargo.toml', enTabla('package')],
  ['apps/android/Cargo.lock', enCandado('cobro-claro-android')],
];

function revisar(escribir) {
  const distintas = [];
  for (const [archivo, lugar] of copias) {
    const texto = leer(archivo);
    if (!lugar.test(texto)) {
      terminar(`No se encontró la versión en ${archivo}`);
    }
    const nuevo = texto.replace(lugar, `$1${version}`);
    if (nuevo !== texto) {
      distintas.push(archivo);
      if (escribir) {
        writeFileSync(join(RAIZ, archivo), nuevo);
      }
    }
  }
  return [...new Set(distintas)];
}

const [orden = 'sincronizar', valor] = process.argv.slice(2);

switch (orden) {
  case 'sincronizar': {
    const cambiados = revisar(true);
    console.log(`Versión ${version}: ${cambiados.join(', ') || 'todo estaba al día'}`);
    break;
  }
  case 'comprobar': {
    const distintas = revisar(false);
    if (distintas.length > 0) {
      terminar(
        `Hay otra versión en ${distintas.join(', ')}. Ejecuta: npm version ${version} --no-git-tag-version --allow-same-version`,
      );
    }
    if (valor !== undefined && valor !== `v${version}`) {
      terminar(`La etiqueta es ${valor}, pero el proyecto está en v${version}`);
    }
    console.log(`Versión ${version} en todo el proyecto`);
    break;
  }
  case 'codigo': {
    const [mayor, menor, parche] = partes;
    const intento =
      valor === 'final' ? FINAL : Math.min(Math.max(Number(valor) || 0, 0), FINAL - 1);
    console.log((mayor * 10_000 + menor * 100 + parche) * 1000 + intento);
    break;
  }
  case 'notas': {
    const seccion = leer('CHANGELOG.md')
      .split(/^## /m)
      .find((parte) => parte.startsWith(version));
    if (!seccion) {
      terminar(`CHANGELOG.md no tiene una sección para ${version}`);
    }
    console.log(seccion.split('\n').slice(1).join('\n').trim());
    break;
  }
  default:
    terminar(`Orden desconocida: ${orden}`);
}

import { execFileSync } from 'node:child_process';
import { appendFileSync, copyFileSync, readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

const PERMISOS = [
  'android.permission.INTERNET',
  'android.permission.POST_NOTIFICATIONS',
  'android.permission.RECEIVE_BOOT_COMPLETED',
  'android.permission.WAKE_LOCK',
];

const raiz = import.meta.dirname;
const { identifier } = JSON.parse(readFileSync(join(raiz, 'tauri.conf.json'), 'utf8'));
const propio = `${identifier}.DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION`;

function exigir(condicion, detalle) {
  if (!condicion) {
    console.error(`::error::${detalle}`);
    process.exit(1);
  }
}

const salidas = join(raiz, 'gen/android/app/build/outputs/apk');
const apks = readdirSync(salidas, { recursive: true })
  .filter((archivo) => archivo.endsWith('.apk'))
  .map((archivo) => join(salidas, archivo));
exigir(apks.length === 1, `Se esperaba un APK y hay ${apks.length}`);
const [apk] = apks;

const herramientas = join(process.env.ANDROID_HOME, 'build-tools');
const version = readdirSync(herramientas)
  .filter((nombre) => /^\d+\.\d+\.\d+$/.test(nombre))
  .sort((a, b) => a.localeCompare(b, 'en', { numeric: true }))
  .at(-1);
const ejecutar = (nombre, ...argumentos) =>
  execFileSync(join(herramientas, version, nombre), argumentos, { encoding: 'utf8' });

const datos = ejecutar('aapt2', 'dump', 'badging', apk);
exigir(
  datos.includes(`package: name='${identifier}'`),
  'El identificador no es el esperado',
);
const { version: esperadaEnApp } = JSON.parse(
  readFileSync(join(raiz, '../../package.json'), 'utf8'),
);
exigir(
  datos.includes(`versionName='${esperadaEnApp}'`),
  `El APK no es la versión ${esperadaEnApp}`,
);
exigir(!datos.includes('application-debuggable'), 'El APK permite depuración');
exigir(/native-code: 'arm64-v8a'\s/.test(datos), 'El APK no es solo para arm64');
const pedidos = [...datos.matchAll(/uses-permission[^:]*: name='([^']+)'/g)]
  .map(([, permiso]) => permiso)
  .filter((permiso) => permiso !== propio)
  .sort();
exigir(
  JSON.stringify([...new Set(pedidos)]) === JSON.stringify(PERMISOS),
  `Los permisos cambiaron: ${pedidos.join(', ')}`,
);

const firma = ejecutar('apksigner', 'verify', '--print-certs', apk);
const huella = /certificate SHA-256 digest: ([0-9a-f]{64})/.exec(firma)?.[1];
exigir(huella, 'El APK no está firmado');
const esperada = (process.env.HUELLA_ESPERADA ?? '')
  .replaceAll(':', '')
  .toLowerCase()
  .trim();
exigir(
  esperada === '' || esperada === huella,
  'La clave de firma cambió: este APK no se instalaría encima del anterior',
);

copyFileSync(apk, process.argv[2]);
const resumen = [
  `- Versión: ${/versionName='([^']+)'/.exec(datos)?.[1]} (${/versionCode='(\d+)'/.exec(datos)?.[1]})`,
  `- Permisos: ${pedidos.join(', ')}`,
  `- Huella SHA-256 de la firma: \`${huella}\``,
  esperada === '' ? '- Guarda esa huella en la variable `ANDROID_HUELLA_FIRMA`.' : '',
].join('\n');
console.log(resumen);
if (process.env.GITHUB_STEP_SUMMARY) {
  appendFileSync(process.env.GITHUB_STEP_SUMMARY, `${resumen}\n`);
}

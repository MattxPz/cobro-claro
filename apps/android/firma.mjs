import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { leerHuella } from './huella.mjs';

const ALIAS = process.env.ANDROID_KEY_ALIAS ?? 'cobro-claro';
const PKCS12 = 0x30;
const carpeta = mkdtempSync(join(tmpdir(), 'firma-'));
const archivo = join(carpeta, 'firma.p12');

function terminar(mensaje) {
  rmSync(carpeta, { recursive: true, force: true });
  console.error(`::error::${mensaje}`);
  process.exit(1);
}

function keytool(orden, clave) {
  const { error, status, stdout } = spawnSync(
    'keytool',
    [
      '-J-Duser.language=en',
      orden,
      '-keystore',
      archivo,
      '-alias',
      ALIAS,
      '-storepass:env',
      'CLAVE',
    ],
    { env: { ...process.env, CLAVE: clave } },
  );
  if (error) {
    terminar(`No se pudo ejecutar keytool: ${error.message}`);
  }
  return { bien: status === 0, salida: stdout };
}

const { ANDROID_KEYSTORE_BASE64: texto = '', ANDROID_KEYSTORE_PASSWORD: clave = '' } =
  process.env;
if (texto.trim() === '' || clave === '') {
  terminar(
    'Faltan ANDROID_KEYSTORE_BASE64 o ANDROID_KEYSTORE_PASSWORD en los secretos del repositorio',
  );
}

const limpio = texto.replace(/\s/g, '');
const contenido = Buffer.from(limpio, 'base64');
if (contenido.toString('base64') !== limpio || contenido[0] !== PKCS12) {
  terminar(
    'ANDROID_KEYSTORE_BASE64 no contiene la clave de firma. Debe ser el archivo .p12 en base64: un texto largo que empieza por MII, no la huella ni la contraseña',
  );
}
writeFileSync(archivo, contenido, { mode: 0o600 });

const { bien, salida } = keytool('-certreq', clave);
if (!bien) {
  const motivo = salida.toString();
  if (/password was incorrect/i.test(motivo)) {
    const sinBordes = clave.trim();
    terminar(
      sinBordes !== clave && keytool('-certreq', sinBordes).bien
        ? 'ANDROID_KEYSTORE_PASSWORD tiene un espacio o un salto de línea de más al principio o al final. Vuelve a guardarla sin él'
        : 'ANDROID_KEYSTORE_PASSWORD no es la contraseña del archivo guardado en ANDROID_KEYSTORE_BASE64',
    );
  }
  terminar(
    /does not exist/i.test(motivo)
      ? `El archivo de ANDROID_KEYSTORE_BASE64 no tiene una clave con el alias ${ALIAS}`
      : 'El archivo de ANDROID_KEYSTORE_BASE64 está incompleto o dañado. Vuelve a copiarlo entero',
  );
}

const huella = createHash('sha256')
  .update(keytool('-exportcert', clave).salida)
  .digest('hex');
let esperada = '';
try {
  esperada = leerHuella(process.env.HUELLA_ESPERADA);
} catch (causa) {
  terminar(causa.message);
}
if (esperada !== '' && esperada !== huella) {
  terminar(
    `La huella de la clave es ${huella}, pero ANDROID_HUELLA_FIRMA dice otra. Si aún no has publicado ningún APK, corrige la variable; si ya lo hiciste, usa la clave anterior`,
  );
}
rmSync(carpeta, { recursive: true, force: true });
console.log(`La clave y la contraseña funcionan. Huella SHA-256: ${huella}`);

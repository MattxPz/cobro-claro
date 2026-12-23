import { copyFileSync, cpSync, existsSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const raiz = import.meta.dirname;
const proyecto = join(process.argv[2] ?? join(raiz, 'gen/android'), 'app');
const principal = join(proyecto, 'src/main');

if (!existsSync(principal)) {
  throw new Error(`No existe el proyecto de Android en ${proyecto}`);
}

function cambiar(ruta, marca, buscado, nuevo) {
  const archivo = join(proyecto, ruta);
  const texto = readFileSync(archivo, 'utf8');
  if (texto.includes(marca)) {
    return;
  }
  const partes = texto.split(buscado);
  if (partes.length !== 2) {
    throw new Error(`La plantilla de Tauri cambió: revisa «${buscado}» en ${ruta}`);
  }
  writeFileSync(archivo, partes.join(nuevo));
}

cpSync(join(raiz, 'recursos'), join(principal, 'res'), { recursive: true });
copyFileSync(join(raiz, 'cobro-claro.pro'), join(proyecto, 'cobro-claro.pro'));

cambiar(
  'build.gradle.kts',
  'signingConfigs {',
  '    buildTypes {\n',
  `    signingConfigs {
        create("release") {
            storeFile = System.getenv("ANDROID_KEYSTORE_FILE")?.let { file(it) }
            storePassword = System.getenv("ANDROID_KEYSTORE_PASSWORD")
            keyAlias = System.getenv("ANDROID_KEY_ALIAS")
            keyPassword = System.getenv("ANDROID_KEYSTORE_PASSWORD")
        }
    }
    buildTypes {
`,
);
cambiar(
  'build.gradle.kts',
  'signingConfig = signingConfigs',
  '        getByName("release") {\n',
  `        getByName("release") {
            signingConfig = signingConfigs.getByName("release")
`,
);
cambiar(
  'src/main/AndroidManifest.xml',
  'android:allowBackup',
  '    <application\n',
  `    <application
        android:allowBackup="false"
        android:fullBackupContent="false"
        android:dataExtractionRules="@xml/sin_respaldo"
`,
);
cambiar(
  'src/main/AndroidManifest.xml',
  'android:roundIcon',
  '        android:icon="@mipmap/ic_launcher"\n',
  `        android:icon="@mipmap/ic_launcher"
        android:roundIcon="@mipmap/ic_launcher_round"
`,
);
for (const carpeta of ['values', 'values-night']) {
  cambiar(
    `src/main/res/${carpeta}/themes.xml`,
    'android:windowBackground',
    '    </style>',
    `        <item name="android:windowBackground">@color/cobro_fondo</item>
    </style>`,
  );
}

console.log(`Proyecto de Android ajustado en ${proyecto}`);

import { createHash } from 'node:crypto';
import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join, relative, sep } from 'node:path';
import type { Plugin } from 'vite';
import { leerServidor } from './src/correo/direccion.ts';
import { ORIGENES_DE_TASAS } from './src/tasas/origenes.ts';
import { textos } from './src/textos.ts';

const COLOR_PANEL = '#f2822e';
const COLOR_FONDO = '#f7f9f9';
const LICENCIA_DE_LA_FUENTE = 'src/estilos/fuentes/OFL-overpass.txt';

const paraAndroid = process.env['TAURI_ENV_PLATFORM'] === 'android';

const conexiones = (servidorDeCorreo: string | null) => [
  "'self'",
  ...(paraAndroid ? ['ipc:', 'http://ipc.localhost'] : []),
  ...ORIGENES_DE_TASAS,
  ...(servidorDeCorreo ? [servidorDeCorreo] : []),
];

const politica = (servidorDeCorreo: string | null) =>
  [
    "default-src 'none'",
    "script-src 'self' 'wasm-unsafe-eval'",
    "style-src 'self'",
    "img-src 'self'",
    "font-src 'self'",
    "manifest-src 'self'",
    "worker-src 'self'",
    `connect-src ${conexiones(servidorDeCorreo).join(' ')}`,
    "base-uri 'none'",
    "form-action 'none'",
  ].join('; ');

const manifiesto = {
  name: textos.titulo,
  short_name: textos.titulo,
  description: textos.descripcion,
  lang: 'es',
  start_url: './',
  scope: './',
  display: 'standalone',
  background_color: COLOR_FONDO,
  theme_color: COLOR_PANEL,
  categories: ['finance'],
  icons: [
    { src: 'iconos/icono.svg', sizes: 'any', type: 'image/svg+xml' },
    { src: 'iconos/icono-192.png', sizes: '192x192', type: 'image/png' },
    { src: 'iconos/icono-512.png', sizes: '512x512', type: 'image/png' },
    {
      src: 'iconos/icono-512.png',
      sizes: '512x512',
      type: 'image/png',
      purpose: 'maskable',
    },
  ],
};

function listar(carpeta: string): string[] {
  return readdirSync(carpeta, { recursive: true, withFileTypes: true })
    .filter((entrada) => entrada.isFile())
    .map((entrada) =>
      relative(carpeta, join(entrada.parentPath, entrada.name)).split(sep).join('/'),
    )
    .filter((archivo) => archivo !== 'sw.js')
    .sort();
}

export function instalable(): Plugin {
  let raiz = '';
  let salida = '';
  let plantilla = '';
  let servidorDeCorreo: string | null = null;
  return {
    name: 'instalable',
    apply: 'build',
    configResolved(configuracion) {
      raiz = configuracion.root;
      salida = join(configuracion.root, configuracion.build.outDir);
      plantilla = join(configuracion.root, 'sw.js');
      servidorDeCorreo = leerServidor(
        configuracion.env['VITE_SERVIDOR_CORREO'] as string | undefined,
      );
    },
    transformIndexHtml: () => [
      {
        tag: 'meta',
        attrs: {
          'http-equiv': 'Content-Security-Policy',
          content: politica(servidorDeCorreo),
        },
        injectTo: 'head-prepend',
      },
      ...(paraAndroid
        ? []
        : [
            {
              tag: 'link',
              attrs: { rel: 'manifest', href: './manifest.webmanifest' },
              injectTo: 'head' as const,
            },
          ]),
    ],
    generateBundle() {
      this.emitFile({
        type: 'asset',
        fileName: 'licencias/OFL-overpass.txt',
        source: readFileSync(join(raiz, LICENCIA_DE_LA_FUENTE)),
      });
      if (paraAndroid) {
        return;
      }
      this.emitFile({
        type: 'asset',
        fileName: 'manifest.webmanifest',
        source: JSON.stringify(manifiesto),
      });
    },
    closeBundle() {
      if (paraAndroid) {
        return;
      }
      const archivos = listar(salida);
      const codigo = readFileSync(plantilla, 'utf8');
      const huella = createHash('sha256').update(codigo);
      archivos.forEach((archivo) => {
        huella.update(archivo).update(readFileSync(join(salida, archivo)));
      });
      writeFileSync(
        join(salida, 'sw.js'),
        codigo
          .replace('__VERSION__', huella.digest('hex').slice(0, 12))
          .replace('__ARCHIVOS__', JSON.stringify(archivos)),
      );
    },
  };
}

import { readFile } from 'node:fs/promises';
import { createServer, type Server } from 'node:http';
import type { AddressInfo } from 'node:net';
import { extname, join, normalize } from 'node:path';
import { expect, test } from '@playwright/test';

const RAIZ = join(import.meta.dirname, '../dist');
const SUBRUTA = '/cobro-claro/';
const HOY = '2026-12-08T10:00:00-05:00';
const TIPOS: Record<string, string> = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript',
  '.css': 'text/css',
  '.wasm': 'application/wasm',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
  '.woff2': 'font/woff2',
  '.webmanifest': 'application/manifest+json',
};

test.use({ serviceWorkers: 'allow' });

let servidor: Server;
let direccion: string;
let faltantes: string[];
let publicada: number;

test.beforeEach(async ({ context, page }) => {
  faltantes = [];
  publicada = 1;
  servidor = createServer((peticion, respuesta) => {
    const { pathname } = new URL(peticion.url ?? '/', 'http://localhost');
    const archivo = normalize(pathname.slice(SUBRUTA.length) || 'index.html');
    const responder = async () => {
      if (!pathname.startsWith(SUBRUTA)) {
        throw new Error(pathname);
      }
      const contenido = await readFile(join(RAIZ, archivo));
      respuesta.writeHead(200, {
        'content-type': TIPOS[extname(archivo)] ?? 'application/octet-stream',
        'cache-control': 'max-age=600',
      });
      respuesta.end(
        archivo === 'sw.js'
          ? contenido.toString().replace('${PREFIJO}', `$&${publicada}`)
          : contenido,
      );
    };
    responder().catch(() => {
      faltantes.push(pathname);
      respuesta.writeHead(404).end();
    });
  });
  await new Promise<void>((listo) => servidor.listen(0, 'localhost', listo));
  direccion = `http://localhost:${(servidor.address() as AddressInfo).port}${SUBRUTA}`;
  await context.route(/dolarapi\.com/, (ruta) =>
    ruta.fulfill({
      json: { nombre: 'TRM', valor: 4000, fechaActualizacion: HOY },
      headers: { 'access-control-allow-origin': '*' },
    }),
  );
  await page.clock.setFixedTime(new Date(HOY));
});

function apagar(): Promise<void> {
  return new Promise((listo) => {
    servidor.close(() => listo());
    servidor.closeAllConnections();
  });
}

test.afterEach(async () => {
  if (servidor.listening) {
    await apagar();
  }
});

test('en una subruta se instala y funciona con el servidor apagado', async ({
  page,
  context,
}) => {
  const problemas: string[] = [];
  page.on('console', (mensaje) => {
    if (mensaje.type() === 'error') {
      problemas.push(mensaje.text());
    }
  });
  page.on('pageerror', (error) => problemas.push(error.message));
  await page.goto(direccion);
  await page.getByRole('button', { name: 'Continuar' }).click();
  await page.getByLabel('Nombre').fill('Cine en Casa');
  await page.getByLabel('Precio', { exact: true }).fill('10');
  await page.getByLabel('Moneda').selectOption('USD');
  await page.getByLabel('Fecha del primer cobro').fill('2026-12-09');
  await page.getByRole('button', { name: 'Guardar' }).click();
  const titular = page.getByRole('heading', { level: 1 });
  await expect(titular).toHaveText(/47\.600/);

  const manifiesto = await page.evaluate(async () => {
    const enlace = document.querySelector<HTMLLinkElement>('link[rel=manifest]');
    const url = enlace?.href ?? '';
    const datos = (await (await fetch(url)).json()) as {
      start_url: string;
      scope: string;
      icons: { src: string }[];
    };
    const estados = await Promise.all(
      datos.icons.map(async ({ src }) => (await fetch(new URL(src, url))).status),
    );
    return {
      inicio: new URL(datos.start_url, url).pathname,
      alcance: new URL(datos.scope, url).pathname,
      estados,
    };
  });
  expect(manifiesto).toEqual({
    inicio: SUBRUTA,
    alcance: SUBRUTA,
    estados: [200, 200, 200, 200],
  });

  await page.evaluate(() => navigator.serviceWorker.ready.then(() => undefined));
  expect(faltantes).toEqual([]);
  expect(problemas).toEqual([]);
  await apagar();
  await context.setOffline(true);
  await page.close();

  const otra = await context.newPage();
  await otra.clock.setFixedTime(new Date(HOY));
  await otra.goto(direccion);
  await expect(otra.getByRole('heading', { level: 1 })).toHaveText(/47\.600/);
  await expect(otra.getByText('Sin internet.')).toBeVisible();
  await expect(otra.getByRole('heading', { level: 1 })).toHaveCSS(
    'font-family',
    /Overpass/,
  );
  expect(await otra.evaluate(() => document.fonts.check('16px Overpass'))).toBe(true);
  await otra.getByRole('link', { name: 'Agregar', exact: true }).click();
  await otra.getByLabel('Nombre').fill('Sin Red');
  await otra.getByLabel('Precio', { exact: true }).fill('5.000');
  await otra.getByRole('button', { name: 'Guardar' }).click();
  await expect(otra.getByText('Guardado.')).toBeVisible();
  await otra.reload();
  await otra.getByRole('link', { name: 'Gastos' }).click();
  await expect(otra.getByRole('link', { name: /Sin Red/ })).toBeVisible();
});

test('avisa de una versión nueva y solo actualiza cuando la persona quiere', async ({
  page,
}) => {
  const cachesGuardadas = () => page.evaluate(() => caches.keys());
  await page.goto(direccion);
  await page.getByRole('button', { name: 'Saltar por ahora' }).click();
  await expect(page.getByRole('link', { name: 'Agregar suscripción' })).toBeVisible();
  await page.evaluate(() => navigator.serviceWorker.ready.then(() => undefined));
  await expect
    .poll(() => page.evaluate(() => !!navigator.serviceWorker.controller))
    .toBe(true);
  const aviso = page.getByText('Hay una versión nueva.');
  await expect(aviso).toHaveCount(0);

  publicada = 2;
  await page.reload();
  await expect(aviso).toBeVisible();
  expect(await cachesGuardadas()).toHaveLength(2);
  await page.getByRole('button', { name: 'Después' }).click();
  await expect(aviso).toHaveCount(0);

  await page.reload();
  await expect(aviso).toBeVisible();
  const recarga = page.waitForEvent('load');
  await page.getByRole('button', { name: 'Actualizar' }).click();
  await recarga;
  await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
  await expect.poll(cachesGuardadas).toHaveLength(1);
  await expect(aviso).toHaveCount(0);
});

test('la política de contenido bloquea conexiones ajenas', async ({ page }) => {
  await page.goto(direccion);
  await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
  const resultado = await page.evaluate(async () => {
    const intentar = (url: string) =>
      fetch(url).then(
        () => 'permitida',
        () => 'bloqueada',
      );
    const guion = document.createElement('script');
    guion.textContent = 'window.inyectado = true';
    document.body.append(guion);
    return [
      await intentar('https://example.com/'),
      await intentar('https://co.dolarapi.com/v1/trm'),
      'inyectado' in window,
    ];
  });
  expect(resultado).toEqual(['bloqueada', 'permitida', false]);
});

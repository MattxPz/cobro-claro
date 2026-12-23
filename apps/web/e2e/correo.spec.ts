import { expect, test, type Page } from '@playwright/test';
import { agregar, empezar } from './apoyo';

test.describe.configure({ mode: 'default' });
test.use({ baseURL: 'http://localhost:4174', timezoneId: 'America/Bogota' });

interface Correo {
  to: string[];
  subject: string;
  text: string;
}

const enDias = (dias: number) =>
  new Date(Date.now() + dias * 86_400_000).toISOString().slice(0, 10);

async function correosPara(direccion: string): Promise<Correo[]> {
  const respuesta = await fetch('http://localhost:4176/correos');
  return ((await respuesta.json()) as Correo[]).filter(({ to }) => to[0] === direccion);
}

function enlace(correo: Correo | undefined, ruta: string): string {
  return correo?.text.match(new RegExp(`http://\\S+/${ruta}\\?clave=[\\w-]+`))?.[0] ?? '';
}

async function entrar(page: Page): Promise<void> {
  await page.route(/dolarapi\.com/, (ruta) =>
    ruta.fulfill({
      json: { nombre: 'TRM', valor: 4000, fechaActualizacion: new Date().toISOString() },
      headers: { 'access-control-allow-origin': '*' },
    }),
  );
  await page.goto('/');
  await empezar(page);
  await agregar(page, 'Cine en Casa', '10', enDias(10));
  await expect(page.getByRole('heading', { level: 1 })).toContainText('te cobran');
  await page.goto('/#/ajustes');
}

test('sin servidor configurado no aparece la opción de correo', async ({ page }) => {
  await page.goto('http://localhost:4173/');
  await page.getByRole('button', { name: 'Saltar por ahora' }).click();
  await page.goto('http://localhost:4173/#/ajustes');
  await expect(page.getByRole('heading', { name: 'Avisos', exact: true })).toBeVisible();
  await expect(page.getByLabel('Correo')).toHaveCount(0);
  await expect(page.getByLabel('Notificación del teléfono')).toHaveCount(0);
});

test('activa, confirma, recibe el aviso y se da de baja con el enlace', async ({
  page,
  context,
}) => {
  const direccion = `ana${Date.now()}@example.com`;
  await entrar(page);
  const opcion = page.getByRole('checkbox', { name: 'Correo', exact: true });
  await expect(opcion).not.toBeChecked();
  await expect(page.getByLabel('Notificación del teléfono')).toHaveCount(0);
  await opcion.check();
  await expect(page.getByText('Tu zona horaria: America/Bogota.')).toBeVisible();
  await page.getByText('Ver qué avisos se envían').click();
  await expect(
    page.getByRole('listitem').filter({ hasText: 'Cine en Casa' }),
  ).toHaveCount(2);

  await page.getByRole('button', { name: 'Enviarme la confirmación' }).click();
  await expect(page.getByText('Escribe un correo completo')).toBeVisible();
  await expect(page.getByLabel('Tu correo')).toBeFocused();
  await page.getByLabel('Tu correo').fill(direccion);
  await page.getByRole('button', { name: 'Enviarme la confirmación' }).click();
  await expect(page.getByText(`Falta confirmar ${direccion}.`)).toBeVisible();

  await expect.poll(async () => (await correosPara(direccion)).length).toBe(1);
  const [confirmacion] = await correosPara(direccion);
  const buzon = await context.newPage();
  await buzon.goto(enlace(confirmacion, 'confirmar'));
  await buzon.getByRole('button', { name: 'Confirmar y recibir avisos' }).click();
  await expect(buzon.getByRole('heading')).toHaveText('Listo, avisos activados');
  await page.bringToFront();
  await expect(page.getByText(`Los avisos llegan a ${direccion}.`)).toBeVisible({
    timeout: 12_000,
  });

  await fetch(`http://localhost:4176/tarea?momento=${enDias(9)}T13:00:00Z`);
  const recibido = (await correosPara(direccion)).at(-1);
  expect(recibido?.subject).toBe('Mañana te cobran Cine en Casa');
  expect(JSON.stringify(await correosPara(direccion))).not.toMatch(/USD|COP|\$/);

  await buzon.goto(enlace(recibido, 'baja'));
  await buzon.getByRole('button', { name: 'Darme de baja' }).click();
  await expect(buzon.getByRole('heading')).toHaveText('Listo, no recibirás más avisos');
  await page.getByRole('checkbox', { name: 'Cine en Casa' }).uncheck();
  await expect(page.getByText('Este dispositivo ya no envía avisos')).toBeVisible();
  await expect(opcion).not.toBeChecked();
});

test('la copia no lleva el correo y borrar todo también borra el servidor', async ({
  page,
}) => {
  const direccion = `beto${Date.now()}@example.com`;
  await entrar(page);
  await page.getByRole('checkbox', { name: 'Correo', exact: true }).check();
  await page.getByLabel('Tu correo').fill(direccion);
  await page.getByRole('button', { name: 'Enviarme la confirmación' }).click();
  await expect(page.getByText(`Falta confirmar ${direccion}.`)).toBeVisible();

  const [descarga] = await Promise.all([
    page.waitForEvent('download'),
    page.getByRole('button', { name: 'Exportar copia' }).click(),
  ]);
  const flujo = await descarga.createReadStream();
  const partes: Buffer[] = [];
  for await (const parte of flujo) {
    partes.push(parte as Buffer);
  }
  expect(Buffer.concat(partes).toString()).not.toContain(direccion);

  const borrado = page.waitForResponse(
    (respuesta) =>
      respuesta.url().endsWith('/registro') && respuesta.request().method() === 'DELETE',
  );
  await page.getByRole('button', { name: 'Borrar todos los datos' }).click();
  await expect(page.getByRole('dialog')).toContainText('te damos de baja');
  await page.getByRole('button', { name: 'Borrar todo', exact: true }).click();
  expect((await borrado).status()).toBe(204);
  expect(await page.evaluate(() => localStorage.length)).toBe(0);
});

test('explica cuando no hay cupo y reintenta la baja sin internet', async ({ page }) => {
  await entrar(page);
  await page.route('**/registro', (ruta) =>
    ruta.fulfill({
      status: 503,
      json: { error: 'sin_cupo' },
      headers: { 'access-control-allow-origin': 'http://localhost:4174' },
    }),
  );
  await page.getByRole('checkbox', { name: 'Correo', exact: true }).check();
  await page.getByLabel('Tu correo').fill('caro@example.com');
  await page.getByRole('button', { name: 'Enviarme la confirmación' }).click();
  await expect(page.getByRole('alert')).toContainText('cerca de su límite');
  await page.unroute('**/registro');

  await page.getByLabel('Tu correo').fill(`caro${Date.now()}@example.com`);
  await page.getByRole('button', { name: 'Enviarme la confirmación' }).click();
  await expect(page.getByText('Falta confirmar')).toBeVisible();
  await page.route('**/registro', (ruta) => ruta.abort());
  await page.getByRole('checkbox', { name: 'Correo', exact: true }).uncheck();
  await expect(page.getByText('Falta borrar tus datos del servidor')).toBeVisible();
  await page.unroute('**/registro');
  await page.reload();
  await expect
    .poll(() => page.evaluate(() => localStorage.length), { timeout: 10_000 })
    .toBe(0);
  await expect(page.getByText('Falta borrar tus datos del servidor')).toHaveCount(0);
});

test('en 360 px y con el texto al doble nada se sale', async ({ page }) => {
  await entrar(page);
  await page.getByRole('checkbox', { name: 'Correo', exact: true }).check();
  await page.getByText('Ver qué avisos se envían').click();
  await page.evaluate(() => (document.documentElement.style.fontSize = '200%'));
  const sobra = await page.evaluate(
    () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
  );
  expect(sobra).toBeLessThanOrEqual(0);
});

test('con los datos dañados, borrar todo también da de baja el correo', async ({
  page,
}) => {
  const direccion = `dani${Date.now()}@example.com`;
  await entrar(page);
  await page.getByRole('checkbox', { name: 'Correo', exact: true }).check();
  await page.getByLabel('Tu correo').fill(direccion);
  await page.getByRole('button', { name: 'Enviarme la confirmación' }).click();
  await expect(page.getByText(`Falta confirmar ${direccion}.`)).toBeVisible();
  await page.evaluate(
    () =>
      new Promise<void>((resolver) => {
        const peticion = indexedDB.open('cobro-claro', 1);
        peticion.onsuccess = () => {
          const transaccion = peticion.result.transaction('documento', 'readwrite');
          transaccion.objectStore('documento').put({ version: 3, datos: {} }, 'actual');
          transaccion.oncomplete = () => {
            peticion.result.close();
            resolver();
          };
        };
      }),
  );
  await page.reload();
  const borrado = page.waitForResponse(
    (respuesta) => respuesta.request().method() === 'DELETE',
  );
  await page.getByRole('button', { name: 'Borrar todos los datos' }).click();
  await expect(page.getByRole('dialog')).toContainText('te damos de baja');
  await page.getByRole('button', { name: 'Borrar todo', exact: true }).click();
  expect((await borrado).status()).toBe(204);
  await expect.poll(() => page.evaluate(() => localStorage.length)).toBe(0);
});

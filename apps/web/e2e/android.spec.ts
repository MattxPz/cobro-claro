import { expect, test, type Page } from '@playwright/test';
import { agregar, copia, empezar, importar, preparar } from './apoyo';

interface Nativa {
  id: number;
  title: string;
  body: string;
  channelId: string;
  visibility: number;
  sourceJson: string;
  schedule?: { at: { date: string; allowWhileIdle: boolean } };
}

interface Simulador {
  permiso: boolean | null;
  concede: boolean;
  avisos: Nativa[];
  enviadas: Nativa[];
  ordenes: string[];
  archivos: string[];
  volver: (() => void) | null;
}

type ConSimulador = typeof globalThis & { simulador: Simulador };

async function simular(page: Page, concede = true): Promise<void> {
  await page.addInitScript((acepta) => {
    const guardado = sessionStorage.getItem('simulador');
    const simulador: Simulador = guardado
      ? { ...(JSON.parse(guardado) as Simulador), ordenes: [], volver: null }
      : {
          permiso: null,
          concede: acepta,
          avisos: [],
          enviadas: [],
          ordenes: [],
          archivos: [],
          volver: null,
        };
    const llamadas = new Map<number, (dato: unknown) => void>();
    let siguiente = 0;
    const responder = (orden: string, datos: Record<string, unknown> | Uint8Array) => {
      simulador.ordenes.push(orden);
      const argumentos = datos as Record<string, unknown>;
      switch (orden) {
        case 'plugin:notification|is_permission_granted':
          return simulador.permiso;
        case 'plugin:notification|request_permission':
          simulador.permiso = simulador.concede;
          return simulador.permiso ? 'granted' : 'denied';
        case 'plugin:notification|get_pending':
          return simulador.avisos.map((aviso) => JSON.parse(aviso.sourceJson) as unknown);
        case 'plugin:notification|cancel': {
          const ids = argumentos?.['notifications'] as number[] | undefined;
          simulador.avisos = ids
            ? simulador.avisos.filter(({ id }) => !ids.includes(id))
            : [];
          return null;
        }
        case 'plugin:notification|batch':
          for (const aviso of argumentos['notifications'] as Nativa[]) {
            if (aviso.schedule) {
              simulador.avisos = simulador.avisos.filter(({ id }) => id !== aviso.id);
              simulador.avisos.push(aviso);
            } else {
              simulador.enviadas.push(aviso);
            }
          }
          return [];
        case 'plugin:dialog|save':
          return 'content://documento/1';
        case 'plugin:fs|write_text_file':
          simulador.archivos.push(new TextDecoder().decode(datos as Uint8Array));
          return null;
        case 'plugin:app|register_listener': {
          const canal = argumentos['handler'] as { id: number };
          simulador.volver = () =>
            llamadas.get(canal.id)?.({ index: 0, message: { canGoBack: true } });
          return null;
        }
        case 'plugin:app|remove_listener':
          simulador.volver = null;
          return null;
        default:
          return null;
      }
    };
    Object.assign(globalThis, {
      isTauri: true,
      simulador,
      __TAURI_INTERNALS__: {
        transformCallback: (llamada: (dato: unknown) => void) => {
          siguiente += 1;
          llamadas.set(siguiente, llamada);
          return siguiente;
        },
        unregisterCallback: (id: number) => llamadas.delete(id),
        invoke: async (orden: string, datos: Record<string, unknown>) => {
          const respuesta = responder(orden, datos);
          sessionStorage.setItem('simulador', JSON.stringify(simulador));
          return respuesta;
        },
      },
    });
  }, concede);
}

const leer = <C extends keyof Simulador>(page: Page, campo: C) =>
  page.evaluate(
    (nombre) => (globalThis as ConSimulador).simulador[nombre],
    campo,
  ) as Promise<Simulador[C]>;

async function conSuscripcion(page: Page, concede = true): Promise<void> {
  await simular(page, concede);
  await preparar(page);
  await empezar(page);
  await agregar(page, 'Cine en Casa', '10', '2026-12-20');
  await expect(page.getByRole('heading', { level: 1 })).toContainText('te cobran');
}

test('pide permiso solo al activar, programa sin montos y evita duplicados', async ({
  page,
}) => {
  await conSuscripcion(page);
  expect(await leer(page, 'ordenes')).not.toContain(
    'plugin:notification|request_permission',
  );
  await page.getByRole('link', { name: 'Configurar los avisos' }).click();
  await page.getByRole('button', { name: 'Activar avisos' }).click();
  await expect(
    page.getByText('2 avisos programados para los próximos 60 días.'),
  ).toBeVisible();

  const [primero] = await leer(page, 'avisos');
  expect(primero).toMatchObject({
    title: 'Mañana te cobran Cine en Casa',
    channelId: 'cobros',
    visibility: 0,
    schedule: { at: { allowWhileIdle: true } },
  });
  expect(primero?.body).not.toMatch(/\d{2}\.\d{3}|USD|\$/);
  expect(JSON.parse(primero?.sourceJson ?? '')).toMatchObject({ id: primero?.id });

  await page.getByLabel('Una semana antes').check();
  await expect(page.getByText('4 avisos programados')).toBeVisible();
  await page.getByLabel('Mostrar el monto en el aviso').check();
  await expect
    .poll(async () => (await leer(page, 'avisos')).map(({ body }) => body).join())
    .toContain('47.600');
  await page.reload();
  await expect(page.getByText('4 avisos programados')).toBeVisible();
  const ids = (await leer(page, 'avisos')).map(({ id }) => id);
  expect(new Set(ids).size).toBe(4);

  await page.getByLabel('Cine en Casa').uncheck();
  await expect(page.getByText('No hay avisos para los próximos 60 días.')).toBeVisible();
  expect(await leer(page, 'avisos')).toEqual([]);
  await page.getByRole('button', { name: 'Enviar una prueba' }).click();
  await expect.poll(async () => (await leer(page, 'enviadas')).length).toBe(1);
});

test('si se rechaza el permiso, explica cómo activarlo y no programa nada', async ({
  page,
}) => {
  await conSuscripcion(page, false);
  await page.goto('/#/avisos');
  await page.getByRole('button', { name: 'Activar avisos' }).click();
  await expect(page.getByRole('alert')).toContainText('abre los ajustes del teléfono');
  expect(await leer(page, 'avisos')).toEqual([]);
});

test('eliminar una suscripción o los datos cancela sus avisos', async ({ page }) => {
  await conSuscripcion(page);
  await page.goto('/#/avisos');
  await page.getByRole('button', { name: 'Activar avisos' }).click();
  await expect(page.getByText('2 avisos programados')).toBeVisible();
  await page.goto('/#/ajustes');
  await page.getByRole('button', { name: 'Borrar todos los datos' }).click();
  await page.getByRole('button', { name: 'Borrar todo', exact: true }).click();
  await expect.poll(async () => (await leer(page, 'avisos')).length).toBe(0);
});

test('exporta con el selector de archivos y vuelve a importar', async ({ page }) => {
  await conSuscripcion(page);
  await page.goto('/#/ajustes');
  await page.getByRole('button', { name: 'Exportar copia' }).click();
  await expect(page.getByText('Copia descargada.')).toBeVisible();
  const [texto = ''] = await leer(page, 'archivos');
  expect(texto).toContain('Cine en Casa');
  await importar(page, texto);
  await expect(page.getByRole('dialog')).toContainText('1 suscripción');
});

test('el botón de volver cierra primero el diálogo abierto', async ({ page }) => {
  await conSuscripcion(page);
  await page.goto('/#/ajustes');
  await page.getByRole('button', { name: 'Borrar todos los datos' }).click();
  await expect(page.getByRole('dialog')).toBeVisible();
  await expect
    .poll(() =>
      page.evaluate(() => (globalThis as ConSimulador).simulador.volver !== null),
    )
    .toBe(true);
  await page.evaluate(() => (globalThis as ConSimulador).simulador.volver?.());
  await expect(page.getByRole('dialog')).toHaveCount(0);
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Ajustes');
  await expect.poll(async () => await leer(page, 'volver')).toBeNull();
});

test('con el texto al doble de tamaño nada se sale de la pantalla', async ({ page }) => {
  await simular(page);
  await preparar(page);
  await empezar(page);
  await importar(page, copia(9));
  await page.getByRole('button', { name: 'Reemplazar' }).click();
  await expect(page.getByText('Copia restaurada.')).toBeVisible();
  await page.evaluate(() => (document.documentElement.style.fontSize = '200%'));
  for (const ruta of [
    '',
    'gastos',
    'compartidas',
    'ajustes',
    'avisos',
    'agregar',
    'suscripcion/s0',
    'suscripcion/s0/compartir',
  ]) {
    await page.goto(`/#/${ruta}`);
    await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
    const sobra = await page.evaluate(
      () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
    );
    expect(sobra, ruta).toBeLessThanOrEqual(0);
  }
});

test('en Ajustes se activa y desactiva la notificación', async ({ page }) => {
  await conSuscripcion(page);
  await page.goto('/#/ajustes');
  const opcion = page.getByLabel('Notificación del teléfono');
  await expect(opcion).not.toBeChecked();
  await expect(page.getByLabel('Correo')).toHaveCount(0);
  await opcion.check();
  await expect.poll(async () => (await leer(page, 'avisos')).length).toBe(2);
  await opcion.uncheck();
  await expect.poll(async () => (await leer(page, 'avisos')).length).toBe(0);
});

test('si se rechaza el permiso en Ajustes, la notificación queda desactivada', async ({
  page,
}) => {
  await conSuscripcion(page, false);
  await page.goto('/#/ajustes');
  await page.getByLabel('Notificación del teléfono').click();
  await expect(page.getByRole('alert')).toContainText('abre los ajustes del teléfono');
  await expect(page.getByLabel('Notificación del teléfono')).not.toBeChecked();
});

test.describe('con servidor de correo', () => {
  test.use({ baseURL: 'http://localhost:4174' });

  test('la notificación y el correo se eligen por separado', async ({ page }) => {
    await conSuscripcion(page);
    await page.goto('/#/ajustes');
    const notificacion = page.getByLabel('Notificación del teléfono');
    const correo = page.getByRole('checkbox', { name: 'Correo', exact: true });
    await notificacion.check();
    await correo.check();
    await expect(page.getByLabel('Tu correo')).toBeVisible();
    await expect(notificacion).toBeChecked();
    await correo.uncheck();
    await expect(page.getByLabel('Tu correo')).toHaveCount(0);
    await expect(notificacion).toBeChecked();
  });
});

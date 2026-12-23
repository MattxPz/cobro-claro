import { expect, test, type Page } from '@playwright/test';
import { agregar, empezar, importar, preparar } from './apoyo';

const compartida = (estado: string, primerCobro: string, deudas: string[]) =>
  JSON.stringify({
    formato: 'cobro-claro',
    version: 3,
    creada: '2026-12-08T10:00:00-05:00',
    datos: {
      preferencias: {
        pais: 'CO',
        moneda: 'COP',
        confirmado: true,
        tema: 'sistema',
        ediciones: {},
        avisos: {
          activos: false,
          dias: [1],
          hora: '09:00',
          excluidas: [],
          mostrar_monto: false,
        },
      },
      registros: [
        {
          incluye_impuestos: true,
          suscripcion: {
            id: 'cine',
            nombre: 'Cine en Casa',
            categoria: 'video',
            precios: [
              { desde: primerCobro, monto: { entero: '2000000' }, moneda: 'COP' },
            ],
            ciclo: { tipo: 'mensual' },
            primer_cobro: primerCobro,
            empezo_como_prueba: false,
            estado,
            participantes: [
              { id: 'yo', nombre: 'Tú' },
              { id: 'ana', nombre: 'Ana' },
            ],
            repartos: [
              {
                desde: primerCobro,
                pagador: 'yo',
                division: { tipo: 'partes_iguales', participantes: ['yo', 'ana'] },
              },
            ],
          },
        },
      ],
      compartidos: deudas.map((fecha) => ({
        suscripcion_id: 'cine',
        fecha,
        moneda: 'COP',
        total: { entero: '2000000' },
        pagador: 'yo',
        partes: [
          {
            participante_id: 'yo',
            monto: { entero: '1000000' },
            pagado: { entero: '1000000' },
          },
          {
            participante_id: 'ana',
            monto: { entero: '1000000' },
            pagado: { entero: fecha === '2026-10-05' ? '400000' : '0' },
          },
        ],
      })),
      tasas: null,
    },
  });

async function restaurar(page: Page, texto: string): Promise<void> {
  await preparar(page);
  await empezar(page);
  await importar(page, texto);
  await page.getByRole('button', { name: 'Reemplazar' }).click();
  await expect(page.getByText('Copia restaurada.')).toBeVisible();
}

async function deudas(page: Page): Promise<string[]> {
  await page.goto('/#/compartidas');
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Compartidas');
  return page.getByText(/^Cine en Casa, cobro del/).allInnerTexts();
}

async function reactivar(page: Page): Promise<void> {
  await page.goto('/#/suscripcion/cine/editar');
  await page.getByText('Más opciones').click();
  await page.getByLabel('Estado').selectOption('Activa');
}

test('reactivar el mismo día de siempre no crea deudas de la pausa', async ({ page }) => {
  await restaurar(page, compartida('pausada', '2026-08-05', ['2026-08-05']));
  await reactivar(page);
  await expect(page.getByLabel(/5 de enero y 5 de febrero/)).toBeChecked();
  await page.getByRole('button', { name: 'Guardar' }).click();
  await expect(page.getByText('martes, 5 de enero de 2027')).toBeVisible();
  expect(await deudas(page)).toEqual(['Cine en Casa, cobro del 5 de agosto']);
});

test('reactivar otro día empieza a contar desde esa fecha', async ({ page }) => {
  await restaurar(page, compartida('cancelada', '2026-08-05', ['2026-08-05']));
  await reactivar(page);
  await page.getByLabel('Otro día').check();
  await page.getByRole('button', { name: 'Guardar' }).click();
  await expect(page.getByText('Elige la fecha en que te cobran de nuevo.')).toBeVisible();
  const vuelta = page.getByLabel('Fecha del cobro con el que vuelve');
  await vuelta.fill('2026-08-05');
  await page.getByRole('button', { name: 'Guardar' }).click();
  await expect(page.getByRole('alert')).toContainText('posterior al último cobro');
  await vuelta.fill('2026-12-07');
  await page.getByRole('button', { name: 'Guardar' }).click();
  await expect(page.getByText('jueves, 7 de enero de 2027')).toBeVisible();
  expect(await deudas(page)).toEqual([
    'Cine en Casa, cobro del 7 de diciembre',
    'Cine en Casa, cobro del 5 de agosto',
  ]);
});

test('corregir el primer cobro mueve las deudas y conserva sus pagos', async ({
  page,
}) => {
  await restaurar(
    page,
    compartida('activa', '2026-10-05', ['2026-10-05', '2026-11-05', '2026-12-05']),
  );
  await page.goto('/#/suscripcion/cine/editar');
  await page.getByLabel('Fecha del primer cobro').fill('2026-10-07');
  await page.getByRole('button', { name: 'Guardar' }).click();
  await expect(page.getByText('jueves, 7 de enero de 2027')).toBeVisible();
  expect(await deudas(page)).toEqual([
    'Cine en Casa, cobro del 7 de diciembre',
    'Cine en Casa, cobro del 7 de noviembre',
    'Cine en Casa, cobro del 7 de octubre',
  ]);
  await expect(page.getByText(/^\$\s6\.000$/)).toBeVisible();
});

test('cancelar conserva en Gastos lo que ya se cobró este mes', async ({ page }) => {
  await restaurar(page, compartida('activa', '2026-12-05', ['2026-12-05']));
  await page.goto('/#/suscripcion/cine/editar');
  await page.getByText('Más opciones').click();
  await page.getByLabel('Estado').selectOption('Cancelada');
  await page.getByRole('button', { name: 'Guardar' }).click();
  await page.goto('/#/gastos');
  const mes = page.locator('.grande').filter({ hasText: 'Se cobra este mes' });
  await expect(mes).toContainText(/20\.000/);
  const mensual = page.locator('.grande').filter({ hasText: 'Equivalente mensual' });
  await expect(mensual).toContainText(/\$\s0/);
});

test('la comisión no se suma a un plan en la moneda propia y admite decimales', async ({
  page,
}) => {
  await preparar(page);
  await empezar(page);
  await page.goto('/#/ajustes');
  const comision = page.getByLabel('Comisión de la tarjeta (%)');
  await comision.fill('3.125');
  await comision.blur();
  await expect(page.getByText('Guardado.')).toBeVisible();
  await expect(comision).toHaveValue('3,125');
  await page.goto('/#/agregar');
  await page.getByLabel('Nombre').fill('Gimnasio');
  await page.getByLabel('Precio', { exact: true }).fill('100000');
  await page.getByLabel('Fecha del primer cobro').fill('2026-12-09');
  await page.getByRole('button', { name: 'Guardar' }).click();
  await expect(page.getByRole('heading', { level: 1 })).toHaveText(/\$\s100\.000$/);
});

test('al pasar la medianoche cambia el día sin tocar nada', async ({ page }) => {
  await page.clock.install({ time: new Date('2026-12-08T23:50:00-05:00') });
  await page.route(/dolarapi\.com/, (ruta) => ruta.abort());
  await page.goto('/');
  await empezar(page);
  await agregar(page, 'Cine', '10', '2026-12-09');
  const titular = page.getByRole('heading', { level: 1 });
  await expect(titular).toContainText('Mañana te cobran');
  await page.clock.fastForward('20:00');
  await expect(titular).toContainText('Hoy te cobran');
});

test('dos pestañas que guardan a la vez conservan ambos cambios', async ({
  page,
  context,
}) => {
  await preparar(page);
  await empezar(page);
  await expect(page.getByLabel('Nombre')).toBeVisible();
  const otra = await context.newPage();
  await preparar(otra);
  const nombres: string[] = [];
  for (const ronda of [1, 2, 3]) {
    for (const [pestana, letra] of [
      [page, 'A'],
      [otra, 'B'],
    ] as const) {
      const nombre = `${letra}${ronda}`;
      nombres.push(nombre);
      await pestana.goto('/#/gastos');
      await pestana.goto('/#/agregar');
      await pestana.getByLabel('Nombre').fill(nombre);
      await pestana.getByLabel('Precio', { exact: true }).fill('10');
    }
    await Promise.all(
      [page, otra].map((pestana) =>
        pestana.evaluate(() => document.querySelector('form')?.requestSubmit()),
      ),
    );
    await expect(page.getByLabel('Nombre')).toHaveCount(0);
    await expect(otra.getByLabel('Nombre')).toHaveCount(0);
  }
  await page.goto('/#/gastos');
  for (const nombre of nombres) {
    await expect(page.getByRole('link', { name: new RegExp(nombre) })).toBeVisible();
  }
});

test('eliminar una suscripción borra también sus deudas', async ({ page }) => {
  await restaurar(page, compartida('activa', '2026-12-05', ['2026-12-05']));
  await page.goto('/#/suscripcion/cine');
  await page.getByRole('button', { name: 'Eliminar suscripción' }).click();
  await page.getByRole('button', { name: 'Eliminar', exact: true }).click();
  await expect(page.getByRole('heading', { level: 1 })).toHaveText(
    'Aún no tienes cobros',
  );
  expect(await deudas(page)).toEqual([]);
});

test('si no se puede eliminar, lo dice y la suscripción sigue', async ({ page }) => {
  await restaurar(page, compartida('activa', '2026-12-05', []));
  await page.goto('/#/suscripcion/cine');
  await page.evaluate(() => {
    IDBObjectStore.prototype.put = () => {
      throw new DOMException('lleno', 'QuotaExceededError');
    };
  });
  await page.getByRole('button', { name: 'Eliminar suscripción' }).click();
  await page.getByRole('button', { name: 'Eliminar', exact: true }).click();
  await expect(page.getByRole('alert')).toContainText('No se guardó el cambio');
  await expect(page.getByText('Es Cine en Casa.')).toBeVisible();
});

test('pide conservar los datos al guardar y entrega la licencia de la tipografía', async ({
  page,
  request,
}) => {
  await page.addInitScript(() => {
    StorageManager.prototype.persisted = () => Promise.resolve(false);
    StorageManager.prototype.persist = () => {
      document.documentElement.dataset['conservar'] = 'si';
      return Promise.resolve(true);
    };
  });
  await preparar(page);
  await empezar(page);
  await agregar(page, 'Cine', '10', '2026-12-20');
  await expect(page.locator('html')).toHaveAttribute('data-conservar', 'si');
  const licencia = await request.get('/licencias/OFL-overpass.txt');
  expect(await licencia.text()).toContain('SIL OPEN FONT LICENSE');
});

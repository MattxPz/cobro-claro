import { readFile } from 'node:fs/promises';
import { expect, test } from '@playwright/test';
import { agregar, copia, empezar, importar, preparar } from './apoyo';

test('agrega la primera suscripción y la conserva al recargar', async ({ page }) => {
  await preparar(page);
  await empezar(page);
  await page.getByLabel('Nombre').fill('netf');
  await page.getByRole('option', { name: /Netflix/ }).click();
  await page.getByLabel('Precio', { exact: true }).fill('10');
  await page.getByLabel('Moneda').selectOption('USD');
  await page.getByLabel('Fecha del primer cobro').fill('2026-12-09');
  await page.getByLabel('Empieza con una prueba gratis').check();
  await page.getByRole('button', { name: 'Guardar' }).click();

  const titular = page.getByRole('heading', { level: 1 });
  await expect(titular).toHaveText(/Mañana te\scobran \$\s47\.600/);
  await expect(
    page.getByText('Es Netflix. Tu prueba gratis termina mañana'),
  ).toBeVisible();
  await page.reload();
  await expect(titular).toHaveText(/47\.600/);
  await page.getByRole('link', { name: 'Gastos' }).click();
  await expect(page.getByText(/^Video\s+100\s%/)).toBeVisible();
});

test('señala los errores del formulario y lleva el foco al primero', async ({ page }) => {
  await preparar(page);
  await empezar(page);
  await page.getByRole('button', { name: 'Guardar' }).click();
  await expect(page.getByLabel('Nombre')).toBeFocused();
  await expect(page.getByText('Escribe el nombre del servicio.')).toBeVisible();
  await expect(page.getByLabel('Precio', { exact: true })).toHaveAttribute(
    'aria-invalid',
    'true',
  );
});

test('al editar un precio distingue una corrección de un cambio real', async ({
  page,
}) => {
  await preparar(page);
  await empezar(page);
  await agregar(page, 'Cine en Casa', '8,99', '2026-11-20');
  await page.goto('/#/gastos');
  await page.getByRole('link', { name: /Cine en Casa/ }).click();

  const editarPrecio = async (precio: string) => {
    await page.getByRole('link', { name: 'Editar' }).click();
    await page.getByLabel('Precio', { exact: true }).fill(precio);
    await page.getByRole('button', { name: 'Guardar' }).click();
    await expect(page.getByRole('dialog')).toContainText('¿Qué pasó con el precio?');
  };
  const historial = page.getByRole('listitem').filter({ hasText: 'Desde el' });

  await editarPrecio('10');
  await page.getByLabel('Lo había escrito mal').check();
  await page.getByRole('dialog').getByRole('button', { name: 'Guardar' }).click();
  await expect(historial).toHaveCount(1);
  await expect(historial).toContainText(/USD\s10/);

  await editarPrecio('12,50');
  await page.getByLabel('El servicio cambió el precio').check();
  await page.getByRole('dialog').getByRole('button', { name: 'Guardar' }).click();
  await expect(historial).toHaveCount(2);
  await expect(page.getByText(/\+USD\s2,50/)).toBeVisible();
  await expect(page.getByText(/25\s%/)).toBeVisible();
  await page.getByRole('link', { name: 'Cobros' }).click();
  await expect(page.getByText(/Subió de USD\s10 a USD\s12,50/)).toBeVisible();
});

test('restaura una copia y rechaza una dañada sin tocar los datos', async ({ page }) => {
  await preparar(page);
  await empezar(page);
  await agregar(page, 'Cine en Casa', '8,99', '2026-12-09');
  await page.goto('/#/ajustes');
  const descarga = page.waitForEvent('download');
  await page.getByRole('button', { name: 'Exportar copia' }).click();
  const texto = await readFile(await (await descarga).path(), 'utf8');

  await page.getByRole('button', { name: 'Borrar todos los datos' }).click();
  await page.getByRole('button', { name: 'Borrar todo', exact: true }).click();
  await empezar(page);
  await agregar(page, 'Otro Servicio', '5', '2026-12-10');
  await expect(page.getByRole('heading', { level: 1 })).toContainText('10 de diciembre');

  await importar(page, texto.replace('"mensual"', '"lunar"'));
  await expect(page.getByRole('alert')).toContainText('No cambiamos nada');
  await importar(page, texto.slice(0, 200));
  await expect(page.getByRole('alert')).toContainText('No cambiamos nada');
  await page.getByRole('link', { name: 'Gastos' }).click();
  await expect(page.getByRole('link', { name: /Otro Servicio/ })).toBeVisible();

  await importar(page, texto);
  await page.getByRole('button', { name: 'Reemplazar' }).click();
  await expect(page.getByText('Copia restaurada.')).toBeVisible();
  await page.reload();
  await page.getByRole('link', { name: 'Gastos' }).click();
  await expect(page.getByRole('link', { name: /Cine en Casa/ })).toBeVisible();
  await expect(page.getByText('Otro Servicio')).toHaveCount(0);
});

test('reparte un cobro, registra un pago parcial y copia el mensaje', async ({
  page,
  context,
}) => {
  await context.grantPermissions(['clipboard-read', 'clipboard-write']);
  await preparar(page);
  await empezar(page);
  await agregar(page, 'Cine en Casa', '10', '2026-12-08');
  await page.getByRole('link', { name: 'Ver detalle', exact: true }).click();
  await page.getByRole('link', { name: 'Compartir', exact: true }).click();
  await page.getByLabel('Nombre de la persona').fill('Ana');
  await page.getByRole('button', { name: 'Agregar persona' }).click();
  await page.getByRole('button', { name: 'Guardar' }).click();
  await expect(page.getByText('Reparto vigente')).toBeVisible();

  await page.getByRole('link', { name: 'Compartidas' }).click();
  await expect(page.getByText('Ana te debe')).toBeVisible();
  await page.getByRole('button', { name: /Pago parcial/ }).click();
  await page.getByLabel(/Cuánto pagó Ana/).fill('3.800');
  await page.getByRole('button', { name: 'Registrar pago' }).click();
  await expect(page.getByRole('listitem').filter({ hasText: 'Ana' })).toContainText(
    '20.000',
  );
  await page.getByRole('button', { name: /Copiar mensaje/ }).click();
  await expect(page.getByText('Mensaje copiado')).toBeVisible();
  expect(await page.evaluate(() => navigator.clipboard.readText())).toContain(
    'Hola, Ana.',
  );
  await page.getByRole('button', { name: /Marcar pagado/ }).click();
  await expect(page.getByText('Todo está pagado.')).toBeVisible();
});

test('sin tasa no inventa el costo y acepta una escrita a mano', async ({ page }) => {
  await preparar(page, false);
  await empezar(page);
  await agregar(page, 'Cine en Casa', '10', '2026-12-09');
  await expect(page.getByRole('heading', { level: 1 })).toHaveText(/te\scobran USD\s10/);
  await expect(page.getByText('No tenemos la tasa de COP')).toBeVisible();
  await page.getByRole('link', { name: 'Ir a Ajustes' }).click();
  await page.getByRole('button', { name: /Escribir otra tasa/ }).click();
  await page.getByLabel('1 USD en COP').fill('4.000');
  await page.getByRole('button', { name: 'Usar esta tasa' }).click();
  await page.getByRole('link', { name: 'Cobros' }).click();
  await expect(page.getByRole('heading', { level: 1 })).toHaveText(/47\.600/);
});

for (const [cantidad, ancho] of [
  [0, 320],
  [1, 320],
  [60, 320],
  [60, 1280],
] as const) {
  test(`${cantidad} suscripciones a ${ancho} px no se desbordan`, async ({ page }) => {
    const errores: string[] = [];
    page.on('pageerror', (error) => errores.push(error.message));
    await page.setViewportSize({ width: ancho, height: 740 });
    await preparar(page);
    await empezar(page);
    await importar(page, copia(cantidad));
    await page.getByRole('button', { name: 'Reemplazar' }).click();
    await expect(page.getByText('Copia restaurada.')).toBeVisible();
    const rutas = ['', 'agregar', 'gastos', 'compartidas', 'ajustes'];
    if (cantidad > 0) {
      rutas.push('suscripcion/s0', 'suscripcion/s0/editar', 'suscripcion/s0/compartir');
    }
    for (const ruta of rutas) {
      await page.goto(`/#/${ruta}`);
      await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
      const sobra = await page.evaluate(
        () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
      );
      expect(sobra, ruta).toBeLessThanOrEqual(0);
    }
    expect(errores).toEqual([]);
  });
}

test('si los datos guardados están dañados, no los toca y permite importar', async ({
  page,
}) => {
  await preparar(page);
  await empezar(page);
  await expect(page.getByLabel('Nombre')).toBeVisible();
  await page.evaluate(
    () =>
      new Promise<void>((resolver) => {
        const peticion = indexedDB.open('cobro-claro', 1);
        peticion.onsuccess = () => {
          const cambio = peticion.result.transaction('documento', 'readwrite');
          cambio
            .objectStore('documento')
            .put({ version: 1, datos: { roto: true } }, 'actual');
          cambio.oncomplete = () => resolver();
        };
      }),
  );
  await page.goto('/');
  await page.reload();
  await expect(page.getByRole('heading', { level: 1 })).toHaveText(
    'Tus datos guardados no se pueden leer',
  );
  await page.getByLabel('Importar copia').setInputFiles({
    name: 'copia.json',
    mimeType: 'application/json',
    buffer: Buffer.from(copia(1)),
  });
  await page.getByRole('button', { name: 'Reemplazar' }).click();
  await expect(page.getByRole('heading', { level: 1 })).toContainText('te cobran');
});

test('elige las fechas en vez de una regla y propone cada 30 días', async ({ page }) => {
  await preparar(page);
  await empezar(page);
  await page.getByLabel('Nombre').fill('Tigo');
  await page.getByLabel('Nombre').press('Escape');
  await expect(
    page.getByText('Los planes prepago suelen cobrar cada 30 días'),
  ).toBeVisible();
  await page.getByLabel('Precio', { exact: true }).fill('30.000');
  await page.getByLabel('Fecha del primer cobro').fill('2026-12-10');
  await expect(page.getByLabel('10 de enero y 10 de febrero')).toBeChecked();
  await page.getByLabel('9 de enero y 8 de febrero').check();
  await page.getByRole('button', { name: 'Guardar' }).click();
  await page.getByRole('button', { name: 'Ver enero' }).click();
  await expect(page.getByText('cada 30 días')).toHaveCount(2);

  await page.getByRole('link', { name: 'Gastos' }).click();
  await page.getByRole('link', { name: /Tigo/ }).click();
  await page.getByRole('link', { name: 'Editar' }).click();
  await expect(page.getByLabel('9 de enero y 8 de febrero')).toBeChecked();
  await page.getByLabel('Otra fecha').check();
  await page.getByRole('button', { name: 'Guardar' }).click();
  await expect(page.getByLabel('Fecha del siguiente cobro')).toBeFocused();
  await page.getByLabel('Fecha del siguiente cobro').fill('2027-01-07');
  await expect(
    page.getByText(/Se cobra cada 28 días\. Después: 4 de febrero/),
  ).toBeVisible();
  await page.getByRole('button', { name: 'Guardar' }).click();
  await expect(page.getByText(/cada 28 días/)).toBeVisible();
});

test('ajusta un cobro que llegó otro día y mueve su deuda', async ({ page }) => {
  await preparar(page);
  await empezar(page);
  await agregar(page, 'Cine en Casa', '10', '2026-11-05');
  await page.goto('/#/gastos');
  await page.getByRole('link', { name: /Cine en Casa/ }).click();
  await page.getByRole('link', { name: 'Compartir', exact: true }).click();
  await page.getByLabel('Nombre de la persona').fill('Ana');
  await page.getByLabel('Desde qué fecha').fill('2026-12-01');
  await page.getByRole('button', { name: 'Guardar' }).click();
  await expect(page.getByText('Reparto vigente')).toBeVisible();

  await page.getByRole('button', { name: 'Me cobraron otro día' }).click();
  const dialogo = page.getByRole('dialog');
  await dialogo.getByLabel('¿Qué día te cobraron?').fill('2026-12-07');
  await expect(dialogo.getByText('En lugar del 5 de diciembre.')).toBeVisible();
  await expect(dialogo.getByLabel('5 de enero y 5 de febrero')).toBeChecked();
  await dialogo.getByLabel('7 de enero y 7 de febrero').check();
  await dialogo.getByRole('button', { name: 'Guardar' }).click();
  await expect(page.getByText('jueves, 7 de enero de 2027')).toBeVisible();

  await page.getByRole('link', { name: 'Compartidas' }).click();
  await expect(page.getByText('Cine en Casa, cobro del 7 de diciembre')).toBeVisible();
  await expect(page.getByText('cobro del 5 de diciembre')).toHaveCount(0);
});

test('exporta al calendario solo las suscripciones elegidas', async ({ page }) => {
  await preparar(page);
  await empezar(page);
  await importar(page, copia(3));
  await page.getByRole('button', { name: 'Reemplazar' }).click();
  await expect(page.getByText('Copia restaurada.')).toBeVisible();
  await page.goto('/#/calendario');
  await page.getByRole('button', { name: 'Quitar todas' }).click();
  await page.getByRole('button', { name: 'Descargar calendario' }).click();
  await expect(page.getByText('Elige al menos una suscripción.')).toBeVisible();
  await page.getByLabel('Servicio 1').check();
  await page.getByLabel('Cuándo avisar').selectOption('7');
  const espera = page.waitForEvent('download');
  await page.getByRole('button', { name: 'Descargar calendario' }).click();
  const descarga = await espera;
  expect(descarga.suggestedFilename()).toBe('cobro-claro-calendario-2026-12-08.ics');
  const texto = await readFile(await descarga.path(), 'utf8');
  expect(texto.match(/BEGIN:VEVENT/g)).toHaveLength(12);
  expect(texto).toContain('DTSTART;VALUE=DATE:20270101');
  expect(texto).toContain('UID:s0-2027-01-1@cobro-claro');
  expect(texto).toContain('SUMMARY:Servicio 1: $ 42.792');
  expect(texto).toContain('TRIGGER:-P6DT15H');
  await expect(page.getByText('Calendario descargado, con 12 cobros.')).toBeVisible();
});

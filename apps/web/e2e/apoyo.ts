import { expect, type Page } from '@playwright/test';

const HOY = '2026-12-08T10:00:00-05:00';

const entero = (valor: number) => ({ entero: String(valor) });

export async function preparar(page: Page, conTasa = true): Promise<void> {
  await page.clock.setFixedTime(new Date(HOY));
  await page.route(/dolarapi\.com/, (ruta) =>
    conTasa
      ? ruta.fulfill({
          json: { nombre: 'TRM', valor: 4000, fechaActualizacion: HOY },
          headers: { 'access-control-allow-origin': '*' },
        })
      : ruta.abort(),
  );
  await page.goto('/');
}

export async function empezar(page: Page): Promise<void> {
  await expect(page.getByLabel('País')).toHaveValue('CO');
  await page.getByRole('button', { name: 'Continuar' }).click();
}

export async function agregar(page: Page, nombre: string, precio: string, fecha: string) {
  await page.getByLabel('Nombre').fill(nombre);
  await page.getByLabel('Nombre').press('Escape');
  await page.getByLabel('Precio', { exact: true }).fill(precio);
  await page.getByLabel('Moneda').selectOption('USD');
  await page.getByLabel('Fecha del primer cobro').fill(fecha);
  await page.getByRole('button', { name: 'Guardar' }).click();
}

export function copia(cantidad: number, pais = 'CO', moneda = 'COP'): string {
  const categorias = [
    'video',
    'musica',
    'nube',
    'juegos',
    'trabajo',
    'noticias',
    'otros',
  ];
  const registros = Array.from({ length: cantidad }, (_, indice) => {
    const dia = String((indice % 28) + 1).padStart(2, '0');
    const propia = indice % 4 === 1;
    const precio = (desde: string, monto: number) => ({
      desde,
      monto: entero(monto),
      moneda: propia ? moneda : 'USD',
    });
    const participantes = [
      { id: 'yo', nombre: 'Tú' },
      { id: 'ana', nombre: 'Ana María Fernández de Córdoba' },
      { id: 'beto', nombre: 'Beto' },
    ];
    const compartida = indice % 5 === 0;
    return {
      incluye_impuestos: propia,
      suscripcion: {
        id: `s${indice}`,
        nombre:
          indice % 6 === 3
            ? `Academia Latinoamericana de Idiomas y Conversación número ${indice}`
            : `Servicio ${indice + 1}`,
        categoria: categorias[indice % categorias.length],
        precios:
          indice % 7 === 2
            ? [
                precio(`2025-06-${dia}`, 899),
                precio('2026-11-29', indice === 2 ? 99999999 : 1099),
              ]
            : [precio(`2025-06-${dia}`, propia ? 98765432100 : 899 + indice * 10)],
        ciclo: indice % 9 === 4 ? { tipo: 'anual' } : { tipo: 'mensual' },
        primer_cobro: indice % 8 === 1 ? `2026-12-${dia}` : `2025-06-${dia}`,
        empezo_como_prueba: indice % 8 === 1,
        estado: indice % 13 === 12 ? 'pausada' : 'activa',
        ...(indice % 3 === 0
          ? { enlace_cancelacion: 'https://example.com/cancelar' }
          : {}),
        tasas_de_cobros: propia
          ? []
          : ['2025-12', indice % 28 < 8 ? '2026-12' : '2026-11'].map((mes, numero) => ({
              fecha: `${mes}-${dia}`,
              tasas: [{ moneda, por_dolar: String(3800 + numero * 100) }],
            })),
        ...(compartida
          ? {
              participantes,
              repartos: [
                {
                  desde: '2026-11-01',
                  pagador: indice % 10 === 0 ? 'yo' : 'beto',
                  division: {
                    tipo: 'partes_iguales',
                    participantes: participantes.map(({ id }) => id),
                  },
                },
              ],
            }
          : {}),
      },
    };
  });
  return JSON.stringify({
    formato: 'cobro-claro',
    version: 1,
    creada: HOY,
    datos: {
      preferencias: { pais, moneda, confirmado: true, tema: 'sistema', ediciones: {} },
      registros,
      compartidos: [],
      tasas: null,
    },
  });
}

export async function importar(page: Page, texto: string): Promise<void> {
  await page.goto('/#/ajustes');
  await page.getByLabel('Importar copia').setInputFiles({
    name: 'copia.json',
    mimeType: 'application/json',
    buffer: Buffer.from(texto),
  });
}

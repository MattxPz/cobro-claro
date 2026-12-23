import { readFileSync } from 'node:fs';
import Ajv from 'ajv';
import { beforeAll, describe, expect, test } from 'vitest';
import { cargosDe, COMISION_TARJETA, paises, type EdicionCargo } from '../src/paises';
import { crearDolarApi } from '../src/tasas/dolarapi';
import { comoTasa } from '../src/tasas/tipos';
import { costo_real, initSync, monedas, type Tasa } from '../src/wasm/motor_wasm';

function leerJson(nombre: string): unknown {
  return JSON.parse(readFileSync(`../../datos/${nombre}`, 'utf8'));
}

function pais(codigo: string) {
  const encontrado = paises.find((candidato) => candidato.codigo === codigo);
  if (!encontrado) {
    throw new Error(`Falta ${codigo}`);
  }
  return encontrado;
}

function costo(
  codigo: string,
  porDolar: string | null,
  ediciones: Record<string, EdicionCargo> = {},
) {
  const { moneda } = pais(codigo);
  const tasas: Tasa[] = porDolar === null ? [] : [{ moneda, por_dolar: porDolar }];
  return costo_real({
    precio: 999n,
    moneda: 'USD',
    moneda_destino: moneda,
    tasas,
    cargos: cargosDe(pais(codigo), ediciones),
  });
}

beforeAll(() => {
  initSync({ module: readFileSync('src/wasm/motor_wasm_bg.wasm') });
});

describe('datos/paises.json', () => {
  const validar = new Ajv({ allErrors: true, allowUnionTypes: true }).compile(
    leerJson('paises.schema.json') as object,
  );

  test('cumple el esquema', () => {
    validar(leerJson('paises.json'));
    expect(validar.errors).toBeNull();
  });

  test('el esquema rechaza porcentajes inventados o en coma flotante', () => {
    const conCambio = (cambio: object) => ({
      paises: [{ ...pais('CL'), cargos: [{ ...pais('CL').cargos[0], ...cambio }] }],
    });
    expect(validar(conCambio({}))).toBe(true);
    expect(validar(conCambio({ porcentaje: 19 }))).toBe(false);
    expect(validar(conCambio({ porcentaje: null }))).toBe(false);
    expect(validar(conCambio({ fuentes: [] }))).toBe(false);
    expect(validar(conCambio({ estado: 'sin_verificar' }))).toBe(false);
  });

  test('tiene los diez países, sin cargos repetidos y con monedas del motor', () => {
    expect(paises.map(({ codigo }) => codigo)).toEqual([
      'AR',
      'BO',
      'BR',
      'CL',
      'CO',
      'EC',
      'MX',
      'PE',
      'UY',
      'VE',
    ]);
    const conocidas = monedas().map(({ codigo }) => codigo);
    for (const { moneda, cargos } of paises) {
      expect(conocidas).toContain(moneda);
      expect(new Set(cargos.map(({ id }) => id)).size).toBe(cargos.length);
    }
  });
});

describe('costo real por país de un servicio de USD 9,99', () => {
  const PORCENTAJES: Record<string, Record<string, EdicionCargo>> = {
    AR: { iva: { porcentaje: '21' }, percepcion_ganancias: { porcentaje: '30' } },
    BR: { iof: { porcentaje: '3.5' } },
    CL: { iva: { porcentaje: '19' } },
    CO: { iva: { porcentaje: '19' } },
    EC: { iva: { porcentaje: '15' } },
    MX: { iva: { porcentaje: '16' } },
    PE: { igv: { porcentaje: '18' } },
    UY: { iva: { porcentaje: '22' } },
  };

  test.each<[string, string | null, bigint, bigint[], bigint]>([
    ['AR', '1655', 1653345n, [347202n, 496004n, 0n], 2496551n],
    ['BR', '5.652', 5646n, [198n, 0n], 5844n],
    ['CL', '1007.99', 10070n, [1913n, 0n], 11983n],
    ['CO', '3405.82', 3402414n, [646459n, 0n], 4048873n],
    ['EC', null, 999n, [150n, 0n], 1149n],
    ['MX', '19.959', 19939n, [3190n, 0n], 23129n],
    ['PE', '3.41', 3407n, [613n, 0n], 4020n],
    ['UY', '42.5', 42458n, [9341n, 0n], 51799n],
  ])('%s', (codigo, porDolar, precio, cargos, total) => {
    const resultado = costo(codigo, porDolar, PORCENTAJES[codigo]);
    expect(resultado.precio_convertido).toBe(precio);
    expect(resultado.cargos.map(({ monto }) => monto)).toEqual(cargos);
    expect(resultado.total).toBe(total);
    expect(cargos.reduce((suma, monto) => suma + monto, precio)).toBe(total);
  });

  test.each([
    ['BO', '11.71', 11698n],
    ['VE', '1085.260844', 1084176n],
  ])('%s pide el porcentaje que no se pudo verificar', (codigo, porDolar, precio) => {
    expect(() => costo(codigo, porDolar)).toThrow(
      expect.objectContaining({ tipo: 'porcentaje_ausente', cargo_id: 'iva' }),
    );
    expect(costo(codigo, porDolar, { iva: { porcentaje: '0' } }).total).toBe(precio);
  });

  test('sin tasa devuelve un error claro', () => {
    for (const { codigo, moneda } of paises.filter((p) => p.moneda !== 'USD')) {
      expect(() => costo(codigo, null, { iva: { porcentaje: '1' } })).toThrow(
        expect.objectContaining({ tipo: 'tasa_ausente', moneda }),
      );
    }
  });
});

describe('porcentajes editables', () => {
  test('la comisión empieza en cero y se puede cambiar', () => {
    const comision = cargosDe(pais('CL')).at(-1);
    expect(comision).toMatchObject({ id: COMISION_TARJETA, porcentaje: '0' });
    const editado = costo('CL', '1007.99', {
      iva: { porcentaje: '10' },
      [COMISION_TARJETA]: { porcentaje: '3', base: 'precio_base' },
    });
    expect(editado.cargos.map(({ monto }) => monto)).toEqual([1007n, 302n]);
  });

  test('un cargo opcional solo se suma si la persona lo activa', () => {
    expect(costo('EC', null, { isd: { activo: true } }).total).toBe(1199n);
  });
});

test('con el dólar tarjeta la percepción no se cobra dos veces', async () => {
  const fechaActualizacion = '2026-12-22T16:10:00.000Z';
  const cuerpo = JSON.stringify([
    { casa: 'oficial', nombre: 'Oficial', venta: 1655, fechaActualizacion },
    { casa: 'tarjeta', nombre: 'Tarjeta', venta: 2151.5, fechaActualizacion },
  ]);
  const cotizaciones = await crearDolarApi(async () => new Response(cuerpo)).obtener(
    'ARS',
  );
  const [oficial, tarjeta] = cotizaciones.map((cotizacion) =>
    costo_real({
      precio: 999n,
      moneda: 'USD',
      moneda_destino: 'ARS',
      tasas: [comoTasa(cotizacion)],
      cargos: cargosDe(pais('AR')),
    }),
  );
  expect(tarjeta?.total).toBe(2496551n);
  expect(tarjeta?.total).toBe(oficial?.total);
  expect(tarjeta?.cargos.map(({ incluido_en }) => incluido_en)).toEqual([
    undefined,
    'tasa',
    undefined,
  ]);
});

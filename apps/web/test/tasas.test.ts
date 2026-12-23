import { readFileSync } from 'node:fs';
import { beforeAll, beforeEach, describe, expect, test, vi } from 'vitest';
import { crearDolarApi } from '../src/tasas/dolarapi';
import { ORIGENES_DE_TASAS } from '../src/tasas/origenes';
import { crearServicioTasas, ESPERA_ENTRE_CONSULTAS } from '../src/tasas/servicio';
import type { ResultadoTasa } from '../src/tasas/tipos';
import { initSync, type Moneda } from '../src/wasm/motor_wasm';

const FECHA = '2026-12-22T16:10:00.000Z';

const RESPUESTAS: Record<string, string> = {
  'https://dolarapi.com/v1/dolares': `[
    {"moneda":"USD","casa":"oficial","nombre":"Oficial","compra":1605,"venta":1655,"fechaActualizacion":"${FECHA}"},
    {"moneda":"USD","casa":"blue","nombre":"Blue","compra":1685,"venta":1705,"fechaActualizacion":"${FECHA}"},
    {"moneda":"USD","casa":"tarjeta","nombre":"Tarjeta","compra":2086.5,"venta":2151.5,"fechaActualizacion":"${FECHA}"}]`,
  'https://bo.dolarapi.com/v1/dolares': `[
    {"moneda":"USD","casa":"oficial","nombre":"Oficial","compra":11.71,"venta":11.71,"fechaActualizacion":"${FECHA}"},
    {"moneda":"USD","casa":"binance","nombre":"Binance","compra":11.79,"venta":11.83,"fechaActualizacion":"${FECHA}"}]`,
  'https://br.dolarapi.com/v1/cotacoes/usd': `{"moeda":"USD","nome":"Dólar","compra":5.6506,"venda":5.652,"fechoAnterior":5.6416,"dataAtualizacao":"${FECHA}"}`,
  'https://cl.dolarapi.com/v1/cotizaciones/usd': `{"moneda":"USD","nombre":"Dólar","compra":1006.69,"venta":1007.99,"fechaActualizacion":"${FECHA}"}`,
  'https://co.dolarapi.com/v1/trm': `{"unidad":"COP","nombre":"TRM","valor":3405.82,"fechaActualizacion":"${FECHA}"}`,
  'https://mx.dolarapi.com/v1/cotizaciones/usd': `{"moneda":"USD","nombre":"Dólar","compra":19.953,"venta":19.959,"fix":19.964,"fechaActualizacion":"${FECHA}"}`,
  'https://uy.dolarapi.com/v1/cotizaciones': `[
    {"moneda":"USD","nombre":"Dólar","compra":40.3,"venta":42.5,"fechaActualizacion":"${FECHA}"},
    {"moneda":"USD-EBROU","nombre":"Dólar eBROU","compra":40.8,"venta":42,"fechaActualizacion":"${FECHA}"},
    {"moneda":"EUR","nombre":"Euro","compra":42.24,"venta":46.59,"fechaActualizacion":"${FECHA}"}]`,
  'https://ve.dolarapi.com/v1/dolares': `[
    {"moneda":"USD","fuente":"oficial","nombre":"Dólar","compra":null,"venta":null,"promedio":948.4638,"fechaActualizacion":"2026-12-22T00:00:00-04:00"},
    {"moneda":"USD","fuente":"paralelo","nombre":"Paralelo","compra":null,"venta":null,"promedio":1085.260844,"fechaActualizacion":"${FECHA}"}]`,
};

const enLinea = vi.fn<typeof fetch>(async (url) => {
  const cuerpo = RESPUESTAS[String(url)];
  return new Response(cuerpo ?? '{}', { status: cuerpo ? 200 : 404 });
});

const sinInternet = vi.fn<typeof fetch>(async () => {
  throw new TypeError('sin conexión');
});

function servicio(pedir: typeof fetch, momento = '2026-12-22T12:00:00') {
  return crearServicioTasas({
    deposito: localStorage,
    automatica: crearDolarApi(pedir),
    ahora: () => new Date(momento),
  });
}

function resumen(resultado: ResultadoTasa) {
  return resultado.estado === 'ausente'
    ? resultado.motivo
    : [resultado.origen, resultado.elegida.opcion, resultado.elegida.por_dolar];
}

beforeAll(() => {
  initSync({ module: readFileSync('src/wasm/motor_wasm_bg.wasm') });
});

beforeEach(() => {
  localStorage.clear();
  enLinea.mockClear();
  sinInternet.mockClear();
  vi.spyOn(console, 'warn').mockImplementation(() => undefined);
  vi.stubGlobal('fetch', () => {
    throw new Error('las pruebas no llaman a internet');
  });
});

describe('tasas automáticas', () => {
  test.each<[Moneda, string, string, string[]]>([
    ['ARS', 'tarjeta', '2151.5', ['oficial', 'blue', 'tarjeta']],
    ['BOB', 'oficial', '11.71', ['oficial', 'binance']],
    ['BRL', 'usd', '5.652', ['usd']],
    ['CLP', 'usd', '1007.99', ['usd']],
    ['COP', 'trm', '3405.82', ['trm']],
    ['MXN', 'usd', '19.959', ['usd']],
    ['UYU', 'usd', '42.5', ['usd', 'usd-ebrou']],
    ['VES', 'oficial', '948.4638', ['oficial', 'paralelo']],
  ])('lee %s de DolarApi', async (moneda, opcion, porDolar, opciones) => {
    const resultado = await servicio(enLinea).consultar(moneda);
    expect(resultado).toMatchObject({
      estado: 'disponible',
      origen: 'red',
      elegida: {
        moneda,
        opcion,
        por_dolar: porDolar,
        fecha: '2026-12-22',
        fuente: 'https://dolarapi.com',
      },
      antiguedad: { dias: 0, vieja: false },
    });
    expect(
      resultado.estado === 'disponible' && resultado.opciones.map((o) => o.opcion),
    ).toEqual(opciones);
  });

  test('conserva todos los dígitos de la tasa', async () => {
    const pedir: typeof fetch = async () =>
      new Response(
        `{"nombre":"TRM","valor":36123456789012.1234567890,"fechaActualizacion":"${FECHA}"}`,
      );
    const [cotizacion] = await crearDolarApi(pedir).obtener('COP');
    expect(cotizacion?.por_dolar).toBe('36123456789012.1234567890');
  });

  test('la persona elige entre varias tasas y se recuerda', async () => {
    servicio(enLinea).elegir('VES', 'paralelo');
    expect(resumen(await servicio(enLinea).consultar('VES'))).toEqual([
      'red',
      'paralelo',
      '1085.260844',
    ]);
  });

  test('descarta tasas nulas, en cero o sin fecha', async () => {
    for (const cuerpo of [
      `{"nombre":"TRM","valor":null,"fechaActualizacion":"${FECHA}"}`,
      `{"nombre":"TRM","valor":0,"fechaActualizacion":"${FECHA}"}`,
      '{"nombre":"TRM","valor":3405.82}',
      'null',
      'no es json',
    ]) {
      const pedir: typeof fetch = async () => new Response(cuerpo);
      expect(resumen(await servicio(pedir).consultar('COP'))).toBe('fuente_no_responde');
    }
  });

  test('no repite la consulta antes de tres horas', async () => {
    await servicio(enLinea).consultar('CLP');
    await servicio(enLinea, '2026-12-22T14:59:59').consultar('CLP');
    expect(enLinea).toHaveBeenCalledTimes(1);
    await servicio(enLinea, '2026-12-22T15:00:00').consultar('CLP');
    expect(enLinea).toHaveBeenCalledTimes(2);
    expect(ESPERA_ENTRE_CONSULTAS).toBe(10_800_000);
  });
});

describe('sin internet', () => {
  test('usa la guardada e informa su antigüedad, su fecha y su fuente', async () => {
    await servicio(enLinea).consultar('ARS');
    const resultado = await servicio(sinInternet, '2026-12-30T09:00:00').consultar('ARS');
    expect(sinInternet).toHaveBeenCalledTimes(1);
    expect(resultado).toMatchObject({
      origen: 'guardada',
      elegida: { fecha: '2026-12-22', fuente: 'https://dolarapi.com' },
      antiguedad: { dias: 8, vieja: true },
    });
  });

  test('sin tasa guardada responde que está ausente', async () => {
    expect(await servicio(sinInternet).consultar('CLP')).toEqual({
      estado: 'ausente',
      motivo: 'fuente_no_responde',
    });
  });

  test('un depósito dañado no rompe la consulta', async () => {
    localStorage.setItem('cobro-claro:tasas:1', '{roto');
    expect(resumen(await servicio(enLinea).consultar('CLP'))).toEqual([
      'red',
      'usd',
      '1007.99',
    ]);
  });
});

describe('tasa manual', () => {
  test('siempre gana, incluso con internet, y al quitarla vuelve la automática', async () => {
    const tasas = servicio(enLinea);
    tasas.fijarManual('ARS', '1800.5');
    expect(resumen(await tasas.consultar('ARS'))).toEqual(['manual', 'manual', '1800.5']);
    expect(enLinea).not.toHaveBeenCalled();
    tasas.quitarManual('ARS');
    expect(resumen(await tasas.consultar('ARS'))).toEqual(['red', 'tarjeta', '2151.5']);
  });

  test('es la única opción para una moneda sin fuente automática', async () => {
    const tasas = servicio(enLinea);
    expect(resumen(await tasas.consultar('PEN'))).toBe('sin_fuente_automatica');
    tasas.fijarManual('PEN', '3.41');
    expect(resumen(await tasas.consultar('PEN'))).toEqual(['manual', 'manual', '3.41']);
    expect(enLinea).not.toHaveBeenCalled();
  });

  test('también informa su antigüedad', async () => {
    servicio(enLinea).fijarManual('PEN', '3.41');
    expect(await servicio(enLinea, '2027-01-05T10:00:00').consultar('PEN')).toMatchObject(
      {
        antiguedad: { dias: 14, vieja: true },
      },
    );
  });

  test.each(['0', '0.00', '-1', '1,5', '1e3', '', 'abc'])('rechaza "%s"', (texto) => {
    expect(() => servicio(enLinea).fijarManual('PEN', texto)).toThrow(RangeError);
  });
});

test('la política de contenido permite justo las fuentes que se consultan', () => {
  const usados = Object.keys(RESPUESTAS).map((url) => new URL(url).origin);
  expect(new Set(ORIGENES_DE_TASAS)).toEqual(new Set(usados));
});

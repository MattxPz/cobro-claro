import { readFileSync } from 'node:fs';
import { beforeAll, describe, expect, test } from 'vitest';
import {
  ErrorCopia,
  escribirCopia,
  interpretar,
  leerCopia,
  migrar,
  VERSION,
} from '../src/datos/formato';
import { avisosIniciales, type Datos } from '../src/datos/tipos';
import { crearFormatos } from '../src/formatos';
import { paises, type Pais } from '../src/paises';
import { interpretarRuta } from '../src/ruta.svelte';
import { categoriaDe, sueleSerPrepago, sugerir } from '../src/servicios';
import { initSync } from '../src/wasm/motor_wasm';

const datos: Datos = {
  preferencias: {
    pais: 'CO',
    moneda: 'COP',
    confirmado: true,
    tema: 'oscuro',
    avisos: {
      activos: true,
      dias: [1, 7],
      hora: '08:30',
      excluidas: ['a'],
      mostrar_monto: true,
    },
    ediciones: { CO: { iva: { porcentaje: '19.5' } } },
  },
  registros: [
    {
      incluye_impuestos: true,
      suscripcion: {
        id: 'a',
        nombre: '123n',
        categoria: 'video',
        precios: [{ desde: '2026-01-10', monto: 9007199254740993n, moneda: 'USD' }],
        ciclo: { tipo: 'cada_n_dias', dias: 10 },
        primer_cobro: '2026-01-10',
        empezo_como_prueba: false,
        estado: 'activa',
        enlace_cancelacion: 'https://example.com/',
      },
    },
  ],
  compartidos: [],
  tasas: null,
};

function motivo(texto: string): string {
  try {
    leerCopia(texto);
    return 'aceptada';
  } catch (error) {
    return error instanceof ErrorCopia ? error.motivo : 'otro';
  }
}

function pais(codigo: string): Pais {
  return paises.find((candidato) => candidato.codigo === codigo) as Pais;
}

beforeAll(() => {
  initSync({ module: readFileSync('src/wasm/motor_wasm_bg.wasm') });
});

describe('copia de seguridad', () => {
  const texto = () => escribirCopia(datos, new Date('2026-12-22T10:00:00Z'));

  test('conserva los datos exactos', () => {
    expect(leerCopia(texto())).toEqual(datos);
  });

  test.each([
    ['', 'no_es_json'],
    ['{"formato":', 'no_es_json'],
    ['[]', 'no_es_copia'],
    ['{"formato":"otro","version":1}', 'no_es_copia'],
    ['{"formato":"cobro-claro","version":99,"datos":{}}', 'version_nueva'],
    ['{"formato":"cobro-claro","version":"1","datos":{}}', 'datos_invalidos'],
    ['{"formato":"cobro-claro","version":1}', 'datos_invalidos'],
  ])('rechaza %s', (copia, esperado) => {
    expect(motivo(copia)).toBe(esperado);
  });

  test.each([
    ['"cada_n_dias"', '"cada_n_siglos"'],
    ['"9007199254740993"', '"-5"'],
    ['"2026-01-10"', '"2026-02-31"'],
    ['https://example.com/', 'javascript:alert(1)'],
    ['"COP"', '"XYZ"'],
    ['"08:30"', '"25:00"'],
    ['"19.5"', '"diecinueve"'],
    ['"tasas": null', '"tasas": "{\\"COP\\":{\\"manual\\":{}}}"'],
    ['"compartidos": []', '"compartidos": [{}]'],
  ])('rechaza %s cambiado por %s', (antes, despues) => {
    expect(texto()).toContain(antes);
    expect(motivo(texto().replace(antes, despues))).toBe('datos_invalidos');
  });
});

describe('versiones', () => {
  test('aplica las migraciones en orden', () => {
    const pasos = {
      1: (valor: unknown) => `${String(valor)}b`,
      2: (valor: unknown) => `${String(valor)}c`,
    };
    expect(migrar({ version: 1, datos: 'a' }, pasos, 3)).toBe('abc');
    expect(migrar({ version: 3, datos: 'a' }, pasos, 3)).toBe('a');
    expect(() => migrar({ version: 1, datos: 'a' }, {}, 2)).toThrow(ErrorCopia);
    expect(() => migrar({ version: 4, datos: 'a' }, pasos, 3)).toThrow('version_nueva');
  });

  test('lee lo que guarda la versión actual', () => {
    expect(interpretar({ version: VERSION, datos })).toEqual(datos);
    const { avisos: _avisos, ...antes } = datos.preferencias ?? {};
    expect(interpretar({ version: 1, datos: { ...datos, preferencias: antes } })).toEqual(
      {
        ...datos,
        preferencias: { ...datos.preferencias, avisos: avisosIniciales() },
      },
    );
  });
});

describe('pausas anteriores a la versión 4', () => {
  const conPausada = (version: number) => {
    const [registro] = datos.registros;
    const suscripcion = { ...registro?.suscripcion, estado: 'pausada' };
    return interpretar({
      version,
      datos: { ...datos, registros: [{ ...registro, suscripcion }] },
    });
  };

  test('anota desde cuándo está en pausa y conserva lo demás', () => {
    const [registro] = conPausada(3).registros;
    expect(registro?.suscripcion.pausas).toHaveLength(1);
    expect(registro?.suscripcion.pausas?.[0]).not.toHaveProperty('hasta');
    expect(registro?.suscripcion.precios).toEqual(
      datos.registros[0]?.suscripcion.precios,
    );
  });

  test('una copia nueva sin esa fecha está dañada', () => {
    expect(() => conPausada(VERSION)).toThrow(ErrorCopia);
  });
});

describe('formatos por país', () => {
  const limpio = (texto: string) => texto.replaceAll('\u00a0', ' ');

  test.each([
    ['CO', 'COP', '$ 1.250.000', ','],
    ['MX', 'MXN', '$ 1,250,000', '.'],
    ['BR', 'BRL', 'R$ 1.250.000', ','],
    ['PE', 'PEN', 'S/ 1,250,000', '.'],
  ] as const)('%s', (codigo, moneda, esperado, separador) => {
    const formatos = crearFormatos(pais(codigo), moneda);
    expect(limpio(formatos.dinero(125000000n, moneda))).toBe(esperado);
    expect(formatos.separador).toBe(separador);
  });

  test('usa el código en otras monedas y nunca muestra cero por redondear', () => {
    const formatos = crearFormatos(pais('CO'), 'COP');
    expect(limpio(formatos.dinero(899n, 'USD'))).toBe('USD 8,99');
    expect(limpio(formatos.dinero(4215327n, 'COP', false))).toBe('$ 42.153');
    expect(limpio(formatos.dinero(40n, 'COP', false))).toBe('$ 0,40');
    expect(formatos.diaYMes('2026-12-09')).toBe('9 de diciembre');
  });
});

test('sugiere servicios sin exigir tildes ni mayúsculas', () => {
  expect(sugerir('NETF')[0]).toEqual({ nombre: 'Netflix', categoria: 'video' });
  expect(sugerir('clarin').map(({ nombre }) => nombre)).toContain('Clarín');
  expect(sugerir('  ')).toEqual([]);
  expect(categoriaDe('spotify')).toBe('musica');
  expect(categoriaDe('algo propio')).toBeUndefined();
});

test('reconoce operadoras que suelen vender prepago', () => {
  expect(['Tigo', 'tigo prepago', 'Claro'].every(sueleSerPrepago)).toBe(true);
  expect(['Claro video', 'Spotify', 'Tigre', ''].some(sueleSerPrepago)).toBe(false);
});

test('interpreta las rutas', () => {
  expect(interpretarRuta('')).toEqual({ pantalla: 'inicio' });
  expect(interpretarRuta('#/suscripcion/a%2Fb/editar')).toEqual({
    pantalla: 'editar',
    id: 'a/b',
  });
  expect(interpretarRuta('#/suscripcion/%E0%A4%A')).toEqual({ pantalla: 'perdida' });
  expect(interpretarRuta('#/nada')).toEqual({ pantalla: 'perdida' });
});

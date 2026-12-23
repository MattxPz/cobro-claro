import { readFileSync } from 'node:fs';
import { beforeAll, describe, expect, test } from 'vitest';
import { comparar, preparar, type Notificacion } from '../src/avisos';
import { crearFormatos } from '../src/formatos';
import { paises, type Pais } from '../src/paises';
import { initSync, type AvisoProgramado } from '../src/wasm/motor_wasm';

const colombia = paises.find(({ codigo }) => codigo === 'CO') as Pais;

const aviso = (
  cambio: Partial<AvisoProgramado> = {},
  prueba = false,
): AvisoProgramado => ({
  numero: 7,
  identificador: 'a-2027-01-1-1',
  fecha_aviso: '2027-01-09',
  dias_anticipacion: 1,
  cobro: {
    suscripcion_id: 'a',
    fecha: '2027-01-10',
    monto: 1000n,
    moneda: 'USD',
    fin_de_prueba: prueba,
  },
  resultado: {
    estado: 'calculado',
    costo: { moneda: 'COP', precio_convertido: 4000000n, cargos: [], total: 4760000n },
  },
  ...cambio,
});

const redactar = (dato: AvisoProgramado, mostrarMonto = false) => {
  const [notificacion] = preparar([dato], {
    formatos: crearFormatos(colombia, 'COP'),
    nombreDe: () => 'Netflix',
    hora: '09:30',
    mostrarMonto,
    ahora: new Date('2027-01-01T00:00:00'),
  });
  return notificacion;
};

beforeAll(() => {
  initSync({ module: readFileSync('src/wasm/motor_wasm_bg.wasm') });
});

describe('texto de los avisos', () => {
  const subio = { desde: '2026-01-01', monto: 899n, moneda: 'USD' } as const;

  test('sin permiso para mostrar montos no aparece ninguna cifra de dinero', () => {
    for (const dato of [
      aviso({ subio_desde: subio }),
      aviso({}, true),
      aviso({
        resultado: { estado: 'no_disponible', error: { tipo: 'monto_negativo' } },
      }),
    ]) {
      const { titulo, cuerpo } = redactar(dato) as Notificacion;
      expect(`${titulo} ${cuerpo}`).not.toMatch(/\$|USD|47|8,99/);
    }
    expect(redactar(aviso({ subio_desde: subio }))).toMatchObject({
      id: 7,
      canal: 'cobros',
      titulo: 'Mañana te cobran Netflix',
      cuerpo: 'El cobro es el 10 de enero. El precio subió desde el cobro anterior.',
    });
  });

  test('con montos usa el costo real y menciona la subida', () => {
    const cuerpo = redactar(aviso({ subio_desde: subio }), true)?.cuerpo;
    expect(cuerpo?.replaceAll('\u00a0', ' ')).toBe(
      'El 10 de enero te cobran $ 47.600, costo estimado. Subió de USD 8,99 a USD 10.',
    );
  });

  test('la prueba gratis tiene su propio aviso', () => {
    expect(redactar(aviso({ dias_anticipacion: 3 }, true))).toMatchObject({
      canal: 'pruebas',
      titulo: 'En 3 días termina tu prueba gratis de Netflix',
    });
  });

  test('usa la hora local elegida y descarta lo que ya pasó', () => {
    expect(redactar(aviso())?.momento).toEqual(new Date(2027, 0, 9, 9, 30));
    expect(redactar(aviso({ fecha_aviso: '2026-12-31' }))).toBeUndefined();
  });
});

describe('sincronización', () => {
  const ahora = new Date('2027-01-01T12:00:00Z');
  const deseada = (id: number, momento = '2027-01-09T14:00:00.000Z'): Notificacion => ({
    id,
    canal: 'cobros',
    titulo: `t${id}`,
    cuerpo: 'c',
    momento: new Date(momento),
  });
  const pendiente = (id: number, date = '2027-01-09T14:00:00.000Z') => ({
    id,
    title: `t${id}`,
    body: 'c',
    schedule: { at: { date } },
  });

  test('no toca lo que sigue igual, cambia lo distinto y cancela lo que sobra', () => {
    const { cancelar, programar } = comparar(
      [pendiente(1), pendiente(2, '2027-01-08T14:00:00.000Z'), pendiente(3)],
      [deseada(1), deseada(2), deseada(4)],
      ahora,
    );
    expect(cancelar).toEqual([3]);
    expect(programar.map(({ id }) => id)).toEqual([2, 4]);
  });

  test('respeta un aviso con pocos minutos de retraso y retira los perdidos', () => {
    const { cancelar } = comparar(
      [
        pendiente(1, '2027-01-01T11:50:00.000Z'),
        pendiente(2, '2026-12-20T14:00:00.000Z'),
      ],
      [],
      ahora,
    );
    expect(cancelar).toEqual([2]);
  });

  test('al abrir la app vuelve a programar todo', () => {
    expect(comparar([pendiente(1)], [deseada(1)], ahora, true).programar).toHaveLength(1);
  });
});

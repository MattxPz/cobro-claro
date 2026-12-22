import { readFileSync } from 'node:fs';
import { beforeAll, describe, expect, test } from 'vitest';
import {
  avisos_pendientes,
  cobros_entre,
  initSync,
  monedas,
  proximo_cobro,
  pruebas_por_terminar,
  totales_del_mes,
  type Suscripcion,
} from '../src/wasm/motor_wasm';

const suscripcion: Suscripcion = {
  id: 'a',
  nombre: 'Servicio',
  categoria: 'video',
  precios: [{ desde: '2027-01-31', monto: 9007199254740993n, moneda: 'COP' }],
  ciclo: { tipo: 'mensual' },
  primer_cobro: '2027-01-31',
  empezo_como_prueba: true,
  estado: 'activa',
};

beforeAll(() => {
  initSync({ module: readFileSync('src/wasm/motor_wasm_bg.wasm') });
});

describe('motor en WebAssembly', () => {
  test('conserva los importes exactos y las fechas', () => {
    const cobro = {
      suscripcion_id: 'a',
      fecha: '2027-01-31',
      monto: 9007199254740993n,
      moneda: 'COP',
      fin_de_prueba: true,
    };

    expect(proximo_cobro(suscripcion, '2027-01-01')).toEqual(cobro);
    expect(cobros_entre([suscripcion], '2027-01-01', '2027-02-28')).toHaveLength(2);
    expect(pruebas_por_terminar([suscripcion], '2027-01-30', 7)).toHaveLength(1);
    expect(
      avisos_pendientes([suscripcion], '2027-01-30', new Uint32Array([7, 1])),
    ).toHaveLength(2);
    expect(totales_del_mes([suscripcion], 2027, 1)[0]?.cobrado).toBe(9007199254740993n);
    expect(monedas()).toContainEqual({ codigo: 'CLP', decimales: 0 });
  });

  test('lanza errores con un tipo reconocible', () => {
    expect(() => cobros_entre([suscripcion], '2027-02-01', '2027-01-01')).toThrow(
      expect.objectContaining({ tipo: 'rango_invalido' }),
    );
    expect(() => proximo_cobro(suscripcion, '2027-02-30')).toThrow(
      expect.objectContaining({ tipo: 'fecha_invalida' }),
    );
  });
});

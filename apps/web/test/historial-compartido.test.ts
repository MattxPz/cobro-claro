import { readFileSync } from 'node:fs';
import { beforeAll, describe, expect, test } from 'vitest';
import { mensajeParaPedirPago } from '../src/mensajes';
import {
  cobros_entre,
  corregir_precio,
  desgloses_de_aumento,
  dividir_cobro,
  guardar_tasas_de_cobro,
  initSync,
  marcar_pagado,
  pagos_pendientes,
  registrar_cambio_de_precio,
  registrar_pago,
  registrar_reparto,
  saldos,
  variaciones_de_precio,
  type CostoReal,
  type Suscripcion,
} from '../src/wasm/motor_wasm';

const suscripcion: Suscripcion = {
  id: 'a',
  nombre: 'Netflix',
  categoria: 'video',
  precios: [{ desde: '2025-01-10', monto: 1000n, moneda: 'USD' }],
  ciclo: { tipo: 'mensual' },
  primer_cobro: '2025-01-10',
  empezo_como_prueba: false,
  estado: 'activa',
  participantes: [
    { id: 'yo', nombre: 'Luz' },
    { id: 'ana', nombre: 'Ana' },
    { id: 'beto', nombre: 'Beto' },
  ],
};

const costo: CostoReal = {
  moneda: 'COP',
  precio_convertido: 5000000n,
  cargos: [],
  total: 5000000n,
};

beforeAll(() => {
  initSync({ module: readFileSync('src/wasm/motor_wasm_bg.wasm') });
});

describe('historial de precios', () => {
  test('corrige, registra y separa las causas del aumento', () => {
    const corregida = corregir_precio(suscripcion, {
      desde: '2025-01-10',
      monto: 1100n,
      moneda: 'USD',
    });
    expect(corregida.precios).toHaveLength(1);
    expect(corregida.precios[0]?.monto).toBe(1100n);

    let s = registrar_cambio_de_precio(suscripcion, {
      desde: '2026-06-10',
      monto: 1200n,
      moneda: 'USD',
    });
    s = guardar_tasas_de_cobro(s, '2026-05-10', '2026-12-22', [
      { moneda: 'COP', por_dolar: '4000' },
    ]);
    s = guardar_tasas_de_cobro(s, '2026-12-10', '2026-12-22', [
      { moneda: 'COP', por_dolar: '4200' },
    ]);

    expect(cobros_entre([s], '2026-12-10', '2026-12-10')[0]?.tasas).toHaveLength(1);
    expect(variaciones_de_precio(s, '2026-12-22').desde_anterior).toMatchObject({
      estado: 'comparable',
      diferencia: 200n,
      porcentaje: '20.00',
    });
    expect(desgloses_de_aumento(s, 'COP', '2026-12-22')).toMatchObject({
      desde_anterior: {
        estado: 'comparable',
        aumento: 1040000n,
        por_servicio: 820000n,
        por_tipo_de_cambio: 220000n,
      },
      ultimos_12_meses: { estado: 'sin_datos' },
    });
    expect(variaciones_de_precio(suscripcion, '2026-12-22').desde_anterior).toEqual({
      estado: 'sin_datos',
    });
  });
});

describe('cuentas compartidas', () => {
  test('divide, cobra, calcula saldos y escribe el mensaje', () => {
    const s = registrar_reparto(suscripcion, {
      desde: '2026-01-01',
      pagador: 'yo',
      division: { tipo: 'partes_iguales', participantes: ['yo', 'ana', 'beto'] },
    });
    expect(dividir_cobro(s, '2025-12-10', costo)).toBeUndefined();

    let cobro = dividir_cobro(s, '2026-01-10', costo);
    if (!cobro) {
      throw new Error('El cobro debía ser compartido');
    }
    expect(cobro.partes.map((parte) => parte.monto)).toEqual([
      1666667n,
      1666667n,
      1666666n,
    ]);

    cobro = marcar_pagado(registrar_pago(cobro, 'ana', 432117n), 'beto');
    expect(saldos([cobro])).toContainEqual({
      participante_id: 'yo',
      moneda: 'COP',
      le_deben: 1234550n,
      debe: 0n,
      saldo: 1234550n,
    });

    const [pago] = pagos_pendientes(s, cobro);
    if (!pago) {
      throw new Error('Debía quedar un pago pendiente');
    }
    expect(mensajeParaPedirPago(pago, 'es-CO').replaceAll('\u00a0', ' ')).toBe(
      'Hola, Ana. Queda pendiente COP 12.345,50 de tu parte de Netflix (cobro del 10 de enero). ¿Me lo puedes enviar cuando tengas un momento? ¡Gracias!',
    );
  });

  test('acepta montos fijos y rechaza un costo menor', () => {
    const s = registrar_reparto(suscripcion, {
      desde: '2026-01-01',
      pagador: 'yo',
      division: {
        tipo: 'montos_fijos',
        moneda: 'COP',
        montos: [{ participante_id: 'ana', monto: 2000000n }],
      },
    });
    expect(dividir_cobro(s, '2026-01-10', costo)?.partes[0]?.monto).toBe(3000000n);
    expect(() => dividir_cobro(s, '2026-01-10', { ...costo, total: 1n })).toThrow(
      expect.objectContaining({ tipo: 'montos_superan_cobro' }),
    );
  });
});

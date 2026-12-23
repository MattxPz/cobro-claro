import { ErrorCorreo } from './correo/cliente';
import { ErrorCopia } from './datos/formato';
import { textos } from './textos';
import type { ErrorMotor } from './wasm/motor_wasm';

export class ErrorGuardado extends Error {}

function esErrorMotor(error: unknown): error is ErrorMotor {
  return typeof error === 'object' && error !== null && 'tipo' in error;
}

export function mensajeDe(error: unknown): string {
  const { motor, guardar, general } = textos.errores;
  if (error instanceof ErrorGuardado) {
    return guardar;
  }
  if (error instanceof ErrorCopia) {
    return textos.ajustes.copia[error.motivo];
  }
  if (error instanceof ErrorCorreo) {
    return textos.correo.errores[error.motivo];
  }
  if (!esErrorMotor(error)) {
    return general;
  }
  switch (error.tipo) {
    case 'desbordamiento':
      return motor.desbordamiento;
    case 'decimales_de_mas':
      return motor.decimales(error.moneda);
    case 'precio_ya_registrado':
      return motor.precioRepetido;
    case 'ciclo_invalido':
      return motor.ciclo;
    case 'fecha_invalida':
    case 'fecha_fuera_de_rango':
      return motor.fecha;
    case 'cobro_futuro':
      return motor.cobroFuturo;
    case 'cobro_no_reciente':
      return motor.cobroNoReciente;
    case 'reanudacion_invalida':
      return motor.reanudacion;
    case 'cobro_sin_cambio':
      return motor.cobroSinCambio;
    case 'tasa_ausente':
      return motor.tasa(error.moneda);
    case 'porcentajes_no_suman_cien':
      return motor.cien;
    case 'montos_superan_cobro':
      return motor.superan;
    case 'moneda_distinta':
      return motor.monedaDistinta;
    case 'pago_excesivo':
      return motor.pagoExcesivo;
    case 'pago_invalido':
      return motor.pagoInvalido;
    case 'participante_duplicado':
      return motor.repetido;
    default:
      return general;
  }
}

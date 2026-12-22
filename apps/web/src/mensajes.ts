import { textos } from './textos';
import type { PagoPendiente } from './wasm/motor_wasm';

export function mensajeParaPedirPago(pago: PagoPendiente, idioma?: string): string {
  const decimales = pago.importe.split('.')[1]?.length ?? 0;
  const importe = new Intl.NumberFormat(idioma, {
    style: 'currency',
    currency: pago.moneda,
    currencyDisplay: 'code',
    minimumFractionDigits: decimales,
    maximumFractionDigits: decimales,
  }).format(pago.importe as Intl.StringNumericLiteral);
  const fecha = new Intl.DateTimeFormat('es', {
    day: 'numeric',
    month: 'long',
    timeZone: 'UTC',
  }).format(new Date(pago.fecha_cobro));
  return textos.pedirPago(pago.nombre, importe, pago.servicio, fecha);
}

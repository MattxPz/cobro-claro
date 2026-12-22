import type { AntiguedadTasa, CargoIncluido, Moneda, Tasa } from '../wasm/motor_wasm';

export interface CotizacionDolar {
  moneda: Moneda;
  opcion: string;
  nombre: string;
  por_dolar: string;
  cargos_incluidos: CargoIncluido[];
  fecha: string;
  fuente: string;
}

export interface FuenteTasas {
  obtener(moneda: Moneda): Promise<CotizacionDolar[]>;
}

export type Origen = 'manual' | 'red' | 'guardada';

export interface TasaDisponible {
  estado: 'disponible';
  origen: Origen;
  elegida: CotizacionDolar;
  opciones: CotizacionDolar[];
  antiguedad: AntiguedadTasa;
}

export interface TasaNoDisponible {
  estado: 'ausente';
  motivo: 'sin_fuente_automatica' | 'fuente_no_responde';
}

export type ResultadoTasa = TasaDisponible | TasaNoDisponible;

export function esPorDolarValido(texto: string): boolean {
  return /^(0|[1-9]\d*)(\.\d+)?$/.test(texto) && /[1-9]/.test(texto);
}

export function comoTasa(cotizacion: CotizacionDolar): Tasa {
  return {
    moneda: cotizacion.moneda,
    por_dolar: cotizacion.por_dolar,
    cargos_incluidos: cotizacion.cargos_incluidos,
  };
}

import type { CargoIncluido, Moneda } from '../wasm/motor_wasm';
import type { AlmacenTasas } from './almacen';
import { esPorDolarValido, type FuenteTasas } from './tipos';

export interface FuenteManual extends FuenteTasas {
  fijar(
    moneda: Moneda,
    porDolar: string,
    fecha: string,
    cargosIncluidos?: CargoIncluido[],
  ): void;
  quitar(moneda: Moneda): void;
}

export function crearFuenteManual(almacen: AlmacenTasas): FuenteManual {
  return {
    async obtener(moneda) {
      const { manual } = almacen.leer(moneda);
      return manual ? [manual] : [];
    },
    fijar(moneda, porDolar, fecha, cargosIncluidos = []) {
      if (moneda === 'USD' || !esPorDolarValido(porDolar)) {
        throw new RangeError(`Tasa no válida para ${moneda}: ${porDolar}`);
      }
      almacen.cambiar(moneda, (datos) => {
        datos.manual = {
          moneda,
          opcion: 'manual',
          nombre: 'manual',
          por_dolar: porDolar,
          cargos_incluidos: cargosIncluidos,
          fecha,
          fuente: 'manual',
        };
      });
    },
    quitar(moneda) {
      almacen.cambiar(moneda, (datos) => {
        delete datos.manual;
      });
    },
  };
}

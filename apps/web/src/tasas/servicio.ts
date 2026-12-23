import { antiguedad_tasa, type CargoIncluido, type Moneda } from '../wasm/motor_wasm';
import { crearAlmacen, type Deposito } from './almacen';
import { crearDolarApi, opcionPredeterminada, tieneFuenteAutomatica } from './dolarapi';
import { crearFuenteManual } from './manual';
import type {
  CotizacionDolar,
  FuenteTasas,
  Origen,
  ResultadoTasa,
  TasaDisponible,
} from './tipos';

export const ESPERA_ENTRE_CONSULTAS = 3 * 60 * 60 * 1000;

export interface ServicioTasas {
  consultar(moneda: Moneda): Promise<ResultadoTasa>;
  elegir(moneda: Moneda, opcion: string): void;
  fijarManual(moneda: Moneda, porDolar: string, cargosIncluidos?: CargoIncluido[]): void;
  quitarManual(moneda: Moneda): void;
}

interface Dependencias {
  deposito: Deposito;
  automatica?: FuenteTasas;
  ahora?: () => Date;
}

export function fechaLocal(momento: Date): string {
  const partes = [momento.getFullYear(), momento.getMonth() + 1, momento.getDate()];
  return partes.map((parte) => String(parte).padStart(2, '0')).join('-');
}

export function crearServicioTasas({
  deposito,
  automatica = crearDolarApi(),
  ahora = () => new Date(),
}: Dependencias): ServicioTasas {
  const almacen = crearAlmacen(deposito);
  const manual = crearFuenteManual(almacen);

  function disponible(
    moneda: Moneda,
    origen: Origen,
    opciones: CotizacionDolar[],
  ): TasaDisponible | null {
    const preferidas = [almacen.leer(moneda).opcion, opcionPredeterminada(moneda)];
    const elegida =
      preferidas
        .map((opcion) => opciones.find((cotizacion) => cotizacion.opcion === opcion))
        .find((cotizacion) => cotizacion !== undefined) ?? opciones[0];
    return elegida
      ? {
          estado: 'disponible',
          origen,
          elegida,
          opciones,
          antiguedad: antiguedad_tasa(elegida.fecha, fechaLocal(ahora())),
        }
      : null;
  }

  return {
    async consultar(moneda) {
      const fijada = disponible(moneda, 'manual', await manual.obtener(moneda));
      if (fijada) {
        return fijada;
      }
      if (!tieneFuenteAutomatica(moneda)) {
        return { estado: 'ausente', motivo: 'sin_fuente_automatica' };
      }
      const { automaticas } = almacen.leer(moneda);
      const guardada = disponible(moneda, 'guardada', automaticas?.opciones ?? []);
      const instante = ahora().getTime();
      const transcurrido = instante - (automaticas?.obtenida ?? -Infinity);
      if (guardada && transcurrido >= 0 && transcurrido < ESPERA_ENTRE_CONSULTAS) {
        return guardada;
      }
      const opciones = await automatica.obtener(moneda).catch((error: unknown) => {
        console.warn(error);
        return [];
      });
      const nueva = disponible(moneda, 'red', opciones);
      if (!nueva) {
        return guardada ?? { estado: 'ausente', motivo: 'fuente_no_responde' };
      }
      try {
        almacen.cambiar(moneda, (datos) => {
          datos.automaticas = { obtenida: instante, opciones };
        });
      } catch (error) {
        console.warn(error);
      }
      return nueva;
    },
    elegir(moneda, opcion) {
      almacen.cambiar(moneda, (datos) => {
        datos.opcion = opcion;
      });
    },
    fijarManual: (moneda, porDolar, cargosIncluidos) =>
      manual.fijar(moneda, porDolar, fechaLocal(ahora()), cargosIncluidos),
    quitarManual: (moneda) => manual.quitar(moneda),
  };
}

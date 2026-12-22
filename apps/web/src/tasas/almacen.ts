import type { Moneda } from '../wasm/motor_wasm';
import type { CotizacionDolar } from './tipos';

const CLAVE = 'cobro-claro:tasas:1';

export interface TasasDeMoneda {
  automaticas?: { obtenida: number; opciones: CotizacionDolar[] };
  manual?: CotizacionDolar;
  opcion?: string;
}

type Contenido = Partial<Record<Moneda, TasasDeMoneda>>;

export interface AlmacenTasas {
  leer(moneda: Moneda): TasasDeMoneda;
  cambiar(moneda: Moneda, cambio: (datos: TasasDeMoneda) => void): void;
}

export function crearAlmacen(deposito: Storage): AlmacenTasas {
  function cargar(): Contenido {
    try {
      const datos: unknown = JSON.parse(deposito.getItem(CLAVE) ?? '{}');
      return typeof datos === 'object' && datos !== null ? datos : {};
    } catch {
      return {};
    }
  }

  return {
    leer: (moneda) => cargar()[moneda] ?? {},
    cambiar(moneda, cambio) {
      const contenido = cargar();
      const datos = contenido[moneda] ?? {};
      cambio(datos);
      contenido[moneda] = datos;
      deposito.setItem(CLAVE, JSON.stringify(contenido));
    },
  };
}

import { monedas, type Moneda } from '../wasm/motor_wasm';
import { esPorDolarValido, type CotizacionDolar } from './tipos';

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

export type Deposito = Pick<Storage, 'getItem' | 'setItem'>;

function esObjeto(valor: unknown): valor is Record<string, unknown> {
  return typeof valor === 'object' && valor !== null && !Array.isArray(valor);
}

function esCotizacion(valor: unknown, moneda: string): boolean {
  return (
    esObjeto(valor) &&
    valor['moneda'] === moneda &&
    ['opcion', 'nombre', 'fuente'].every((clave) => typeof valor[clave] === 'string') &&
    typeof valor['por_dolar'] === 'string' &&
    esPorDolarValido(valor['por_dolar']) &&
    typeof valor['fecha'] === 'string' &&
    !Number.isNaN(Date.parse(valor['fecha'])) &&
    /^\d{4}-\d{2}-\d{2}$/.test(valor['fecha']) &&
    Array.isArray(valor['cargos_incluidos']) &&
    valor['cargos_incluidos'].every(
      (cargo) =>
        esObjeto(cargo) &&
        typeof cargo['cargo_id'] === 'string' &&
        typeof cargo['porcentaje'] === 'string' &&
        /^\d{1,4}(\.\d{1,6})?$/.test(cargo['porcentaje']),
    )
  );
}

function sonTasas(valor: unknown, moneda: string): boolean {
  if (!esObjeto(valor)) {
    return false;
  }
  const { automaticas, manual, opcion } = valor;
  return (
    (manual === undefined || esCotizacion(manual, moneda)) &&
    (opcion === undefined || typeof opcion === 'string') &&
    (automaticas === undefined ||
      (esObjeto(automaticas) &&
        typeof automaticas['obtenida'] === 'number' &&
        Array.isArray(automaticas['opciones']) &&
        automaticas['opciones'].every((cotizacion) => esCotizacion(cotizacion, moneda))))
  );
}

export function leerTasasGuardadas(texto: string): Contenido | null {
  try {
    const datos: unknown = JSON.parse(texto);
    const conocidas = monedas().map(({ codigo }) => codigo as string);
    return esObjeto(datos) &&
      Object.entries(datos).every(
        ([moneda, tasas]) => conocidas.includes(moneda) && sonTasas(tasas, moneda),
      )
      ? datos
      : null;
  } catch {
    return null;
  }
}

export function crearAlmacen(deposito: Deposito): AlmacenTasas {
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

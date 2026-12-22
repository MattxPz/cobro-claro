import type { CargoIncluido, Moneda } from '../wasm/motor_wasm';
import { esPorDolarValido, type CotizacionDolar, type FuenteTasas } from './tipos';

export const URL_DOLARAPI = 'https://dolarapi.com';

const ESPERA_MAXIMA = 10_000;

interface Serie {
  url: string;
  predeterminada: string;
  cargosIncluidos?: Record<string, CargoIncluido[]>;
}

const SERIES: Partial<Record<Moneda, Serie>> = {
  ARS: {
    url: 'https://dolarapi.com/v1/dolares',
    predeterminada: 'tarjeta',
    cargosIncluidos: {
      tarjeta: [{ cargo_id: 'percepcion_ganancias', porcentaje: '30' }],
    },
  },
  BOB: { url: 'https://bo.dolarapi.com/v1/dolares', predeterminada: 'oficial' },
  BRL: { url: 'https://br.dolarapi.com/v1/cotacoes/usd', predeterminada: 'usd' },
  CLP: { url: 'https://cl.dolarapi.com/v1/cotizaciones/usd', predeterminada: 'usd' },
  COP: { url: 'https://co.dolarapi.com/v1/trm', predeterminada: 'trm' },
  MXN: { url: 'https://mx.dolarapi.com/v1/cotizaciones/usd', predeterminada: 'usd' },
  UYU: { url: 'https://uy.dolarapi.com/v1/cotizaciones', predeterminada: 'usd' },
  VES: { url: 'https://ve.dolarapi.com/v1/dolares', predeterminada: 'oficial' },
};

type Registro = Record<string, unknown>;

function conNumerosExactos(
  _clave: string,
  valor: unknown,
  contexto?: { source?: string },
): unknown {
  return typeof valor === 'number' ? (contexto?.source ?? String(valor)) : valor;
}

function primerTexto(registro: Registro, claves: string[]): string | undefined {
  return claves
    .map((clave) => registro[clave])
    .find((valor): valor is string => typeof valor === 'string' && valor !== '');
}

function leerRegistro(
  moneda: Moneda,
  serie: Serie,
  registro: Registro,
): CotizacionDolar | null {
  const divisa = primerTexto(registro, ['moneda', 'moeda']);
  if (divisa !== undefined && !/^USD(-|$)/.test(divisa)) {
    return null;
  }
  const nombre = primerTexto(registro, ['nombre', 'nome']);
  const opcion = primerTexto(registro, ['casa', 'fuente']) ?? divisa ?? nombre;
  const porDolar = primerTexto(registro, ['venta', 'venda', 'promedio', 'valor']);
  const fecha = primerTexto(registro, ['fechaActualizacion', 'dataAtualizacao'])?.slice(
    0,
    10,
  );
  if (!nombre || !opcion || !porDolar || !esPorDolarValido(porDolar)) {
    return null;
  }
  if (!fecha || !/^\d{4}-\d{2}-\d{2}$/.test(fecha)) {
    return null;
  }
  const id = opcion.toLowerCase();
  return {
    moneda,
    opcion: id,
    nombre,
    por_dolar: porDolar,
    cargos_incluidos: serie.cargosIncluidos?.[id] ?? [],
    fecha,
    fuente: URL_DOLARAPI,
  };
}

export function tieneFuenteAutomatica(moneda: Moneda): boolean {
  return SERIES[moneda] !== undefined;
}

export function opcionPredeterminada(moneda: Moneda): string | undefined {
  return SERIES[moneda]?.predeterminada;
}

export function crearDolarApi(
  pedir: typeof fetch = (...datos) => fetch(...datos),
): FuenteTasas {
  return {
    async obtener(moneda) {
      const serie = SERIES[moneda];
      if (!serie) {
        return [];
      }
      const respuesta = await pedir(serie.url, {
        signal: AbortSignal.timeout(ESPERA_MAXIMA),
      });
      if (!respuesta.ok) {
        throw new Error(`DolarApi respondió ${respuesta.status}`);
      }
      const datos: unknown = JSON.parse(await respuesta.text(), conNumerosExactos);
      const cotizaciones = (Array.isArray(datos) ? datos : [datos])
        .filter((dato): dato is Registro => typeof dato === 'object' && dato !== null)
        .map((registro) => leerRegistro(moneda, serie, registro))
        .filter((cotizacion) => cotizacion !== null);
      if (cotizaciones.length === 0) {
        throw new Error(`DolarApi no devolvió tasas para ${moneda}`);
      }
      return cotizaciones;
    },
  };
}

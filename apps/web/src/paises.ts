import datos from '../../../datos/paises.json';
import { textos } from './textos';
import type { BaseCargo, Cargo, ClaseCargo, Moneda } from './wasm/motor_wasm';

export interface CargoDePais {
  id: string;
  nombre: string;
  clase: ClaseCargo;
  porcentaje: string | null;
  base: BaseCargo;
  opcional: boolean;
  estado: 'verificado' | 'sin_verificar';
  fuentes: string[];
  fecha_verificacion: string;
  nota: string;
}

export interface Pais {
  codigo: string;
  nombre: string;
  moneda: Moneda;
  cargos: CargoDePais[];
}

export interface EdicionCargo {
  porcentaje?: string;
  base?: BaseCargo;
  activo?: boolean;
}

export const COMISION_TARJETA = 'comision_tarjeta';

export const paises = datos.paises as Pais[];

export function cargosDe(
  pais: Pais,
  ediciones: Partial<Record<string, EdicionCargo>> = {},
): Cargo[] {
  const comision = {
    id: COMISION_TARJETA,
    nombre: textos.comisionTarjeta,
    clase: 'comision' as const,
    porcentaje: '0',
    base: 'precio_con_impuestos' as const,
    opcional: false,
  };
  return [...pais.cargos, comision]
    .filter(({ id, opcional }) => ediciones[id]?.activo ?? !opcional)
    .map(({ id, nombre, clase, porcentaje, base }) => {
      const vigente = ediciones[id]?.porcentaje ?? porcentaje;
      return {
        id,
        nombre,
        clase,
        base: ediciones[id]?.base ?? base,
        ...(vigente === null ? {} : { porcentaje: vigente }),
      };
    });
}

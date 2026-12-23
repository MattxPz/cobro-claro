import type { EdicionCargo } from '../paises';
import type { CobroCompartido, Moneda, Suscripcion } from '../wasm/motor_wasm';

export type Tema = 'sistema' | 'claro' | 'oscuro';

export interface PreferenciasAvisos {
  activos: boolean;
  dias: number[];
  hora: string;
  excluidas: string[];
  mostrar_monto: boolean;
}

export const avisosIniciales = (): PreferenciasAvisos => ({
  activos: false,
  dias: [1],
  hora: '09:00',
  excluidas: [],
  mostrar_monto: false,
});

export interface Preferencias {
  pais: string;
  moneda: Moneda;
  confirmado: boolean;
  tema: Tema;
  avisos: PreferenciasAvisos;
  ediciones: Partial<Record<string, Partial<Record<string, EdicionCargo>>>>;
}

export interface Registro {
  suscripcion: Suscripcion;
  incluye_impuestos: boolean;
}

export interface Datos {
  preferencias: Preferencias | null;
  registros: Registro[];
  compartidos: CobroCompartido[];
  tasas: string | null;
}

export interface Guardado {
  version: number;
  datos: unknown;
}

export interface Almacen {
  leer(): Promise<Guardado | null>;
  guardar(guardado: Guardado): Promise<void>;
  borrar(): Promise<void>;
}

export const datosVacios = (): Datos => ({
  preferencias: null,
  registros: [],
  compartidos: [],
  tasas: null,
});

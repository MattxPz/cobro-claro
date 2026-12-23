import type { AvisoProgramado } from '../wasm/motor_wasm';
import type { AvisoDeCorreo } from './cliente';

export const ANTICIPACION_DE_CORREO = 1;
const MAX_AVISOS = 200;
const MAX_NOMBRE = 80;
const INVISIBLES = /[\p{Cc}\u200b-\u200f\u2028-\u202e\u2060-\u206f\ufeff]/gu;

export function limpiarNombre(nombre: string): string {
  return [...nombre.replace(INVISIBLES, ' ').trim()].slice(0, MAX_NOMBRE).join('').trim();
}

export function crearLista(
  avisos: AvisoProgramado[],
  nombreDe: (suscripcionId: string) => string | undefined,
): AvisoDeCorreo[] {
  const unicos = new Map<string, AvisoDeCorreo>();
  for (const { fecha_aviso, cobro } of avisos) {
    const servicio = limpiarNombre(nombreDe(cobro.suscripcion_id) ?? '');
    if (servicio !== '') {
      unicos.set(`${fecha_aviso}|${servicio}`, { fecha: fecha_aviso, servicio });
    }
  }
  return [...unicos.values()].slice(0, MAX_AVISOS);
}

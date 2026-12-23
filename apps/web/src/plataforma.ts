import { descargar } from './descarga';

export const esAndroid = (globalThis as { isTauri?: boolean }).isTauri === true;

export const nativo = () => import('./android');

export async function guardarArchivo(
  texto: string,
  nombre: string,
  tipo: string,
): Promise<boolean> {
  if (esAndroid) {
    return (await nativo()).guardarConSelector(texto, nombre);
  }
  descargar(texto, nombre, tipo);
  return true;
}

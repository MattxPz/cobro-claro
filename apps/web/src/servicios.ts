import datos from '../../../datos/servicios.json';

export type Categoria = keyof typeof datos | 'otros';

export const categorias = [...Object.keys(datos), 'otros'] as Categoria[];

export const servicios = Object.entries(datos)
  .flatMap(([categoria, nombres]) =>
    nombres.map((nombre) => ({ nombre, categoria: categoria as Categoria })),
  )
  .sort((a, b) => a.nombre.localeCompare(b.nombre, 'es'));

export function normalizar(texto: string): string {
  return texto
    .normalize('NFD')
    .replace(/\p{Diacritic}/gu, '')
    .toLowerCase()
    .replace(/\s+/g, ' ')
    .trim();
}

export function sugerir(texto: string, maximo = 5): typeof servicios {
  const buscado = normalizar(texto);
  if (buscado === '') {
    return [];
  }
  const posicion = (nombre: string) => {
    const candidato = normalizar(nombre);
    return candidato.startsWith(buscado) ? 0 : candidato.includes(` ${buscado}`) ? 1 : 2;
  };
  return servicios
    .filter(({ nombre }) => normalizar(nombre).includes(buscado))
    .sort((a, b) => posicion(a.nombre) - posicion(b.nombre))
    .slice(0, maximo);
}

export function categoriaDe(texto: string): Categoria | undefined {
  const buscado = normalizar(texto);
  return servicios.find(({ nombre }) => normalizar(nombre) === buscado)?.categoria;
}

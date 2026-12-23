export type Ruta =
  | {
      pantalla:
        | 'inicio'
        | 'gastos'
        | 'compartidas'
        | 'ajustes'
        | 'agregar'
        | 'calendario'
        | 'avisos'
        | 'perdida';
    }
  | { pantalla: 'detalle' | 'editar' | 'compartir'; id: string };

export const enlaces = {
  inicio: '#/',
  gastos: '#/gastos',
  compartidas: '#/compartidas',
  ajustes: '#/ajustes',
  agregar: '#/agregar',
  calendario: '#/calendario',
  avisos: '#/avisos',
  privacidad: 'https://github.com/MattxPz/cobro-claro/blob/main/docs/PRIVACIDAD.md',
  detalle: (id: string) => `#/suscripcion/${encodeURIComponent(id)}`,
  editar: (id: string) => `#/suscripcion/${encodeURIComponent(id)}/editar`,
  compartir: (id: string) => `#/suscripcion/${encodeURIComponent(id)}/compartir`,
};

export function interpretarRuta(hash: string): Ruta {
  const [seccion = '', id, accion] = hash.replace(/^#?\/?/, '').split('/');
  if (seccion === '') {
    return { pantalla: 'inicio' };
  }
  if (seccion === 'suscripcion' && id) {
    try {
      const decodificado = decodeURIComponent(id);
      if (accion === undefined) {
        return { pantalla: 'detalle', id: decodificado };
      }
      if (accion === 'editar' || accion === 'compartir') {
        return { pantalla: accion, id: decodificado };
      }
    } catch {
      return { pantalla: 'perdida' };
    }
  }
  if (
    id === undefined &&
    (seccion === 'gastos' ||
      seccion === 'compartidas' ||
      seccion === 'ajustes' ||
      seccion === 'agregar' ||
      seccion === 'calendario' ||
      seccion === 'avisos')
  ) {
    return { pantalla: seccion };
  }
  return { pantalla: 'perdida' };
}

export const navegacion = $state({ actual: interpretarRuta(location.hash) });

window.addEventListener('hashchange', () => {
  navegacion.actual = interpretarRuta(location.hash);
});

export function ir(enlace: string): void {
  navegacion.actual = interpretarRuta(enlace);
  location.hash = enlace;
}

export function irSiSigueEn(origen: string, enlace: string): void {
  if (location.hash === origen) {
    location.replace(enlace);
  }
}

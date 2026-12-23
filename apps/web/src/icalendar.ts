export const ANTICIPACIONES = {
  '0': 'PT9H',
  '1': '-PT15H',
  '2': '-P1DT15H',
  '3': '-P2DT15H',
  '7': '-P6DT15H',
} as const;

export type Anticipacion = keyof typeof ANTICIPACIONES;

export interface Evento {
  identificador: string;
  fecha: string;
  titulo: string;
  detalle: string;
}

interface Opciones {
  nombre: string;
  anticipacion: Anticipacion;
  momento: Date;
}

const MAXIMO_OCTETOS = 75;

const codificador = new TextEncoder();

function escapar(texto: string): string {
  return texto
    .replaceAll('\u00a0', ' ')
    .replace(/\r\n?/g, '\n')
    .replace(/[^\P{Cc}\n]/gu, '')
    .replace(/[\\;,]/g, '\\$&')
    .replaceAll('\n', '\\n');
}

function plegar(linea: string): string {
  let salida = '';
  let octetos = 0;
  for (const caracter of linea) {
    const tamano = codificador.encode(caracter).length;
    if (octetos + tamano > MAXIMO_OCTETOS) {
      salida += '\r\n ';
      octetos = 1;
    }
    salida += caracter;
    octetos += tamano;
  }
  return salida;
}

export function crearCalendario(
  eventos: Evento[],
  { nombre, anticipacion, momento }: Opciones,
): string {
  const marca = momento.toISOString().replace(/[-:]|\.\d{3}/g, '');
  const secuencia = Math.floor(momento.getTime() / 60_000);
  const lineas = eventos.flatMap(({ identificador, fecha, titulo, detalle }) => [
    'BEGIN:VEVENT',
    `UID:${escapar(identificador)}@cobro-claro`,
    `DTSTAMP:${marca}`,
    `LAST-MODIFIED:${marca}`,
    `SEQUENCE:${secuencia}`,
    `DTSTART;VALUE=DATE:${fecha.replaceAll('-', '')}`,
    `SUMMARY:${escapar(titulo)}`,
    `DESCRIPTION:${escapar(detalle)}`,
    'TRANSP:TRANSPARENT',
    'BEGIN:VALARM',
    'ACTION:DISPLAY',
    `DESCRIPTION:${escapar(titulo)}`,
    `TRIGGER:${ANTICIPACIONES[anticipacion]}`,
    'END:VALARM',
    'END:VEVENT',
  ]);
  return [
    'BEGIN:VCALENDAR',
    'VERSION:2.0',
    'PRODID:-//Cobro Claro//Cobro Claro//ES',
    'CALSCALE:GREGORIAN',
    `X-WR-CALNAME:${escapar(nombre)}`,
    ...lineas,
    'END:VCALENDAR',
    '',
  ]
    .map(plegar)
    .join('\r\n');
}

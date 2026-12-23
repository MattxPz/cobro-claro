import ICAL from 'ical.js';
import { describe, expect, test } from 'vitest';
import { ANTICIPACIONES, crearCalendario, type Evento } from '../src/icalendar';

const eventos: Evento[] = [
  {
    identificador: 'a-2027-01-1',
    fecha: '2027-01-31',
    titulo: 'Música, video; más\\todo: $\u00a047.600',
    detalle: `Línea uno\nLínea dos 😀 ${'ñandú '.repeat(40)}`,
  },
  {
    identificador: 'b-2027-02-1',
    fecha: '2027-02-28',
    titulo: 'Truco\r\nEND:VEVENT\u0007',
    detalle: 'x',
  },
];

const opciones = {
  nombre: 'Cobro Claro',
  anticipacion: '2',
  momento: new Date('2026-12-22T15:04:05.678Z'),
} as const;

function leer(texto: string) {
  return new ICAL.Component(ICAL.parse(texto) as unknown[])
    .getAllSubcomponents('vevent')
    .map((componente) => ({ componente, evento: new ICAL.Event(componente) }));
}

describe('archivo iCalendar', () => {
  const texto = crearCalendario(eventos, opciones);

  test('usa CRLF, líneas de 75 octetos como máximo y termina bien', () => {
    expect(texto.replaceAll('\r\n', '')).not.toMatch(/[\r\n]/);
    expect(texto.endsWith('END:VCALENDAR\r\n')).toBe(true);
    const lineas = texto.split('\r\n');
    const octetos = lineas.map((linea) => new TextEncoder().encode(linea).length);
    expect(Math.max(...octetos)).toBeLessThanOrEqual(75);
    expect(texto).not.toContain('\ufffd');
    expect(texto).not.toContain('RRULE');
  });

  test('un lector estándar recupera los textos exactos', () => {
    const leidos = leer(texto);
    expect(leidos).toHaveLength(2);
    const [primero, segundo] = leidos.map(({ evento }) => evento);
    expect(primero?.uid).toBe('a-2027-01-1@cobro-claro');
    expect(primero?.summary).toBe('Música, video; más\\todo: $ 47.600');
    expect(primero?.description).toBe(eventos[0]?.detalle);
    expect(primero?.startDate.isDate).toBe(true);
    expect(primero?.startDate.toString()).toBe('2027-01-31');
    expect(primero?.endDate.toString()).toBe('2027-02-01');
    expect(segundo?.summary).toBe('Truco\nEND:VEVENT');
  });

  test('cada evento tiene lo obligatorio una sola vez y su alarma', () => {
    for (const { componente } of leer(texto)) {
      for (const nombre of ['uid', 'dtstamp', 'dtstart', 'sequence', 'summary']) {
        expect(componente.getAllProperties(nombre)).toHaveLength(1);
      }
      const alarma = componente.getFirstSubcomponent('valarm');
      expect(alarma?.getFirstPropertyValue('action')).toBe('DISPLAY');
      expect(alarma?.getFirstPropertyValue('description')).toBeTruthy();
      expect(alarma?.getFirstPropertyValue('trigger')?.toString()).toBe('-P1DT15H');
    }
  });

  test('exportar después conserva el identificador y sube la secuencia', () => {
    const despues = leer(
      crearCalendario(eventos, {
        ...opciones,
        momento: new Date('2026-12-23T00:00:00Z'),
      }),
    );
    const antes = leer(texto);
    expect(despues.map(({ evento }) => evento.uid)).toEqual(
      antes.map(({ evento }) => evento.uid),
    );
    expect(despues[0]?.evento.sequence).toBeGreaterThan(antes[0]?.evento.sequence ?? 0);
  });

  test.each(Object.entries(ANTICIPACIONES))(
    'con %s días de anticipación avisa a las 9',
    (dias, disparador) => {
      const inicio = ICAL.Time.fromDateTimeString('2027-03-10T00:00:00');
      inicio.addDuration(ICAL.Duration.fromString(disparador));
      expect(inicio.toString()).toBe(
        `2027-03-${String(10 - Number(dias)).padStart(2, '0')}T09:00:00`,
      );
    },
  );
});

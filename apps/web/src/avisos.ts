import type { Formatos } from './formatos';
import { textos } from './textos';
import type { AvisoProgramado } from './wasm/motor_wasm';

export const DIAS_PROGRAMADOS = 60;
const RETRASO_ACEPTABLE = 60 * 60 * 1000;

export const ANTICIPACIONES_DE_AVISO = [0, 1, 2, 3, 7];

export interface Notificacion {
  id: number;
  canal: 'cobros' | 'pruebas';
  titulo: string;
  cuerpo: string;
  momento: Date;
}

export interface Pendiente {
  id: number;
  title?: string | null;
  body?: string | null;
  schedule?: { at?: { date?: string } } | null;
}

interface Opciones {
  formatos: Formatos;
  nombreDe: (suscripcionId: string) => string | undefined;
  hora: string;
  mostrarMonto: boolean;
  ahora: Date;
}

function redactar(
  { cobro, dias_anticipacion, resultado, subio_desde }: AvisoProgramado,
  nombre: string,
  { formatos, mostrarMonto }: Opciones,
): Pick<Notificacion, 'canal' | 'titulo' | 'cuerpo'> {
  const t = textos.avisosTelefono;
  const cuando = t.cuando(dias_anticipacion);
  const precio = formatos.dinero(cobro.monto, cobro.moneda);
  const importe =
    resultado.estado === 'calculado'
      ? formatos.dinero(resultado.costo.total, resultado.costo.moneda, false)
      : precio;
  const fecha = formatos.diaYMes(cobro.fecha);
  if (cobro.fin_de_prueba) {
    return {
      canal: 'pruebas',
      titulo: t.tituloPrueba(cuando, nombre),
      cuerpo: mostrarMonto
        ? t.cuerpoPruebaConMonto(fecha, importe)
        : t.cuerpoPrueba(fecha),
    };
  }
  const subida = !subio_desde
    ? ''
    : mostrarMonto
      ? t.subioConMonto(formatos.dinero(subio_desde.monto, subio_desde.moneda), precio)
      : t.subio;
  return {
    canal: 'cobros',
    titulo: t.tituloCobro(cuando, nombre),
    cuerpo: [mostrarMonto ? t.cuerpoConMonto(fecha, importe) : t.cuerpo(fecha), subida]
      .filter(Boolean)
      .join(' '),
  };
}

export function preparar(avisos: AvisoProgramado[], opciones: Opciones): Notificacion[] {
  return avisos.flatMap((aviso) => {
    const nombre = opciones.nombreDe(aviso.cobro.suscripcion_id);
    const momento = new Date(`${aviso.fecha_aviso}T${opciones.hora}:00`);
    return nombre === undefined || momento <= opciones.ahora
      ? []
      : [{ id: aviso.numero, momento, ...redactar(aviso, nombre, opciones) }];
  });
}

export function comparar(
  pendientes: Pendiente[],
  deseadas: Notificacion[],
  ahora: Date,
  reprogramar = false,
): { cancelar: number[]; programar: Notificacion[] } {
  const instante = ({ schedule }: Pendiente) => Date.parse(schedule?.at?.date ?? '');
  const actuales = new Map(pendientes.map((pendiente) => [pendiente.id, pendiente]));
  const ids = new Set(deseadas.map(({ id }) => id));
  const porLlegar = (pendiente: Pendiente) => {
    const retraso = ahora.getTime() - instante(pendiente);
    return retraso >= 0 && retraso < RETRASO_ACEPTABLE;
  };
  return {
    cancelar: pendientes
      .filter((pendiente) => !ids.has(pendiente.id) && !porLlegar(pendiente))
      .map(({ id }) => id),
    programar: deseadas.filter(({ id, titulo, cuerpo, momento }) => {
      const actual = actuales.get(id);
      return (
        reprogramar ||
        !actual ||
        actual.title !== titulo ||
        actual.body !== cuerpo ||
        instante(actual) !== momento.getTime()
      );
    }),
  };
}

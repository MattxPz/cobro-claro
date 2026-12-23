import type { Pais } from './paises';
import { textos } from './textos';
import { importe, type Ciclo, type Moneda, type Suscripcion } from './wasm/motor_wasm';

const SIGNOS: Record<Moneda, string> = {
  USD: '$',
  ARS: '$',
  COP: '$',
  CLP: '$',
  VES: 'Bs.',
  MXN: '$',
  PEN: 'S/',
  BRL: 'R$',
  UYU: '$',
  BOB: 'Bs',
};

const SIN_CENTAVOS: readonly Moneda[] = ['ARS', 'COP', 'CLP'];

export interface Formatos {
  idiomaNumeros: string;
  separador: ',' | '.';
  dinero(monto: bigint, moneda: Moneda, exacto?: boolean): string;
  dineroConSigno(monto: bigint, moneda: Moneda): string;
  numero(decimal: string): string;
  editable(monto: bigint, moneda: Moneda): string;
  decimalEditable(decimal: string): string;
  dia(fecha: string): string;
  diaSemana(fecha: string): string;
  diaSemanaCorto(fecha: string): string;
  diaYMes(fecha: string): string;
  fecha(fecha: string): string;
  mes(fecha: string): string;
}

export function crearFormatos(pais: Pais, propia: Moneda): Formatos {
  const idioma = `es-${pais.codigo}`;
  const idiomaNumeros = pais.codigo === 'BR' ? 'pt-BR' : idioma;
  const separador = new Intl.NumberFormat(idiomaNumeros)
    .formatToParts(1.5)
    .find(({ type }) => type === 'decimal')?.value;
  const fechas = (opciones: Intl.DateTimeFormatOptions) => {
    const formato = new Intl.DateTimeFormat(idioma, { ...opciones, timeZone: 'UTC' });
    return (fecha: string) => formato.format(new Date(fecha));
  };
  const numeros = (minimo: number, maximo: number) =>
    new Intl.NumberFormat(idiomaNumeros, {
      useGrouping: 'always',
      minimumFractionDigits: minimo,
      maximumFractionDigits: maximo,
    });
  const cifra = (decimal: string, enteros: boolean) => {
    const [, fraccion = ''] = decimal.split('.');
    const conDecimales = !enteros && /[1-9]/.test(fraccion);
    const digitos = conDecimales ? fraccion.length : 0;
    return numeros(digitos, digitos).format(decimal as Intl.StringNumericLiteral);
  };

  function dinero(monto: bigint, moneda: Moneda, exacto = true): string {
    const decimal = importe(monto, moneda);
    const redondeado = cifra(decimal, !exacto && SIN_CENTAVOS.includes(moneda));
    const texto =
      monto !== 0n && /^-?0$/.test(redondeado) ? cifra(decimal, false) : redondeado;
    const local = moneda === propia && moneda === pais.moneda;
    return `${local ? SIGNOS[moneda] : moneda}\u00a0${texto}`;
  }

  const conComa = separador === ',';
  const corto = fechas({ weekday: 'short' });
  return {
    separador: conComa ? ',' : '.',
    idiomaNumeros,
    dinero,
    dineroConSigno: (monto, moneda) =>
      monto > 0n ? `+${dinero(monto, moneda, false)}` : dinero(monto, moneda, false),
    numero: (decimal) => cifra(decimal, false),
    editable: (monto, moneda) => cifraEditable(importe(monto, moneda), conComa),
    decimalEditable: (decimal) => cifraEditable(decimal, conComa),
    dia: fechas({ day: 'numeric' }),
    diaSemana: fechas({ weekday: 'long' }),
    diaSemanaCorto: (fecha) => corto(fecha).replace('.', '').slice(0, 3),
    diaYMes: fechas({ day: 'numeric', month: 'long' }),
    fecha: fechas({ day: 'numeric', month: 'long', year: 'numeric' }),
    mes: fechas({ month: 'long' }),
  };
}

function cifraEditable(decimal: string, conComa: boolean): string {
  const [enteros = '0', fraccion = ''] = decimal.split('.');
  const visible = /[1-9]/.test(fraccion) ? fraccion : '';
  return visible === '' ? enteros : `${enteros}${conComa ? ',' : '.'}${visible}`;
}

export function conMayuscula(texto: string): string {
  return texto.replace(/^./u, (letra) => letra.toUpperCase());
}

export function textoCiclo(ciclo: Ciclo): string {
  switch (ciclo.tipo) {
    case 'cada_n_dias':
      return textos.ciclos.dias(ciclo.dias);
    case 'cada_n_meses':
      return textos.ciclos.meses(ciclo.meses);
    default:
      return textos.ciclos[ciclo.tipo];
  }
}

export function cicloDe({ calendarios, ciclo }: Suscripcion): Ciclo {
  return calendarios?.at(-1)?.ciclo ?? ciclo;
}

export function textoCategoria(categoria: string): string {
  return textos.categorias[categoria] ?? categoria;
}

export function enumerar(nombres: string[]): string {
  return new Intl.ListFormat('es', { type: 'conjunction' }).format(nombres);
}

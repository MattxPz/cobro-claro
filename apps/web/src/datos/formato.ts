import { ANTICIPACIONES_DE_AVISO } from '../avisos';
import { paises, type EdicionCargo } from '../paises';
import { leerTasasGuardadas } from '../tasas/almacen';
import { fechaLocal } from '../tasas/servicio';
import {
  monedas,
  pagos_pendientes,
  reconocer_pausa,
  saldos,
  validar_suscripciones,
  type CobroCompartido,
  type Suscripcion,
} from '../wasm/motor_wasm';
import {
  avisosIniciales,
  type Datos,
  type Guardado,
  type Preferencias,
  type PreferenciasAvisos,
  type Registro,
} from './tipos';

export const VERSION = 4;

const FORMATO = 'cobro-claro';

export type Migraciones = Partial<Record<number, (datos: unknown) => unknown>>;

function conAvisos(datos: unknown): unknown {
  if (!esObjeto(datos) || !esObjeto(datos['preferencias'])) {
    return datos;
  }
  return {
    ...datos,
    preferencias: { ...datos['preferencias'], avisos: avisosIniciales() },
  };
}

function conPausas(datos: unknown): unknown {
  if (!esObjeto(datos) || !Array.isArray(datos['registros'])) {
    return datos;
  }
  const { registros, compartidos } = datos;
  const cobros = (Array.isArray(compartidos) ? compartidos : []) as CobroCompartido[];
  const hoy = fechaLocal(new Date());
  return {
    ...datos,
    registros: registros.map((registro: Registro) => ({
      ...registro,
      suscripcion: reconocer_pausa(
        registro.suscripcion,
        cobros
          .filter(({ suscripcion_id }) => suscripcion_id === registro.suscripcion.id)
          .map(({ fecha }) => fecha),
        hoy,
      ),
    })),
  };
}

const MIGRACIONES: Migraciones = {
  1: (datos) => datos,
  2: conAvisos,
  3: conPausas,
};

export type MotivoCopia =
  'no_es_json' | 'no_es_copia' | 'version_nueva' | 'datos_invalidos';

export class ErrorCopia extends Error {
  constructor(
    readonly motivo: MotivoCopia,
    causa?: unknown,
  ) {
    super(motivo, { cause: causa });
  }
}

type Objeto = Record<string, unknown>;

function esObjeto(valor: unknown): valor is Objeto {
  return typeof valor === 'object' && valor !== null && !Array.isArray(valor);
}

function exigir(condicion: boolean, detalle: string): asserts condicion {
  if (!condicion) {
    throw new ErrorCopia('datos_invalidos', detalle);
  }
}

export function esEnlaceSeguro(texto: string): boolean {
  return /^https?:\/\/[^\s]+$/i.test(texto) && URL.canParse(texto);
}

function validarEdicion(valor: unknown): EdicionCargo {
  exigir(esObjeto(valor), 'edicion');
  const { porcentaje, activo } = valor;
  exigir(
    porcentaje === undefined ||
      (typeof porcentaje === 'string' &&
        /^(0|[1-9]\d{0,3})(\.\d{1,6})?$/.test(porcentaje)),
    'porcentaje',
  );
  exigir(activo === undefined || typeof activo === 'boolean', 'activo');
  return {
    ...(porcentaje === undefined ? {} : { porcentaje }),
    ...(activo === undefined ? {} : { activo }),
  };
}

function validarAvisos(valor: unknown): PreferenciasAvisos {
  exigir(esObjeto(valor), 'avisos');
  const { activos, dias, hora, excluidas, mostrar_monto } = valor;
  exigir(typeof activos === 'boolean' && typeof mostrar_monto === 'boolean', 'avisos');
  exigir(
    Array.isArray(dias) &&
      dias.length > 0 &&
      dias.every((dia) => ANTICIPACIONES_DE_AVISO.includes(dia as number)),
    'dias',
  );
  exigir(typeof hora === 'string' && /^([01]\d|2[0-3]):[0-5]\d$/.test(hora), 'hora');
  exigir(
    Array.isArray(excluidas) && excluidas.every((id) => typeof id === 'string'),
    'excluidas',
  );
  return {
    activos,
    dias: dias as number[],
    hora,
    excluidas: excluidas as string[],
    mostrar_monto,
  };
}

function validarPreferencias(valor: unknown): Preferencias | null {
  if (valor === null) {
    return null;
  }
  exigir(esObjeto(valor), 'preferencias');
  const { pais, moneda, confirmado, tema, avisos, ediciones } = valor;
  const codigo = monedas().find((conocida) => conocida.codigo === moneda)?.codigo;
  exigir(
    paises.some((conocido) => conocido.codigo === pais),
    'pais',
  );
  exigir(codigo !== undefined, 'moneda');
  exigir(typeof confirmado === 'boolean', 'confirmado');
  exigir(tema === 'sistema' || tema === 'claro' || tema === 'oscuro', 'tema');
  exigir(esObjeto(ediciones), 'ediciones');
  return {
    pais: String(pais),
    moneda: codigo,
    confirmado,
    tema,
    avisos: validarAvisos(avisos),
    ediciones: Object.fromEntries(
      Object.entries(ediciones).map(([codigoPais, cambios]) => {
        exigir(esObjeto(cambios), 'ediciones');
        const validas = Object.entries(cambios).map(([id, edicion]) => [
          id,
          validarEdicion(edicion),
        ]);
        return [codigoPais, Object.fromEntries(validas)];
      }),
    ),
  };
}

function validarDatos(valor: unknown): Datos {
  exigir(esObjeto(valor), 'datos');
  const { preferencias, registros, compartidos, tasas } = valor;
  exigir(Array.isArray(registros) && Array.isArray(compartidos), 'listas');
  exigir(tasas === null || typeof tasas === 'string', 'tasas');
  exigir(tasas === null || leerTasasGuardadas(tasas) !== null, 'tasas');
  registros.forEach((registro) => {
    exigir(esObjeto(registro) && esObjeto(registro['suscripcion']), 'registro');
    exigir(typeof registro['incluye_impuestos'] === 'boolean', 'incluye_impuestos');
  });
  const suscripciones = validar_suscripciones(
    registros.map((registro: Registro) => registro.suscripcion),
  );
  suscripciones.forEach(({ id, nombre, enlace_cancelacion }) => {
    exigir(id !== '' && nombre.trim() !== '', 'nombre');
    exigir(
      enlace_cancelacion === undefined || esEnlaceSeguro(enlace_cancelacion),
      'enlace',
    );
  });
  const divididos = compartidos as CobroCompartido[];
  saldos(divididos);
  divididos.forEach((cobro) => {
    const suya = suscripciones.find(({ id }) => id === cobro.suscripcion_id);
    exigir(suya !== undefined, 'compartidos');
    pagos_pendientes(suya, cobro);
  });
  return {
    preferencias: validarPreferencias(preferencias),
    registros: suscripciones.map((suscripcion: Suscripcion, indice) => ({
      suscripcion,
      incluye_impuestos: (registros[indice] as Registro).incluye_impuestos,
    })),
    compartidos: divididos,
    tasas,
  };
}

export function migrar(
  { version, datos }: Guardado,
  migraciones: Migraciones = MIGRACIONES,
  destino = VERSION,
): unknown {
  exigir(Number.isInteger(version) && version >= 1, 'version');
  if (version > destino) {
    throw new ErrorCopia('version_nueva');
  }
  let actuales = datos;
  for (let desde = version; desde < destino; desde += 1) {
    const paso = migraciones[desde];
    exigir(paso !== undefined, `migracion ${desde}`);
    actuales = paso(actuales);
  }
  return actuales;
}

export function interpretar(guardado: Guardado): Datos {
  try {
    return validarDatos(migrar(guardado));
  } catch (error) {
    throw error instanceof ErrorCopia ? error : new ErrorCopia('datos_invalidos', error);
  }
}

export function escribirCopia(datos: Datos, momento: Date): string {
  return JSON.stringify(
    { formato: FORMATO, version: VERSION, creada: momento.toISOString(), datos },
    (_clave, valor: unknown) =>
      typeof valor === 'bigint' ? { entero: valor.toString() } : valor,
    2,
  );
}

function conEnteros(_clave: string, valor: unknown): unknown {
  if (esObjeto(valor) && Object.keys(valor).length === 1) {
    const { entero } = valor;
    if (typeof entero === 'string' && /^-?\d{1,19}$/.test(entero)) {
      return BigInt(entero);
    }
  }
  return valor;
}

export function leerCopia(texto: string): Datos {
  let copia: unknown;
  try {
    copia = JSON.parse(texto, conEnteros);
  } catch (error) {
    throw new ErrorCopia('no_es_json', error);
  }
  if (!esObjeto(copia) || copia['formato'] !== FORMATO) {
    throw new ErrorCopia('no_es_copia');
  }
  return interpretar({ version: copia['version'] as number, datos: copia['datos'] });
}

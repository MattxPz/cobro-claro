const ESPERA = 15_000;
const CLAVE = /^[\w-]{43}$/;

export interface AvisoDeCorreo {
  fecha: string;
  servicio: string;
}

export interface Lista {
  zona: string;
  avisos: AvisoDeCorreo[];
}

export type MotivoCorreo =
  'invalido' | 'demasiadas' | 'sin_cupo' | 'sin_acceso' | 'sin_conexion' | 'temporal';

export class ErrorCorreo extends Error {
  constructor(readonly motivo: MotivoCorreo) {
    super(motivo);
  }
}

const MOTIVOS: Partial<Record<string, MotivoCorreo>> = {
  invalido: 'invalido',
  tamano: 'invalido',
  demasiadas: 'demasiadas',
  sin_cupo: 'sin_cupo',
  sin_acceso: 'sin_acceso',
};

type Pedir = typeof fetch;

export function crearCliente(
  servidor: string,
  pedir: Pedir = (...datos) => fetch(...datos),
) {
  async function llamar(
    metodo: string,
    ruta: string,
    { clave, cuerpo }: { clave?: string; cuerpo?: unknown } = {},
  ): Promise<Record<string, unknown>> {
    let respuesta: Response;
    try {
      respuesta = await pedir(`${servidor}${ruta}`, {
        method: metodo,
        credentials: 'omit',
        cache: 'no-store',
        signal: AbortSignal.timeout(ESPERA),
        headers: {
          ...(clave === undefined ? {} : { authorization: `Bearer ${clave}` }),
          ...(cuerpo === undefined ? {} : { 'content-type': 'application/json' }),
        },
        ...(cuerpo === undefined ? {} : { body: JSON.stringify(cuerpo) }),
      });
    } catch {
      throw new ErrorCorreo('sin_conexion');
    }
    if (respuesta.status === 204) {
      return {};
    }
    const datos = (await respuesta.json().catch(() => null)) as Record<
      string,
      unknown
    > | null;
    if (!respuesta.ok || typeof datos !== 'object' || datos === null) {
      throw new ErrorCorreo(MOTIVOS[String(datos?.['error'])] ?? 'temporal');
    }
    return datos;
  }

  return {
    async registrar(correo: string, lista: Lista): Promise<string> {
      const { clave } = await llamar('POST', '/registro', {
        cuerpo: { correo, ...lista },
      });
      if (typeof clave !== 'string' || !CLAVE.test(clave)) {
        throw new ErrorCorreo('temporal');
      }
      return clave;
    },
    async consultar(clave: string): Promise<boolean> {
      return (await llamar('GET', '/estado', { clave }))['confirmado'] === true;
    },
    async cambiar(clave: string, lista: Lista): Promise<boolean> {
      const datos = await llamar('PUT', '/avisos', { clave, cuerpo: lista });
      return datos['confirmado'] === true;
    },
    async borrar(clave: string): Promise<void> {
      await llamar('DELETE', '/registro', { clave });
    },
  };
}

export type Cliente = ReturnType<typeof crearCliente>;

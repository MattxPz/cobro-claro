import { crearCliente, ErrorCorreo, type Cliente, type Lista } from './cliente';
import { leerServidor } from './direccion';

const LUGAR = 'cobro-claro-correo';
const RENOVACION = 7 * 24 * 60 * 60 * 1000;

export type Fase =
  'apagado' | 'pendiente' | 'activo' | 'borrando' | 'vencido' | 'perdido';

interface Guardado {
  fase: Fase;
  correo: string;
  clave: string;
  enviada: string;
  momento: number;
}

const VACIO: Guardado = {
  fase: 'apagado',
  correo: '',
  clave: '',
  enviada: '',
  momento: 0,
};
const FASES: unknown[] = [
  'apagado',
  'pendiente',
  'activo',
  'borrando',
  'vencido',
  'perdido',
] satisfies Fase[];

function leer(deposito: Storage): Guardado {
  try {
    const guardado = JSON.parse(deposito.getItem(LUGAR) ?? 'null') as Guardado | null;
    return guardado &&
      FASES.includes(guardado.fase) &&
      [guardado.correo, guardado.clave, guardado.enviada].every(
        (valor) => typeof valor === 'string',
      ) &&
      Number.isFinite(guardado.momento)
      ? guardado
      : VACIO;
  } catch {
    return VACIO;
  }
}

export class RegistroDeCorreo {
  datos = $state.raw<Guardado>(VACIO);
  fallo = $state(false);
  pulso = $state(0);
  readonly disponible: boolean;

  #cliente: Cliente | null;
  #deposito: Storage;
  #cola: Promise<unknown> = Promise.resolve();

  constructor(cliente: Cliente | null, deposito: Storage = localStorage) {
    this.#cliente = cliente;
    this.#deposito = deposito;
    this.disponible = cliente !== null;
    if (cliente) {
      this.datos = leer(deposito);
      window.addEventListener('storage', ({ key }) => {
        if (key === LUGAR || key === null) {
          this.datos = leer(deposito);
        }
      });
      window.addEventListener('online', () => (this.pulso += 1));
      document.addEventListener('visibilitychange', () => {
        if (document.visibilityState === 'visible') {
          this.pulso += 1;
        }
      });
    }
  }

  get encendido(): boolean {
    return this.datos.fase === 'pendiente' || this.datos.fase === 'activo';
  }

  #guardar(cambio: Partial<Guardado>): void {
    const nuevos = { ...this.datos, ...cambio };
    if (nuevos.fase === 'apagado') {
      this.#deposito.removeItem(LUGAR);
    } else {
      this.#deposito.setItem(LUGAR, JSON.stringify(nuevos));
    }
    this.datos = nuevos;
  }

  #encolar<T>(tarea: () => Promise<T>): Promise<T> {
    const resultado = this.#cola.then(tarea);
    this.#cola = resultado.catch(() => undefined);
    return resultado;
  }

  pedir(correo: string, lista: Lista): Promise<void> {
    return this.#encolar(async () => {
      const cliente = this.#cliente;
      if (!cliente) {
        return;
      }
      const clave = await cliente.registrar(correo, lista);
      this.fallo = false;
      this.#guardar({
        fase: 'pendiente',
        correo,
        clave,
        enviada: JSON.stringify(lista),
        momento: Date.now(),
      });
    });
  }

  sincronizar(lista: Lista): Promise<void> {
    return this.#encolar(async () => {
      const { fase, clave, enviada, momento } = this.datos;
      const cliente = this.#cliente;
      if (!cliente || !clave) {
        return;
      }
      try {
        if (fase === 'borrando') {
          await this.#borrar(cliente, clave);
        } else if (this.encendido) {
          const texto = JSON.stringify(lista);
          const cambio = texto !== enviada || Date.now() - momento > RENOVACION;
          if (cambio || fase === 'pendiente') {
            const confirmado = cambio
              ? await cliente.cambiar(clave, lista)
              : await cliente.consultar(clave);
            if (cambio || confirmado) {
              this.#guardar({
                fase: confirmado ? 'activo' : 'pendiente',
                ...(cambio ? { enviada: texto, momento: Date.now() } : {}),
              });
            }
          }
        }
        this.fallo = false;
      } catch (error) {
        if (error instanceof ErrorCorreo && error.motivo === 'sin_acceso') {
          this.#guardar({
            ...VACIO,
            fase: fase === 'pendiente' ? 'vencido' : 'perdido',
          });
        } else {
          this.fallo = true;
        }
      }
    });
  }

  async #borrar(cliente: Cliente, clave: string): Promise<void> {
    try {
      await cliente.borrar(clave);
    } catch (error) {
      if (!(error instanceof ErrorCorreo && error.motivo === 'sin_acceso')) {
        throw error;
      }
    }
    this.#guardar(VACIO);
  }

  apagar(): Promise<void> {
    return this.#encolar(async () => {
      const { clave } = this.datos;
      if (!this.#cliente || !clave) {
        this.#guardar(VACIO);
        return;
      }
      this.#guardar({ ...VACIO, fase: 'borrando', clave });
      try {
        await this.#borrar(this.#cliente, clave);
        this.fallo = false;
      } catch {
        this.fallo = true;
      }
    });
  }
}

const servidor = leerServidor(
  import.meta.env['VITE_SERVIDOR_CORREO'] as string | undefined,
);

export const correo = new RegistroDeCorreo(servidor ? crearCliente(servidor) : null);

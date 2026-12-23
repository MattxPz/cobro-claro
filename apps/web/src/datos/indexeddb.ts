import type { Almacen, Guardado } from './tipos';

const BASE = 'cobro-claro';
const TABLA = 'documento';
const CLAVE = 'actual';

function abrir(): Promise<IDBDatabase> {
  return new Promise((resolver, rechazar) => {
    const peticion = indexedDB.open(BASE, 1);
    peticion.onupgradeneeded = () => peticion.result.createObjectStore(TABLA);
    peticion.onsuccess = () => resolver(peticion.result);
    peticion.onerror = () => rechazar(peticion.error);
    peticion.onblocked = () => rechazar(new Error('Base de datos bloqueada'));
  });
}

export async function conservar(): Promise<void> {
  try {
    if (!(await navigator.storage?.persisted?.())) {
      await navigator.storage?.persist?.();
    }
  } catch (error) {
    console.warn(error);
  }
}

export function crearAlmacenIndexedDb(): Almacen {
  let conexion: Promise<IDBDatabase> | undefined;

  function conectar(): Promise<IDBDatabase> {
    conexion ??= abrir().then(
      (base) => {
        base.onclose = () => (conexion = undefined);
        base.onversionchange = () => {
          base.close();
          conexion = undefined;
        };
        return base;
      },
      (error: unknown) => {
        conexion = undefined;
        throw error;
      },
    );
    return conexion;
  }

  async function operar<T>(
    modo: IDBTransactionMode,
    accion: (tabla: IDBObjectStore) => IDBRequest<T>,
  ): Promise<T> {
    const base = await conectar();
    return new Promise((resolver, rechazar) => {
      const transaccion = base.transaction(TABLA, modo);
      const peticion = accion(transaccion.objectStore(TABLA));
      transaccion.oncomplete = () => resolver(peticion.result);
      transaccion.onerror = () => rechazar(transaccion.error);
      transaccion.onabort = () => rechazar(transaccion.error);
    });
  }

  return {
    async leer() {
      const guardado = await operar<Guardado | undefined>('readonly', (tabla) =>
        tabla.get(CLAVE),
      );
      return guardado ?? null;
    },
    async guardar(guardado) {
      await operar('readwrite', (tabla) => tabla.put(guardado, CLAVE));
    },
    async borrar() {
      await operar('readwrite', (tabla) => tabla.delete(CLAVE));
    },
  };
}

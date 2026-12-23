import type { Permiso } from './android';
import { DIAS_PROGRAMADOS, preparar, type Notificacion } from './avisos';
import { estado } from './estado.svelte';
import { esAndroid, nativo } from './plataforma';
import { avisos_programados } from './wasm/motor_wasm';

export const programacion = $state({
  permiso: 'pendiente' as Permiso,
  revisado: false,
  cantidad: 0,
  fallo: false,
  pulso: 0,
});

let cola: Promise<void> = Promise.resolve();

export function deseadas(): Notificacion[] | null {
  const { avisos } = estado.preferencias;
  if (!estado.datos.preferencias || !avisos.activos) {
    return null;
  }
  return preparar(
    avisos_programados(
      estado.conCargos.filter(
        ({ suscripcion }) => !avisos.excluidas.includes(suscripcion.id),
      ),
      estado.contexto,
      DIAS_PROGRAMADOS,
      avisos.dias,
    ),
    {
      formatos: estado.formatos,
      nombreDe: (id) => estado.registro(id)?.suscripcion.nombre,
      hora: avisos.hora,
      mostrarMonto: avisos.mostrar_monto,
      ahora: new Date(),
    },
  );
}

async function aplicar(notificaciones: Notificacion[] | null): Promise<void> {
  try {
    const { cancelarTodo, consultarPermiso, sincronizar } = await nativo();
    programacion.permiso = await consultarPermiso();
    programacion.revisado = true;
    if (notificaciones && programacion.permiso === 'concedido') {
      await sincronizar(notificaciones);
      programacion.cantidad = notificaciones.length;
    } else {
      await cancelarTodo();
      programacion.cantidad = 0;
    }
    programacion.fallo = false;
  } catch (error) {
    console.error(error);
    programacion.fallo = true;
  }
}

export function programar(notificaciones: Notificacion[] | null): Promise<void> {
  cola = cola.then(() => aplicar(notificaciones));
  return cola;
}

export async function activar(): Promise<boolean> {
  const { consultarPermiso, pedirPermiso } = await nativo();
  programacion.permiso = await consultarPermiso();
  if (programacion.permiso !== 'concedido') {
    programacion.permiso = await pedirPermiso();
  }
  return programacion.permiso === 'concedido';
}

if (esAndroid) {
  document.addEventListener('visibilitychange', () => {
    if (document.visibilityState === 'visible') {
      programacion.pulso += 1;
    }
  });
}

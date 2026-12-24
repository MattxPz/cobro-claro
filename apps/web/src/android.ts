import { onBackButtonPress } from '@tauri-apps/api/app';
import { invoke } from '@tauri-apps/api/core';
import { save } from '@tauri-apps/plugin-dialog';
import { writeTextFile } from '@tauri-apps/plugin-fs';
import { comparar, type Notificacion, type Pendiente } from './avisos';
import { textos } from './textos';

const TANDA = 50;
const PRIVADA = 0;
const IMPORTANCIA_NORMAL = 3;
const ID_PRUEBA = 0;
const ICONO = 'ic_aviso';
const COLOR_ICONO = '#de5f0b';

let recienAbierta = true;

export type Permiso = 'concedido' | 'pendiente' | 'rechazado';

const llamar = <T>(orden: string, datos?: Record<string, unknown>) =>
  invoke<T>(`plugin:notification|${orden}`, datos);

export async function guardarConSelector(
  texto: string,
  nombre: string,
): Promise<boolean> {
  const extension = nombre.split('.').at(-1) ?? '';
  const ruta = await save({
    defaultPath: nombre,
    filters: [{ name: nombre, extensions: [extension] }],
  });
  if (ruta === null) {
    return false;
  }
  await writeTextFile(ruta, texto);
  return true;
}

export async function alVolver(accion: () => void): Promise<() => void> {
  const escucha = await onBackButtonPress(accion);
  return () => void escucha.unregister();
}

export async function consultarPermiso(): Promise<Permiso> {
  const concedido = await llamar<boolean | null>('is_permission_granted');
  if (concedido === null) {
    return 'pendiente';
  }
  return concedido ? 'concedido' : 'rechazado';
}

export async function pedirPermiso(): Promise<Permiso> {
  return (await llamar<string>('request_permission')) === 'granted'
    ? 'concedido'
    : 'rechazado';
}

async function crearCanales(): Promise<void> {
  for (const [id, { nombre, detalle }] of Object.entries(textos.avisosTelefono.canales)) {
    await llamar('create_channel', {
      id,
      name: nombre,
      description: detalle,
      importance: IMPORTANCIA_NORMAL,
      visibility: PRIVADA,
      vibration: true,
    });
  }
}

function comoNativa(
  { id, canal, titulo, cuerpo, momento }: Notificacion,
  programada: boolean,
) {
  const nativa = {
    id,
    title: titulo,
    body: cuerpo,
    channelId: canal,
    icon: ICONO,
    iconColor: COLOR_ICONO,
    visibility: PRIVADA,
    autoCancel: true,
    ...(programada
      ? {
          schedule: {
            at: { date: momento.toISOString(), repeating: false, allowWhileIdle: true },
          },
        }
      : {}),
  };
  return { ...nativa, sourceJson: JSON.stringify(nativa) };
}

async function leerPendientes(): Promise<Pendiente[]> {
  try {
    const pendientes = await llamar<Pendiente[]>('get_pending');
    if (
      Array.isArray(pendientes) &&
      pendientes.every(({ id, schedule }) => Number.isInteger(id) && schedule?.at?.date)
    ) {
      return pendientes;
    }
  } catch (error) {
    console.warn(error);
  }
  await llamar('cancel');
  return [];
}

export async function sincronizar(deseadas: Notificacion[]): Promise<void> {
  await crearCanales();
  const { cancelar, programar } = comparar(
    await leerPendientes(),
    deseadas,
    new Date(),
    recienAbierta,
  );
  if (cancelar.length > 0) {
    await llamar('cancel', { notifications: cancelar });
  }
  for (let inicio = 0; inicio < programar.length; inicio += TANDA) {
    await llamar('batch', {
      notifications: programar
        .slice(inicio, inicio + TANDA)
        .map((notificacion) => comoNativa(notificacion, true)),
    });
  }
  recienAbierta = false;
}

export async function cancelarTodo(): Promise<void> {
  await llamar('cancel');
}

export async function enviarPrueba(): Promise<void> {
  const { pruebaTitulo, pruebaCuerpo } = textos.avisosTelefono;
  await crearCanales();
  await llamar('batch', {
    notifications: [
      comoNativa(
        {
          id: ID_PRUEBA,
          canal: 'cobros',
          titulo: pruebaTitulo,
          cuerpo: pruebaCuerpo,
          momento: new Date(),
        },
        false,
      ),
    ],
  });
}

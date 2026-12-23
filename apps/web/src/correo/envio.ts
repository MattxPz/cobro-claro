import { DIAS_PROGRAMADOS } from '../avisos';
import { estado } from '../estado.svelte';
import { avisos_programados } from '../wasm/motor_wasm';
import type { Lista } from './cliente';
import { ANTICIPACION_DE_CORREO, crearLista } from './lista';

export function listaParaCorreo(): Lista {
  const { excluidas } = estado.preferencias.avisos;
  const avisos = avisos_programados(
    estado.conCargos.filter(({ suscripcion }) => !excluidas.includes(suscripcion.id)),
    estado.contexto,
    DIAS_PROGRAMADOS,
    [ANTICIPACION_DE_CORREO],
  );
  return {
    zona: Intl.DateTimeFormat().resolvedOptions().timeZone,
    avisos: crearLista(avisos, (id) => estado.registro(id)?.suscripcion.nombre),
  };
}

import { textos } from './textos';
import type { Division, Reparto, Suscripcion } from './wasm/motor_wasm';

export const YO = 'yo';

export function idsDe({ division, pagador }: Reparto): string[] {
  const { tipo } = division;
  if (tipo === 'partes_iguales') {
    return division.participantes;
  }
  return tipo === 'porcentajes'
    ? division.partes.map(({ participante_id }) => participante_id)
    : [pagador, ...division.montos.map(({ participante_id }) => participante_id)];
}

export function repartoActual({ repartos }: Suscripcion): Reparto | undefined {
  const ultimo = repartos?.at(-1);
  return ultimo && idsDe(ultimo).length > 1 ? ultimo : undefined;
}

export function nombreDe(suscripcion: Suscripcion | undefined, id: string): string {
  if (id === YO) {
    return textos.compartir.yo;
  }
  return suscripcion?.participantes?.find((persona) => persona.id === id)?.nombre ?? id;
}

export type TipoDivision = Division['tipo'];

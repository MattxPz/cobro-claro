<script lang="ts">
  import { tick } from 'svelte';
  import Campo from '../componentes/Campo.svelte';
  import Icono from '../componentes/Icono.svelte';
  import type { Registro } from '../datos/tipos';
  import { mensajeDe } from '../errores';
  import { estado } from '../estado.svelte';
  import { nuevoId } from '../identificador';
  import { idsDe, nombreDe, repartoActual, YO, type TipoDivision } from '../reparto';
  import { enlaces, irSiSigueEn } from '../ruta.svelte';
  import { normalizar } from '../servicios';
  import { textos } from '../textos';
  import {
    leer_monto,
    leer_porcentaje,
    registrar_reparto,
    type Division,
    type Participante,
  } from '../wasm/motor_wasm';

  const { registro }: { registro: Registro } = $props();
  const t = textos.compartir;
  const origen = location.hash;
  const suscripcion = (() => registro.suscripcion)();
  const previo = repartoActual(suscripcion);
  const propia = estado.preferencias.moneda;

  function valoresPrevios(): Record<string, string> {
    if (previo?.division.tipo === 'porcentajes') {
      return Object.fromEntries(
        previo.division.partes.map(({ participante_id, porcentaje }) => [
          participante_id,
          estado.formatos.decimalEditable(porcentaje),
        ]),
      );
    }
    if (previo?.division.tipo === 'montos_fijos') {
      const { moneda, montos } = previo.division;
      return Object.fromEntries(
        montos.map(({ participante_id, monto }) => [
          participante_id,
          estado.formatos.editable(monto, moneda),
        ]),
      );
    }
    return {};
  }

  let personas = $state<Participante[]>(
    (previo ? idsDe(previo) : [YO]).map((id) => ({
      id,
      nombre: nombreDe(suscripcion, id),
    })),
  );
  let pagador = $state(previo?.pagador ?? YO);
  let tipo = $state<TipoDivision>(previo?.division.tipo ?? 'partes_iguales');
  let valores = $state<Record<string, string>>(valoresPrevios());
  let desde = $state(estado.hoy);
  let nueva = $state('');
  let errorPersona = $state('');
  let errores = $state<Record<string, string>>({});
  let general = $state('');
  let ocupado = $state(false);
  let formulario: HTMLFormElement;

  const conocidas = $derived(
    estado.datos.registros
      .flatMap(({ suscripcion: otra }) => otra.participantes ?? [])
      .filter(({ id }) => id !== YO),
  );
  const conValor = $derived(
    tipo === 'partes_iguales'
      ? []
      : personas.filter(({ id }) => tipo === 'porcentajes' || id !== pagador),
  );

  function agregar() {
    const nombre = nueva.trim();
    errorPersona = '';
    if (nombre === '') {
      errorPersona = t.faltaNombre;
      return;
    }
    const mismo = (persona: Participante) =>
      normalizar(persona.nombre) === normalizar(nombre);
    if (personas.some(mismo)) {
      errorPersona = t.repetida;
      return;
    }
    const conocida = conocidas.find(mismo);
    personas.push({ id: conocida?.id ?? nuevoId(), nombre: conocida?.nombre ?? nombre });
    nueva = '';
  }

  async function quitar(id: string) {
    personas = personas.filter((persona) => persona.id !== id);
    if (pagador === id) {
      pagador = YO;
    }
    await tick();
    document.getElementById('persona')?.focus();
  }

  async function guardar(evento: SubmitEvent) {
    evento.preventDefault();
    if (ocupado) {
      return;
    }
    if (nueva.trim() !== '') {
      agregar();
      if (errorPersona) {
        return;
      }
    }
    general = '';
    const hallados: Record<string, string> = {};
    const leidos = conValor.map(({ id }) => {
      try {
        const texto = valores[id] ?? '';
        return {
          participante_id: id,
          monto:
            tipo === 'montos_fijos'
              ? leer_monto(texto, propia, estado.formatos.separador)
              : 0n,
          porcentaje: tipo === 'porcentajes' ? leer_porcentaje(texto) : '0',
        };
      } catch {
        hallados[id] = t.numero;
        return { participante_id: id, monto: 0n, porcentaje: '0' };
      }
    });
    errores = hallados;
    if (!desde) {
      general = textos.errores.motor.fecha;
      return;
    }
    if (Object.keys(hallados).length > 0) {
      await tick();
      formulario.querySelector<HTMLElement>('[aria-invalid=true]')?.focus();
      return;
    }
    const division: Division =
      tipo === 'partes_iguales'
        ? { tipo, participantes: personas.map(({ id }) => id) }
        : tipo === 'porcentajes'
          ? {
              tipo,
              partes: leidos.map(({ participante_id, porcentaje }) => ({
                participante_id,
                porcentaje,
              })),
            }
          : {
              tipo,
              moneda: propia,
              montos: leidos.map(({ participante_id, monto }) => ({
                participante_id,
                monto,
              })),
            };
    ocupado = true;
    try {
      const actual = estado.registro(suscripcion.id)?.suscripcion ?? suscripcion;
      const participantes = new Map(
        [...(actual.participantes ?? []), ...$state.snapshot(personas)].map((persona) => [
          persona.id,
          persona,
        ]),
      );
      await estado.guardarSuscripcion(
        registrar_reparto(
          { ...actual, participantes: [...participantes.values()] },
          { desde, pagador, division },
        ),
      );
      estado.anunciar(textos.avisos.guardado);
      irSiSigueEn(origen, enlaces.detalle(suscripcion.id));
    } catch (causa) {
      general = mensajeDe(causa);
    } finally {
      ocupado = false;
    }
  }
</script>

<div class="pantalla">
  <h1 tabindex="-1">{t.titulo(suscripcion.nombre)}</h1>
  <p class="explica">{t.explica}</p>
  <form class="campos" novalidate bind:this={formulario} onsubmit={guardar}>
    <fieldset>
      <legend>{t.personas}</legend>
      <ul class="filas">
        {#each personas as { id, nombre } (id)}
          <li class="persona">
            <span>{nombre}</span>
            {#if id !== YO}
              <button
                class="accion"
                type="button"
                aria-label={t.quitar(nombre)}
                onclick={() => quitar(id)}
              >
                {t.quitarBoton}
              </button>
            {/if}
          </li>
        {/each}
      </ul>
      <div class="nueva">
        <Campo id="persona" etiqueta={t.agregarPersona} error={errorPersona}>
          {#snippet children(atributos)}
            <input
              {...atributos}
              type="text"
              maxlength="60"
              autocomplete="off"
              list="conocidas"
              bind:value={nueva}
              onkeydown={(evento) => {
                if (evento.key === 'Enter') {
                  evento.preventDefault();
                  agregar();
                }
              }}
            />
          {/snippet}
        </Campo>
        <datalist id="conocidas">
          {#each new Set(conocidas.map(({ nombre }) => nombre)) as nombre (nombre)}<option
              value={nombre}
            ></option>{/each}
        </datalist>
        <button class="accion" type="button" onclick={agregar}>
          <Icono nombre="mas" />{t.agregar}
        </button>
      </div>
      {#if previo}<p class="sub">{t.dejar}</p>{/if}
    </fieldset>
    {#if personas.length > 1}
      <Campo id="pagador" etiqueta={t.paga}>
        {#snippet children(atributos)}
          <select {...atributos} bind:value={pagador}>
            {#each personas as { id, nombre } (id)}<option value={id}>
                {nombre}
              </option>{/each}
          </select>
        {/snippet}
      </Campo>
      <Campo
        id="division"
        etiqueta={t.dividir}
        ayuda={tipo === 'montos_fijos' ? t.resto : undefined}
      >
        {#snippet children(atributos)}
          <select {...atributos} bind:value={tipo}>
            <option value="partes_iguales">{t.partes_iguales}</option>
            <option value="porcentajes">{t.porcentajes}</option>
            <option value="montos_fijos">{t.montos_fijos}</option>
          </select>
        {/snippet}
      </Campo>
      {#each conValor as { id, nombre } (id)}
        <Campo
          id="valor-{id}"
          etiqueta={tipo === 'porcentajes'
            ? t.porcentajeDe(nombre)
            : t.montoDe(nombre, propia)}
          error={errores[id]}
        >
          {#snippet children(atributos)}
            <input
              {...atributos}
              type="text"
              inputmode="decimal"
              maxlength="24"
              autocomplete="off"
              bind:value={valores[id]}
            />
          {/snippet}
        </Campo>
      {/each}
    {/if}
    <Campo id="desde" etiqueta={t.desde} ayuda={t.desdeAyuda}>
      {#snippet children(atributos)}
        <input {...atributos} type="date" bind:value={desde} />
      {/snippet}
    </Campo>
    {#if general}<p class="nota" role="alert"><Icono nombre="alerta" />{general}</p>{/if}
    <div class="acciones">
      <button class="boton" type="submit" disabled={ocupado}>
        {textos.comun.guardar}
      </button>
      <a class="accion" href={enlaces.detalle(suscripcion.id)}>{textos.comun.cancelar}</a>
    </div>
  </form>
</div>

<style>
  h1 + .explica {
    margin-top: var(--espacio-2);
  }
  .persona {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: var(--espacio-4);
    min-height: var(--alto-boton);
  }
  .nueva {
    margin-top: var(--espacio-4);
  }
</style>

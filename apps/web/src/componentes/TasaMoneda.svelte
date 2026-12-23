<script lang="ts">
  import { mensajeDe } from '../errores';
  import { estado } from '../estado.svelte';
  import { tieneFuenteAutomatica, URL_DOLARAPI } from '../tasas/dolarapi';
  import { esPorDolarValido } from '../tasas/tipos';
  import { textos } from '../textos';
  import { leer_decimal, type Moneda } from '../wasm/motor_wasm';
  import Campo from './Campo.svelte';
  import Icono from './Icono.svelte';

  const { moneda }: { moneda: Moneda } = $props();
  const t = textos.ajustes;
  const formatos = $derived(estado.formatos);
  const resultado = $derived(estado.tasas[moneda]);
  const disponible = $derived(resultado?.estado === 'disponible' ? resultado : undefined);
  const usada = $derived(estado.tasaPara(moneda)[0]);
  let abierto = $state(false);
  let valor = $state('');
  let error = $state('');

  async function fijar(evento: SubmitEvent) {
    evento.preventDefault();
    error = '';
    try {
      const leido = leer_decimal(valor, formatos.separador);
      if (!esPorDolarValido(leido)) {
        throw new RangeError(leido);
      }
      await estado.fijarTasa(moneda, leido);
      valor = '';
      abierto = false;
      estado.anunciar(textos.avisos.guardado);
    } catch {
      error = t.tasaInvalida;
    }
  }

  const previa = $derived.by(() => {
    try {
      return /[.,]/.test(valor)
        ? `1 USD = ${formatos.numero(leer_decimal(valor, formatos.separador))} ${moneda}`
        : undefined;
    } catch {
      return undefined;
    }
  });
</script>

<div class="tasa">
  <h3>{t.tasaDe(moneda)}</h3>
  {#if disponible}
    <p>
      <b class="entero">
        1 USD = {formatos.numero(usada?.por_dolar ?? disponible.elegida.por_dolar)}
        {moneda}.
      </b>
      {(disponible.origen === 'manual' ? t.manual : t.automatica)(
        formatos.diaYMes(disponible.elegida.fecha),
      )}
      {#if disponible.origen !== 'manual'}<a
          class="en-linea"
          href={URL_DOLARAPI}
          target="_blank"
          rel="noopener noreferrer"
        >
          DolarApi<span class="oculto"> {textos.comun.abreOtraPestana}</span>
        </a>{/if}
    </p>
    {#if disponible.antiguedad.vieja}
      <p class="nota">
        <Icono nombre="alerta" />{textos.avisos.tasaVieja(disponible.antiguedad.dias)}
      </p>
    {/if}
    {#if disponible.origen !== 'manual' && disponible.opciones.length > 1}
      <Campo id="cotizacion-{moneda}" etiqueta={t.opcion}>
        {#snippet children(atributos)}
          <select
            {...atributos}
            value={disponible.elegida.opcion}
            onchange={(evento) =>
              estado
                .elegirTasa(moneda, evento.currentTarget.value)
                .catch((causa: unknown) => estado.fallar(causa))}
          >
            {#each disponible.opciones as { opcion, nombre, por_dolar } (opcion)}
              <option value={opcion}>{nombre}: {formatos.numero(por_dolar)}</option>
            {/each}
          </select>
        {/snippet}
      </Campo>
    {/if}
  {:else if estado.consultando}
    <p role="status">{textos.comun.calculando}</p>
  {:else}
    <p class="nota">
      <Icono nombre="alerta" />{tieneFuenteAutomatica(moneda)
        ? t.noResponde
        : t.sinAutomatica(moneda)}
    </p>
  {/if}
  <div class="acciones">
    {#if disponible?.origen === 'manual' && tieneFuenteAutomatica(moneda)}
      <button
        class="accion"
        type="button"
        onclick={() =>
          estado.quitarTasa(moneda).catch((causa: unknown) => (error = mensajeDe(causa)))}
      >
        {t.volverAutomatica}
      </button>
    {/if}
    {#if !disponible && !estado.consultando && tieneFuenteAutomatica(moneda)}
      <button class="accion" type="button" onclick={() => estado.actualizar()}>
        {t.actualizar}
      </button>
    {/if}
    <button
      class="accion"
      type="button"
      aria-expanded={abierto}
      onclick={() => (abierto = !abierto)}
    >
      {t.escribir}<span class="oculto"> {t.tasaDe(moneda)}</span>
    </button>
  </div>
  {#if abierto}
    <form novalidate onsubmit={fijar}>
      <Campo id="tasa-{moneda}" etiqueta={t.valor(moneda)} {error} ayuda={previa}>
        {#snippet children(atributos)}
          <input
            {...atributos}
            type="text"
            inputmode="decimal"
            maxlength="24"
            autocomplete="off"
            bind:value={valor}
          />
        {/snippet}
      </Campo>
      <button class="accion" type="submit">{t.usarTasa}</button>
    </form>
  {/if}
</div>

<style>
  .tasa {
    padding-bottom: var(--espacio-2);
  }
  :global(.tasa) + .tasa {
    padding-top: var(--espacio-3);
    border-top: var(--raya-ancho) solid var(--color-raya);
  }
</style>

<script lang="ts">
  import Linea from '../componentes/Linea.svelte';
  import NotaTasas from '../componentes/NotaTasas.svelte';
  import { estado } from '../estado.svelte';
  import { esAndroid } from '../plataforma';
  import { enlaces } from '../ruta.svelte';
  import { textos } from '../textos';
  import { agenda } from '../wasm/motor_wasm';

  const MAXIMO = 13;
  let extra = $state(0);
  const hayEsteMes = $derived(
    agenda(estado.conCargos, estado.contexto, 1)[0]?.total.cantidad !== 0,
  );
  const visibles = $derived(Math.min((hayEsteMes ? 1 : 2) + extra, MAXIMO - 1));
  const meses = $derived(agenda(estado.conCargos, estado.contexto, visibles + 1));
  const siguiente = $derived(meses[visibles]);
</script>

{#if estado.datos.registros.length > 0}
  <div class="ruta">
    {#each meses.slice(0, visibles) as mes, indice (mes.fin)}
      <Linea {mes} primero={indice === 0} />
    {/each}
    {#if siguiente && visibles < MAXIMO - 1}
      <button class="accion" type="button" onclick={() => (extra += 1)}>
        {textos.inicio.verMes(estado.formatos.mes(siguiente.fin))}
      </button>
    {/if}
    <p>
      {#if esAndroid}
        <a class="accion" href={enlaces.avisos}>{textos.avisosTelefono.configurar}</a>
      {:else}
        <a class="accion" href={enlaces.calendario}>{textos.calendario.abrir}</a>
      {/if}
    </p>
    <NotaTasas />
  </div>
{/if}

<style>
  .ruta {
    padding: 0 var(--margen-pagina) var(--espacio-4);
    max-width: 56rem;
  }
  .accion {
    margin-top: var(--espacio-4);
  }
</style>

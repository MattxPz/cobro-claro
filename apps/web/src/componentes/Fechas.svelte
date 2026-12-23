<script lang="ts">
  import { estado } from '../estado.svelte';
  import { enumerar } from '../formatos';

  interface Opcion {
    valor: string;
    fechas: string[];
    detalle: string;
  }
  interface Propiedades {
    nombre: string;
    titulo: string;
    opciones: Opcion[];
    valor: string;
  }
  let { nombre, titulo, opciones, valor = $bindable() }: Propiedades = $props();
</script>

<fieldset>
  <legend>{titulo}</legend>
  {#each opciones as opcion (opcion.valor)}
    <label>
      <input type="radio" name={nombre} value={opcion.valor} bind:group={valor} />
      <span>
        {#if opcion.fechas.length > 0}
          <b>{enumerar(opcion.fechas.map(estado.formatos.diaYMes))}</b>
          <span class="sub">{opcion.detalle}</span>
        {:else}
          <b>{opcion.detalle}</b>
        {/if}
      </span>
    </label>
  {/each}
</fieldset>

<style>
  label {
    display: flex;
    align-items: flex-start;
    gap: var(--espacio-3);
    min-height: var(--alto-tactil);
    padding: var(--espacio-2) 0;
    cursor: pointer;
  }
  b {
    font-weight: var(--peso-medio);
  }
  .sub {
    display: block;
  }
</style>

<script lang="ts">
  import { enlaces } from '../ruta.svelte';
  import { textos } from '../textos';

  const { titulo, detalle = '' }: { titulo: string; detalle?: string } = $props();
</script>

<div class="pantalla">
  <h1 tabindex="-1">{titulo}</h1>
  {#if detalle}<p>{detalle}</p>{/if}
  <a class="accion" href={enlaces.inicio}>{textos.errores.verCobros}</a>
</div>

<style>
  p {
    margin-top: var(--espacio-3);
  }
</style>

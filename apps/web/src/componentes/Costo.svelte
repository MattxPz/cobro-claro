<script lang="ts">
  import { estado } from '../estado.svelte';
  import { textos } from '../textos';
  import type { ResultadoCosto } from '../wasm/motor_wasm';

  const { resultado }: { resultado: ResultadoCosto } = $props();
</script>

{#if resultado.estado === 'calculado'}
  <span class="monto">
    {estado.formatos.dinero(resultado.costo.total, resultado.costo.moneda, false)}
  </span>
{:else}
  <span class="sub derecha">
    {resultado.error.tipo === 'tasa_ausente'
      ? estado.consultando
        ? textos.comun.calculando
        : textos.comun.sinCosto
      : textos.detalle.sinDatos}
  </span>
{/if}

<style>
  .derecha {
    text-align: right;
  }
</style>

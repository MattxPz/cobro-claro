<script lang="ts">
  import { estado } from '../estado.svelte';
  import { textos } from '../textos';

  const { moneda }: { moneda?: string } = $props();
  const visibles = $derived(
    estado.monedasConTasa
      .filter(
        (codigo) => !moneda || [moneda, estado.preferencias.moneda].includes(codigo),
      )
      .flatMap((codigo) => {
        const resultado = estado.tasas[codigo];
        return resultado?.estado === 'disponible' ? [{ codigo, resultado }] : [];
      }),
  );
</script>

<div class="pie">
  {#each visibles as { codigo, resultado } (codigo)}
    {const usada = $derived(estado.tasaPara(codigo)[0])}
    <p>
      {textos.avisos.tasa(
        codigo,
        estado.formatos.numero(usada?.por_dolar ?? resultado.elegida.por_dolar),
        estado.formatos.diaYMes(resultado.elegida.fecha),
      )}
      {#if resultado.origen === 'manual'}{textos.avisos
          .tasaTuya}{:else}{textos.avisos.fuente('DolarApi')}{/if}
      {#if resultado.antiguedad.vieja}<strong>
          {textos.avisos.tasaVieja(resultado.antiguedad.dias)}
        </strong>{/if}
    </p>
  {/each}
  <p>{textos.ajustes.estimaciones}</p>
</div>

<script lang="ts">
  import { paises } from '../paises';
  import { textos } from '../textos';
  import { monedas, type Moneda } from '../wasm/motor_wasm';
  import Campo from './Campo.svelte';

  interface Propiedades {
    pais: string;
    moneda: Moneda;
    cambiar: (cambio: { pais: string; moneda: Moneda }) => void;
  }
  const { pais, moneda, cambiar }: Propiedades = $props();
</script>

<div class="pareja">
  <Campo id="pais" etiqueta={textos.primerUso.pais}>
    {#snippet children(atributos)}
      <select
        {...atributos}
        value={pais}
        onchange={(evento) => {
          const elegido = paises.find(
            ({ codigo }) => codigo === evento.currentTarget.value,
          );
          if (elegido) {
            cambiar({ pais: elegido.codigo, moneda: elegido.moneda });
          }
        }}
      >
        {#each paises as { codigo, nombre } (codigo)}<option value={codigo}>
            {nombre}
          </option>{/each}
      </select>
    {/snippet}
  </Campo>
  <Campo id="moneda-propia" etiqueta={textos.primerUso.moneda}>
    {#snippet children(atributos)}
      <select
        {...atributos}
        value={moneda}
        onchange={(evento) =>
          cambiar({ pais, moneda: evento.currentTarget.value as Moneda })}
      >
        {#each monedas() as { codigo } (codigo)}<option>{codigo}</option>{/each}
      </select>
    {/snippet}
  </Campo>
</div>

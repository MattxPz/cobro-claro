<script lang="ts">
  import { estado } from '../estado.svelte';
  import { textos } from '../textos';
  import type { CostoReal, Moneda } from '../wasm/motor_wasm';

  const { costo, origen }: { costo: CostoReal; origen: Moneda } = $props();
  const formatos = $derived(estado.formatos);
  const cargos = $derived(
    costo.cargos.filter(({ porcentaje }) => /[1-9]/.test(porcentaje)),
  );
  const dinero = (monto: bigint) => formatos.dinero(monto, costo.moneda, false);
</script>

<dl>
  <div>
    <dt>
      {origen === costo.moneda ? textos.costo.precio : textos.costo.precioConvertido}
    </dt>
    <dd>{dinero(costo.precio_convertido)}</dd>
  </div>
  {#each cargos as cargo (cargo.id)}
    <div>
      <dt>
        {textos.costo.cargo(
          cargo.nombre,
          formatos.numero(cargo.porcentaje),
        )}{#if cargo.incluido_en}<span class="incluido">
            {cargo.incluido_en === 'precio'
              ? textos.costo.incluido
              : textos.costo.incluidoTasa}
          </span>{/if}
      </dt>
      <dd>{dinero(cargo.monto)}</dd>
    </div>
  {/each}
  <div class="suma">
    <dt>{textos.costo.real}</dt>
    <dd>{dinero(costo.total)}</dd>
  </div>
</dl>

<style>
  dl {
    font-size: var(--texto-apoyo);
  }
  div {
    display: flex;
    justify-content: space-between;
    gap: var(--espacio-4);
    padding: var(--espacio-1) 0;
  }
  dt {
    min-width: 0;
  }
  dd {
    white-space: nowrap;
  }
  .incluido {
    display: block;
    color: var(--color-suave);
  }
  .suma {
    font-weight: var(--peso-monto);
  }
</style>

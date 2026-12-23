<script lang="ts">
  import { estado } from '../estado.svelte';
  import { textos } from '../textos';

  const { cambiar }: { cambiar: (excluidas: string[]) => Promise<void> } = $props();
  const excluidas = $derived(estado.preferencias.avisos.excluidas);
  const suscripciones = $derived(
    estado.datos.registros
      .map(({ suscripcion }) => suscripcion)
      .filter(({ estado: situacion }) => situacion === 'activa')
      .toSorted((a, b) => a.nombre.localeCompare(b.nombre, 'es')),
  );
</script>

{#if suscripciones.length > 0}
  <fieldset>
    <legend>{textos.avisosTelefono.cuales}</legend>
    <ul class="filas">
      {#each suscripciones as { id, nombre } (id)}
        <li>
          <label class="marca-campo">
            <input
              type="checkbox"
              checked={!excluidas.includes(id)}
              onchange={({ currentTarget }) =>
                cambiar(
                  currentTarget.checked
                    ? excluidas.filter((otra) => otra !== id)
                    : [...excluidas, id],
                )}
            />
            {nombre}
          </label>
        </li>
      {/each}
    </ul>
  </fieldset>
{/if}

<style>
  .marca-campo {
    padding: var(--espacio-1) 0;
  }
</style>

<script lang="ts">
  import type { Snippet } from 'svelte';
  import Icono from './Icono.svelte';

  interface Atributos {
    id: string;
    'aria-invalid': 'true' | undefined;
    'aria-describedby': string | undefined;
  }
  interface Propiedades {
    id: string;
    etiqueta: string;
    ayuda?: string | undefined;
    error?: string | undefined;
    children: Snippet<[Atributos]>;
  }
  const { id, etiqueta, ayuda, error, children }: Propiedades = $props();
  const descripcion = $derived(
    [error && `${id}-error`, ayuda && `${id}-ayuda`].filter(Boolean).join(' '),
  );
</script>

<div class="campo">
  <label for={id}>{etiqueta}</label>
  {@render children({
    id,
    'aria-invalid': error ? 'true' : undefined,
    'aria-describedby': descripcion || undefined,
  })}
  {#if error}<p class="nota" id="{id}-error"><Icono nombre="alerta" />{error}</p>{/if}
  {#if ayuda}<p class="ayuda" id="{id}-ayuda">{ayuda}</p>{/if}
</div>

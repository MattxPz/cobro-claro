<script lang="ts">
  import type { Snippet } from 'svelte';
  import { esAndroid, nativo } from '../plataforma';

  interface Propiedades {
    titulo: string;
    cerrar: () => void;
    children: Snippet;
  }
  const { titulo, cerrar, children }: Propiedades = $props();
  const id = $props.id();

  function mostrar(dialogo: HTMLDialogElement) {
    const previo = document.activeElement;
    dialogo.showModal();
    const escucha = esAndroid
      ? nativo().then(({ alVolver }) => alVolver(cerrar))
      : undefined;
    return () => {
      void escucha?.then((soltar) => soltar());
      dialogo.close();
      if (previo instanceof HTMLElement && previo.isConnected) {
        previo.focus();
      }
    };
  }
</script>

<dialog
  {@attach mostrar}
  aria-labelledby={id}
  oncancel={(evento) => {
    evento.preventDefault();
    cerrar();
  }}
>
  <h2 {id}>{titulo}</h2>
  {@render children()}
</dialog>

<style>
  dialog {
    width: min(30rem, calc(100vw - 2rem));
    max-height: calc(100dvh - 2rem);
    padding: var(--espacio-5);
    background: var(--color-fondo);
    color: var(--color-tinta);
    border: 2px solid var(--color-tinta);
    border-radius: 0;
    overflow: auto;
  }
  dialog::backdrop {
    background: var(--color-velo);
  }
  h2 {
    font-size: var(--texto-seccion);
    line-height: 1.25;
    font-weight: var(--peso-fuerte);
    margin-bottom: var(--espacio-2);
  }
</style>

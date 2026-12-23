<script lang="ts">
  import Confirmar from '../componentes/Confirmar.svelte';
  import Importar from '../componentes/Importar.svelte';
  import { actualizar } from '../actualizacion.svelte';
  import { correo } from '../correo/registro.svelte';
  import { estado } from '../estado.svelte';
  import { textos } from '../textos';

  interface Propiedades {
    motivo: 'abrir' | 'danados' | 'version_nueva';
    recargar: boolean;
  }
  const { motivo, recargar }: Propiedades = $props();
  let borrando = $state(false);
  const t = textos.errores;
  const danados = $derived(motivo === 'danados');
</script>

<main class="pantalla">
  <h1 tabindex="-1">{danados ? t.danados : t.abrir}</h1>
  <p class="explica" role="alert">
    {danados
      ? t.danadosDetalle
      : motivo === 'version_nueva'
        ? t.versionNueva
        : t.abrirDetalle}
  </p>
  <div class="acciones">
    <button
      class="boton"
      type="button"
      onclick={() =>
        recargar || motivo === 'version_nueva' ? void actualizar() : void estado.cargar()}
    >
      {motivo === 'version_nueva' ? textos.avisos.actualizar : textos.comun.reintentar}
    </button>
    {#if danados}
      <Importar />
      <button class="accion" type="button" onclick={() => (borrando = true)}>
        {textos.ajustes.borrar}
      </button>
    {/if}
  </div>
</main>
{#if borrando}
  <Confirmar
    titulo={textos.ajustes.confirmarBorrar}
    detalle={correo.encendido
      ? textos.ajustes.confirmarBorrarConCorreo
      : textos.ajustes.confirmarBorrarDetalle}
    confirmar={textos.ajustes.borrarTodo}
    accion={async () => {
      await estado.borrar();
      await correo.apagar();
    }}
    cerrar={() => (borrando = false)}
  />
{/if}

<style>
  .explica {
    margin: var(--espacio-3) 0 var(--espacio-5);
  }
</style>

<script lang="ts">
  import { mensajeDe } from '../errores';
  import { textos } from '../textos';
  import Dialogo from './Dialogo.svelte';
  import Icono from './Icono.svelte';

  interface Propiedades {
    titulo: string;
    detalle: string;
    confirmar: string;
    accion: () => Promise<void>;
    cerrar: () => void;
  }
  const { titulo, detalle, confirmar, accion, cerrar }: Propiedades = $props();
  let ocupado = $state(false);
  let error = $state('');

  async function hacer() {
    ocupado = true;
    error = '';
    try {
      await accion();
      cerrar();
    } catch (causa) {
      error = mensajeDe(causa);
    } finally {
      ocupado = false;
    }
  }
</script>

<Dialogo {titulo} {cerrar}>
  <p>{detalle}</p>
  {#if error}<p class="nota" role="alert"><Icono nombre="alerta" />{error}</p>{/if}
  <div class="acciones">
    <button class="accion" type="button" onclick={cerrar}>{textos.comun.cancelar}</button>
    <button class="boton" type="button" disabled={ocupado} onclick={hacer}>
      {confirmar}
    </button>
  </div>
</Dialogo>

<style>
  .acciones {
    margin-top: var(--espacio-5);
    justify-content: space-between;
  }
  .nota {
    margin-top: var(--espacio-3);
  }
</style>

<script lang="ts">
  import { leerCopia } from '../datos/formato';
  import type { Datos } from '../datos/tipos';
  import { mensajeDe } from '../errores';
  import { estado } from '../estado.svelte';
  import { esAndroid } from '../plataforma';
  import { textos } from '../textos';
  import Confirmar from './Confirmar.svelte';
  import Icono from './Icono.svelte';

  let copia = $state.raw<Datos | null>(null);
  let error = $state('');
  const t = textos.ajustes;

  async function abrir(evento: Event & { currentTarget: HTMLInputElement }) {
    const entrada = evento.currentTarget;
    const archivo = entrada.files?.[0];
    error = '';
    if (!archivo) {
      return;
    }
    try {
      copia = leerCopia(await archivo.text());
    } catch (causa) {
      error = mensajeDe(causa);
    } finally {
      entrada.value = '';
    }
  }

  async function reemplazar() {
    if (copia) {
      await estado.reemplazar(copia);
      estado.anunciar(t.importada);
    }
  }
</script>

<label class="accion">
  {t.importar}
  <input
    class="oculto"
    type="file"
    accept={esAndroid ? undefined : 'application/json,.json'}
    onchange={abrir}
  />
</label>
{#if error}<p class="nota" role="alert"><Icono nombre="alerta" />{error}</p>{/if}
{#if copia}
  <Confirmar
    titulo={t.confirmarImportar}
    detalle={t.confirmarImportarDetalle(
      copia.registros.length,
      estado.datos.registros.length,
    )}
    confirmar={t.reemplazar}
    accion={reemplazar}
    cerrar={() => (copia = null)}
  />
{/if}

<style>
  label {
    cursor: pointer;
    position: relative;
  }
  label:focus-within {
    outline: var(--foco-ancho) solid var(--color-foco);
    outline-offset: 2px;
  }
  .nota {
    flex-basis: 100%;
  }
</style>

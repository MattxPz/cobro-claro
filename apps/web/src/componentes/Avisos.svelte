<script lang="ts">
  import { actualizacion, actualizar } from '../actualizacion.svelte';
  import { estado } from '../estado.svelte';
  import { enumerar } from '../formatos';
  import { esAndroid } from '../plataforma';
  import { programacion } from '../programacion.svelte';
  import { enlaces, type Ruta } from '../ruta.svelte';
  import { textos } from '../textos';
  import Icono from './Icono.svelte';

  const { ruta }: { ruta: Ruta } = $props();
  const enAjustes = $derived(ruta.pantalla === 'ajustes');
  const hayDatos = $derived(estado.datos.registros.length > 0);
</script>

<aside aria-label={textos.avisos.titulo}>
  {#if estado.fallo}
    <div class="franja" role="alert">
      <p><Icono nombre="alerta" />{estado.fallo}</p>
    </div>
  {/if}
  {#if actualizacion.disponible}
    <div class="franja" role="status">
      <p><Icono nombre="sube" />{textos.avisos.versionNueva}</p>
      <button class="accion" type="button" onclick={() => void actualizar()}>
        {textos.avisos.actualizar}
      </button>
      <button
        class="accion"
        type="button"
        onclick={() => (actualizacion.disponible = false)}
      >
        {textos.avisos.despues}
      </button>
    </div>
  {/if}
  {#if esAndroid && estado.preferencias.avisos.activos && programacion.revisado && programacion.permiso !== 'concedido' && ruta.pantalla !== 'avisos'}
    <div class="franja">
      <p><Icono nombre="alerta" />{textos.avisosTelefono.bloqueados}</p>
      <a class="accion" href={enlaces.avisos}>{textos.avisosTelefono.verComo}</a>
    </div>
  {/if}
  {#if !estado.conectado}
    <div class="franja" role="status">
      <p><Icono nombre="sinInternet" />{textos.avisos.sinInternet}</p>
    </div>
  {/if}
  {#if !enAjustes && hayDatos && !estado.consultando && estado.monedasSinTasa.length > 0}
    <div class="franja">
      <p>
        <Icono nombre="alerta" />{textos.avisos.sinTasa(enumerar(estado.monedasSinTasa))}
      </p>
      <a class="accion" href={enlaces.ajustes}>{textos.avisos.irAjustes}</a>
    </div>
  {/if}
  {#if !enAjustes && hayDatos && estado.sinVerificar.length > 0}
    <div class="franja">
      <p>
        <Icono nombre="alerta" />{textos.avisos.sinVerificar(
          enumerar(estado.sinVerificar.map(({ nombre }) => nombre)),
          estado.pais.nombre,
        )}
      </p>
      <a class="accion" href={enlaces.ajustes}>{textos.avisos.irAjustes}</a>
    </div>
  {/if}
  {#if !enAjustes && !estado.preferencias.confirmado}
    <div class="franja">
      <p>{textos.avisos.paisSupuesto(estado.pais.nombre, estado.preferencias.moneda)}</p>
      <a class="accion" href={enlaces.ajustes}>{textos.avisos.cambiarPais}</a>
    </div>
  {/if}
  <div class="hecho" role="status">
    {#if estado.anuncio}<p class="franja">
        <Icono nombre="hecho" />{estado.anuncio}
      </p>{/if}
  </div>
</aside>

<style>
  p.franja {
    gap: var(--espacio-2);
    font-weight: var(--peso-medio);
    min-height: var(--alto-tactil);
    flex-wrap: nowrap;
  }
</style>

<script lang="ts">
  import { listaParaCorreo } from '../correo/envio';
  import { correo } from '../correo/registro.svelte';
  import { mensajeDe } from '../errores';
  import { estado } from '../estado.svelte';
  import { enlaces } from '../ruta.svelte';
  import { textos } from '../textos';
  import Campo from './Campo.svelte';
  import CualesAvisan from './CualesAvisan.svelte';
  import Icono from './Icono.svelte';

  const { registrado }: { registrado: () => void } = $props();
  const CADA_CUANTO = 5000;
  const t = textos.correo;
  const lista = $derived(listaParaCorreo());
  const fase = $derived(correo.datos.fase);
  let escrito = $state('');
  let error = $state('');
  let falla = $state('');
  let enviando = $state(false);

  $effect(() => {
    if (fase !== 'pendiente') {
      return;
    }
    const reloj = setInterval(() => {
      if (document.visibilityState === 'visible') {
        void correo.sincronizar(lista);
      }
    }, CADA_CUANTO);
    return () => clearInterval(reloj);
  });

  async function enviar(evento: SubmitEvent) {
    evento.preventDefault();
    const destino = escrito.trim();
    error = /^[^\s@,]+@[^\s@,]+\.[^\s@,]+$/.test(destino) ? '' : t.invalido;
    falla = '';
    if (error) {
      document.getElementById('correo')?.focus();
      return;
    }
    enviando = true;
    try {
      await correo.pedir(destino, lista);
      registrado();
    } catch (causa) {
      falla = mensajeDe(causa);
    } finally {
      enviando = false;
    }
  }

  async function excluir(excluidas: string[]) {
    falla = '';
    try {
      await estado.preferir({ avisos: { ...estado.preferencias.avisos, excluidas } });
    } catch (causa) {
      falla = mensajeDe(causa);
    }
  }
</script>

{#snippet loQueSeGuarda()}
  <div>
    <p>{t.guarda}</p>
    <ul class="guardado">
      <li>{t.guardaCorreo}</li>
      <li>{t.guardaZona(lista.zona)}</li>
      <li>{t.guardaAvisos(lista.avisos.length)}</li>
    </ul>
    {#if lista.avisos.length > 0}
      <details>
        <summary class="accion">
          {t.verAvisos}<Icono nombre="abre" clase="gira" />
        </summary>
        <ul class="filas">
          {#each lista.avisos as { fecha, servicio } (fecha + servicio)}
            <li class="dato">
              <span>{servicio}</span>
              <span class="sub">{estado.formatos.diaYMes(fecha)}</span>
            </li>
          {/each}
        </ul>
      </details>
    {/if}
    <p>
      {t.noGuarda}
      <a
        class="en-linea"
        href={enlaces.privacidad}
        target="_blank"
        rel="noopener noreferrer"
      >
        {t.privacidad}
        <span class="oculto">{textos.comun.abreOtraPestana}</span>
      </a>
    </p>
  </div>
{/snippet}

<div class="campos">
  {#if falla}<p class="nota" role="alert"><Icono nombre="alerta" />{falla}</p>{/if}
  {#if fase === 'pendiente' || fase === 'activo'}
    <p class="nota" role="status">
      <Icono nombre={fase === 'activo' ? 'hecho' : 'reloj'} />
      <span>
        {fase === 'activo'
          ? t.activo(correo.datos.correo)
          : t.pendiente(correo.datos.correo)}
      </span>
    </p>
    {#if fase === 'pendiente'}<p>{t.pendienteDetalle}</p>{/if}
    {#if correo.fallo}
      <p class="nota" role="alert"><Icono nombre="alerta" />{t.sinSincronizar}</p>
    {/if}
    <CualesAvisan cambiar={excluir} />
    {@render loQueSeGuarda()}
    {#if fase === 'activo'}<p>{t.advertencia}</p>{/if}
  {:else}
    <p>{t.explica}</p>
    <form class="campos" novalidate onsubmit={enviar}>
      <Campo id="correo" etiqueta={t.campo} {error}>
        {#snippet children(atributos)}
          <input
            {...atributos}
            type="email"
            autocomplete="email"
            autocapitalize="off"
            spellcheck="false"
            maxlength="254"
            bind:value={escrito}
          />
        {/snippet}
      </Campo>
      {@render loQueSeGuarda()}
      <div>
        <button class="boton" type="submit" disabled={enviando}>
          {enviando ? t.enviando : t.enviar}
        </button>
      </div>
    </form>
  {/if}
</div>

<style>
  .campos {
    margin: var(--espacio-2) 0 var(--espacio-5);
    max-width: 60ch;
  }
  .guardado {
    list-style: disc;
    padding: var(--espacio-1) 0 var(--espacio-1) var(--espacio-5);
  }
  details {
    margin-bottom: var(--espacio-2);
  }
</style>

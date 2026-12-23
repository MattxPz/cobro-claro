<script lang="ts">
  import { tick } from 'svelte';
  import Avisos from './componentes/Avisos.svelte';
  import Panel from './componentes/Panel.svelte';
  import { listaParaCorreo } from './correo/envio';
  import { correo } from './correo/registro.svelte';
  import { estado } from './estado.svelte';
  import Agregar from './pantallas/Formulario.svelte';
  import Ajustes from './pantallas/Ajustes.svelte';
  import AvisosTelefono from './pantallas/AvisosTelefono.svelte';
  import Calendario from './pantallas/Calendario.svelte';
  import Compartidas from './pantallas/Compartidas.svelte';
  import Compartir from './pantallas/Compartir.svelte';
  import Detalle from './pantallas/Detalle.svelte';
  import Falla from './pantallas/Falla.svelte';
  import Gastos from './pantallas/Gastos.svelte';
  import Inicio from './pantallas/Inicio.svelte';
  import PrimerUso from './pantallas/PrimerUso.svelte';
  import SinPagina from './pantallas/SinPagina.svelte';
  import { esAndroid } from './plataforma';
  import { deseadas, programacion, programar } from './programacion.svelte';
  import { navegacion } from './ruta.svelte';
  import { textos } from './textos';

  const { motor }: { motor: Promise<unknown> } = $props();
  let motorListo = $state(false);
  let motorFallo = $state(false);
  const ruta = $derived(navegacion.actual);
  const registro = $derived('id' in ruta ? estado.registro(ruta.id) : undefined);
  const clave = $derived('id' in ruta ? `${ruta.pantalla}/${ruta.id}` : ruta.pantalla);
  const faseCorreo = $derived(correo.datos.fase);
  let anterior: string | undefined;

  $effect(() => {
    motor.then(
      () => {
        motorListo = true;
        void estado.cargar();
      },
      (error: unknown) => {
        console.error(error);
        motorFallo = true;
      },
    );
  });

  $effect(() => {
    document.documentElement.dataset['tema'] =
      estado.datos.preferencias?.tema ?? 'sistema';
  });

  $effect(() => {
    if (!esAndroid || !motorListo || estado.fase !== 'listo' || estado.consultando) {
      return;
    }
    const notificaciones = programacion.pulso >= 0 ? deseadas() : null;
    const espera = setTimeout(() => void programar(notificaciones), 400);
    return () => clearTimeout(espera);
  });

  $effect(() => {
    if (
      !['pendiente', 'activo', 'borrando'].includes(faseCorreo) ||
      !motorListo ||
      estado.fase !== 'listo' ||
      estado.consultando ||
      correo.pulso < 0
    ) {
      return;
    }
    const lista = listaParaCorreo();
    const espera = setTimeout(() => void correo.sincronizar(lista), 1500);
    return () => clearTimeout(espera);
  });

  $effect(() => {
    const actual = clave;
    if (estado.fase !== 'listo') {
      return;
    }
    const primera = anterior === undefined;
    if (actual === anterior) {
      return;
    }
    anterior = actual;
    void tick().then(() => {
      const titulo = document.querySelector('h1');
      const texto = titulo?.textContent.trim();
      document.title = texto ? `${texto} · ${textos.titulo}` : textos.titulo;
      if (!primera) {
        estado.fallo = '';
        window.scrollTo(0, 0);
        titulo?.focus({ preventScroll: true });
      }
    });
  });
</script>

{#if motorFallo || estado.fase === 'error'}
  <Falla motivo={motorFallo ? 'abrir' : estado.motivo} recargar={motorFallo} />
{:else if !motorListo || estado.fase === 'cargando'}
  <main class="espera">
    <p class="marca">{textos.titulo}</p>
    <p role="status">{textos.comun.cargando}</p>
  </main>
{:else if !estado.datos.preferencias}
  <PrimerUso />
{:else}
  <a
    class="salto"
    href="#principal"
    onclick={(evento) => {
      evento.preventDefault();
      document.getElementById('principal')?.focus();
    }}
  >
    {textos.comun.saltar}
  </a>
  <div class="marco">
    <Panel {ruta} />
    <div class="contenido">
      <Avisos {ruta} />
      <main id="principal" tabindex="-1">
        {#key clave}
          {#if ruta.pantalla === 'inicio'}
            <Inicio />
          {:else if ruta.pantalla === 'agregar'}
            <Agregar />
          {:else if ruta.pantalla === 'gastos'}
            <Gastos />
          {:else if ruta.pantalla === 'compartidas'}
            <Compartidas />
          {:else if ruta.pantalla === 'avisos' && esAndroid}
            <AvisosTelefono />
          {:else if ruta.pantalla === 'calendario' || ruta.pantalla === 'avisos'}
            <Calendario />
          {:else if ruta.pantalla === 'ajustes'}
            <Ajustes />
          {:else if ruta.pantalla === 'perdida'}
            <SinPagina titulo={textos.errores.pagina} />
          {:else if !registro}
            <SinPagina
              titulo={textos.errores.noExiste}
              detalle={textos.errores.noExisteDetalle}
            />
          {:else if ruta.pantalla === 'detalle'}
            <Detalle {registro} />
          {:else if ruta.pantalla === 'editar'}
            <Agregar {registro} />
          {:else}
            <Compartir {registro} />
          {/if}
        {/key}
      </main>
    </div>
  </div>
{/if}

<style>
  .espera {
    padding: var(--espacio-5) var(--espacio-4);
    display: grid;
    gap: var(--espacio-4);
  }
  .marca {
    font-weight: var(--peso-fuerte);
    font-size: var(--texto-marca);
  }
  .contenido {
    min-width: 0;
    padding-bottom: calc(var(--espacio-7) + var(--espacio-6));
  }
  @media (min-width: 60rem) {
    .marco {
      display: grid;
      grid-template-columns: 24rem minmax(0, 1fr);
    }
    .contenido {
      padding-bottom: 0;
    }
  }
</style>

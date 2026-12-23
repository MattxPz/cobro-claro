<script lang="ts">
  import Campo from '../componentes/Campo.svelte';
  import Icono from '../componentes/Icono.svelte';
  import NotaTasas from '../componentes/NotaTasas.svelte';
  import { mensajeDe } from '../errores';
  import { estado } from '../estado.svelte';
  import { cicloDe, enumerar, textoCiclo } from '../formatos';
  import { crearCalendario, type Anticipacion, type Evento } from '../icalendar';
  import { guardarArchivo } from '../plataforma';
  import { enlaces } from '../ruta.svelte';
  import { textos } from '../textos';
  import { cobros_para_calendario, type CobroDeCalendario } from '../wasm/motor_wasm';

  const MESES = 12;
  const t = textos.calendario;
  const formatos = $derived(estado.formatos);
  const activas = $derived(
    estado.conCargos
      .filter(({ suscripcion }) => suscripcion.estado === 'activa')
      .toSorted((a, b) => a.suscripcion.nombre.localeCompare(b.suscripcion.nombre, 'es')),
  );
  let quitadas = $state<string[]>([]);
  let anticipacion = $state<Anticipacion>('2');
  let error = $state('');
  const elegidas = $derived(
    activas.filter(({ suscripcion }) => !quitadas.includes(suscripcion.id)),
  );

  function evento({ identificador, cobro, resultado }: CobroDeCalendario): Evento[] {
    const suscripcion = estado.registro(cobro.suscripcion_id)?.suscripcion;
    if (!suscripcion) {
      return [];
    }
    const precio = formatos.dinero(cobro.monto, cobro.moneda);
    const calculado = resultado.estado === 'calculado';
    const importe = calculado
      ? formatos.dinero(resultado.costo.total, resultado.costo.moneda, false)
      : precio;
    return [
      {
        identificador,
        fecha: cobro.fecha,
        titulo: t.evento(suscripcion.nombre, importe),
        detalle: [
          cobro.fin_de_prueba ? t.terminaPrueba : '',
          calculado ? t.costoEstimado(importe) : t.sinCosto,
          t.precio(precio, textoCiclo(cicloDe(suscripcion))),
          calculado && estado.sinVerificar.length > 0
            ? t.sinImpuesto(enumerar(estado.sinVerificar.map(({ nombre }) => nombre)))
            : '',
        ]
          .filter(Boolean)
          .join('\n'),
      },
    ];
  }

  async function exportar(envio: SubmitEvent) {
    envio.preventDefault();
    error = '';
    if (elegidas.length === 0) {
      error = t.ninguna;
      return;
    }
    try {
      const eventos = cobros_para_calendario(elegidas, estado.contexto, MESES).flatMap(
        evento,
      );
      if (eventos.length === 0) {
        error = t.sinCobros;
        return;
      }
      const guardado = await guardarArchivo(
        crearCalendario(eventos, {
          nombre: textos.titulo,
          anticipacion,
          momento: new Date(),
        }),
        `${t.archivo}-${estado.hoy}.ics`,
        'text/calendar;charset=utf-8',
      );
      if (guardado) {
        estado.anunciar(t.descargado(eventos.length));
      }
    } catch (causa) {
      error = mensajeDe(causa);
    }
  }
</script>

<div class="pantalla">
  <h1 tabindex="-1">{t.titulo}</h1>
  <p class="explica intro">{t.explica}</p>
  {#if activas.length === 0}
    <p>{t.vacio}</p>
    <a class="boton" href={enlaces.agregar}>{textos.inicio.agregarPrimera}</a>
  {:else}
    <form class="campos" novalidate onsubmit={exportar}>
      <Campo id="anticipacion" etiqueta={t.cuando} ayuda={t.hora}>
        {#snippet children(atributos)}
          <select {...atributos} bind:value={anticipacion}>
            {#each Object.entries(t.anticipaciones) as [valor, texto] (valor)}
              <option value={valor}>{texto}</option>
            {/each}
          </select>
        {/snippet}
      </Campo>
      <fieldset>
        <legend>{t.cuales}</legend>
        {#if activas.length > 1}
          <button
            class="accion"
            type="button"
            onclick={() =>
              (quitadas =
                quitadas.length === 0
                  ? activas.map(({ suscripcion }) => suscripcion.id)
                  : [])}
          >
            {quitadas.length === 0 ? t.quitarTodas : t.elegirTodas}
          </button>
        {/if}
        <ul class="filas">
          {#each activas as { suscripcion } (suscripcion.id)}
            <li>
              <label class="marca-campo">
                <input
                  type="checkbox"
                  checked={!quitadas.includes(suscripcion.id)}
                  onchange={(cambio) =>
                    (quitadas = cambio.currentTarget.checked
                      ? quitadas.filter((id) => id !== suscripcion.id)
                      : [...quitadas, suscripcion.id])}
                />
                {suscripcion.nombre}
              </label>
            </li>
          {/each}
        </ul>
      </fieldset>
      {#if error}<p class="nota" role="alert"><Icono nombre="alerta" />{error}</p>{/if}
      <div class="acciones">
        <button class="boton" type="submit" disabled={estado.consultando}>
          {t.exportar}
        </button>
      </div>
      <p class="explica">{t.advertencia}</p>
    </form>
    <NotaTasas />
  {/if}
</div>

<style>
  .intro {
    margin: var(--espacio-3) 0 var(--espacio-5);
  }
  .campos {
    margin-top: 0;
  }
  .filas .marca-campo {
    padding: var(--espacio-1) 0;
  }
</style>

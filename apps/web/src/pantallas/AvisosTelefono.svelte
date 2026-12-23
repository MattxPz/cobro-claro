<script lang="ts">
  import { ANTICIPACIONES_DE_AVISO } from '../avisos';
  import Campo from '../componentes/Campo.svelte';
  import Icono from '../componentes/Icono.svelte';
  import type { PreferenciasAvisos } from '../datos/tipos';
  import { mensajeDe } from '../errores';
  import { estado } from '../estado.svelte';
  import { nativo } from '../plataforma';
  import { activar, programacion } from '../programacion.svelte';
  import { enlaces } from '../ruta.svelte';
  import { textos } from '../textos';

  const t = textos.avisosTelefono;
  const avisos = $derived(estado.preferencias.avisos);
  const bloqueados = $derived(
    avisos.activos && programacion.revisado && programacion.permiso !== 'concedido',
  );
  const suscripciones = $derived(
    estado.datos.registros
      .map(({ suscripcion }) => suscripcion)
      .filter(({ estado: situacion }) => situacion === 'activa')
      .toSorted((a, b) => a.nombre.localeCompare(b.nombre, 'es')),
  );
  let error = $state('');
  let rechazado = $state(false);

  async function cambiar(cambio: Partial<PreferenciasAvisos>) {
    error = '';
    try {
      await estado.preferir({ avisos: { ...avisos, ...cambio } });
    } catch (causa) {
      error = mensajeDe(causa);
    }
  }

  async function encender() {
    error = '';
    try {
      rechazado = !(await activar());
      if (!rechazado) {
        await cambiar({ activos: true });
      }
    } catch (causa) {
      error = mensajeDe(causa);
    }
  }

  async function probar() {
    error = '';
    try {
      if (await activar()) {
        await (await nativo()).enviarPrueba();
        estado.anunciar(t.pruebaEnviada);
      } else {
        rechazado = true;
      }
    } catch (causa) {
      error = mensajeDe(causa);
    }
  }

  function alternarDia(dia: number, elegido: boolean) {
    const dias = elegido
      ? [...avisos.dias, dia]
      : avisos.dias.filter((otro) => otro !== dia);
    if (dias.length === 0) {
      error = t.faltaDia;
      return false;
    }
    void cambiar({ dias: dias.toSorted((a, b) => a - b) });
    return true;
  }
</script>

<div class="pantalla">
  <h1 tabindex="-1">{t.titulo}</h1>
  <p class="explica intro">{t.explica}</p>
  {#if rechazado || bloqueados}
    <p class="nota intro" role="alert"><Icono nombre="alerta" />{t.comoPermitir}</p>
  {/if}
  {#if programacion.fallo}
    <p class="nota intro" role="alert"><Icono nombre="alerta" />{t.fallo}</p>
  {/if}
  {#if error}<p class="nota intro" role="alert"><Icono nombre="alerta" />{error}</p>{/if}
  {#if !avisos.activos}
    <button class="boton" type="button" onclick={encender}>{t.activar}</button>
  {:else}
    {#if bloqueados}
      <button class="boton" type="button" onclick={encender}>{t.activar}</button>
    {:else if !programacion.fallo}
      <p role="status">{t.programados(programacion.cantidad)}</p>
    {/if}
    <div class="campos">
      <fieldset>
        <legend>{t.dias}</legend>
        {#each ANTICIPACIONES_DE_AVISO as dia (dia)}
          <label class="marca-campo">
            <input
              type="checkbox"
              checked={avisos.dias.includes(dia)}
              onchange={(evento) => {
                const { currentTarget } = evento;
                if (!alternarDia(dia, currentTarget.checked)) {
                  currentTarget.checked = true;
                }
              }}
            />
            {t.anticipacion(dia)}
          </label>
        {/each}
      </fieldset>
      <Campo id="hora" etiqueta={t.hora} ayuda={t.horaAyuda}>
        {#snippet children(atributos)}
          <input
            {...atributos}
            type="time"
            required
            value={avisos.hora}
            onchange={({ currentTarget }) => {
              if (/^\d{2}:\d{2}$/.test(currentTarget.value)) {
                void cambiar({ hora: currentTarget.value });
              } else {
                currentTarget.value = avisos.hora;
              }
            }}
          />
        {/snippet}
      </Campo>
      <label class="marca-campo">
        <input
          type="checkbox"
          checked={avisos.mostrar_monto}
          onchange={({ currentTarget }) =>
            cambiar({ mostrar_monto: currentTarget.checked })}
        />
        <span>{t.mostrarMonto}<span class="sub ayuda">{t.mostrarMontoAyuda}</span></span>
      </label>
      {#if suscripciones.length > 0}
        <fieldset>
          <legend>{t.cuales}</legend>
          <ul class="filas">
            {#each suscripciones as { id, nombre } (id)}
              <li>
                <label class="marca-campo">
                  <input
                    type="checkbox"
                    checked={!avisos.excluidas.includes(id)}
                    onchange={({ currentTarget }) =>
                      cambiar({
                        excluidas: currentTarget.checked
                          ? avisos.excluidas.filter((otra) => otra !== id)
                          : [...avisos.excluidas, id],
                      })}
                  />
                  {nombre}
                </label>
              </li>
            {/each}
          </ul>
        </fieldset>
      {/if}
    </div>
    <div class="acciones">
      <button class="accion" type="button" onclick={probar}>{t.probar}</button>
      <button class="accion" type="button" onclick={() => cambiar({ activos: false })}>
        {t.desactivar}
      </button>
    </div>
    <p class="explica">{t.advertencia}</p>
  {/if}
  <p><a class="accion" href={enlaces.calendario}>{textos.calendario.abrir}</a></p>
</div>

<style>
  .intro {
    margin: 0.75rem 0 1.25rem;
  }
  .ayuda {
    display: block;
  }
  .filas .marca-campo {
    padding: 0.35rem 0;
  }
  .acciones {
    margin: 1rem 0;
  }
</style>

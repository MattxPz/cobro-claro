<script lang="ts">
  import Campo from '../componentes/Campo.svelte';
  import Dialogo from '../componentes/Dialogo.svelte';
  import Icono from '../componentes/Icono.svelte';
  import { mensajeDe } from '../errores';
  import { estado } from '../estado.svelte';
  import { mensajeParaPedirPago } from '../mensajes';
  import { nombreDe, repartoActual, YO } from '../reparto';
  import { enlaces } from '../ruta.svelte';
  import { textos } from '../textos';
  import {
    leer_monto,
    marcar_pagado,
    pagos_pendientes,
    registrar_pago,
    saldos,
    type CobroCompartido,
    type PagoPendiente,
  } from '../wasm/motor_wasm';

  interface Deuda {
    clave: string;
    cobro: CobroCompartido;
    pago: PagoPendiente;
    pagador: string;
  }

  const POR_PAGINA = 20;
  const t = textos.compartidas;
  const formatos = $derived(estado.formatos);
  let visibles = $state(POR_PAGINA);
  let parcial = $state.raw<Deuda | null>(null);
  let monto = $state('');
  let error = $state('');
  let ocupado = $state(false);
  let sinCopiar = $state('');

  const nombres = $derived(
    new Map(
      estado.datos.registros.flatMap(({ suscripcion }) =>
        (suscripcion.participantes ?? []).map(({ id }) => [
          id,
          nombreDe(suscripcion, id),
        ]),
      ),
    ),
  );
  const totales = $derived(
    saldos(estado.datos.compartidos)
      .filter(({ debe, le_deben }) => debe > 0n || le_deben > 0n)
      .sort(
        (a, b) => Number(b.participante_id === YO) - Number(a.participante_id === YO),
      ),
  );
  const deudas: Deuda[] = $derived(
    estado.datos.compartidos
      .toSorted((a, b) => b.fecha.localeCompare(a.fecha))
      .flatMap((cobro) => {
        const suscripcion = estado.registro(cobro.suscripcion_id)?.suscripcion;
        return suscripcion
          ? pagos_pendientes(suscripcion, cobro).map((pago) => ({
              clave: `${cobro.suscripcion_id}|${cobro.fecha}|${pago.participante_id}`,
              cobro,
              pago,
              pagador: nombreDe(suscripcion, cobro.pagador),
            }))
          : [];
      }),
  );
  const comparte = $derived(
    estado.datos.compartidos.length > 0 ||
      estado.datos.registros.some(({ suscripcion }) => repartoActual(suscripcion)),
  );

  function titulo({ cobro, pago, pagador }: Deuda): string {
    if (cobro.pagador === YO) {
      return t.teDebe(pago.nombre);
    }
    return pago.participante_id === YO
      ? t.debesA(pagador)
      : t.deuda(pago.nombre, pagador);
  }

  async function pagar(
    { cobro }: Deuda,
    cambio: (actual: CobroCompartido) => CobroCompartido,
  ): Promise<void> {
    await estado.aplicar((datos) => ({
      ...datos,
      compartidos: datos.compartidos.map((otro) =>
        otro.suscripcion_id === cobro.suscripcion_id && otro.fecha === cobro.fecha
          ? cambio(otro)
          : otro,
      ),
    }));
    estado.anunciar(t.registrado);
  }

  async function marcar(deuda: Deuda) {
    if (ocupado) {
      return;
    }
    ocupado = true;
    try {
      await pagar(deuda, (cobro) => marcar_pagado(cobro, deuda.pago.participante_id));
      document.querySelector<HTMLElement>('h1')?.focus({ preventScroll: true });
    } catch (causa) {
      estado.fallar(causa);
    } finally {
      ocupado = false;
    }
  }

  async function registrar(evento: SubmitEvent) {
    evento.preventDefault();
    if (!parcial || ocupado) {
      return;
    }
    const deuda = parcial;
    error = '';
    ocupado = true;
    try {
      const pagado = leer_monto(monto, deuda.pago.moneda, formatos.separador);
      await pagar(deuda, (cobro) =>
        registrar_pago(cobro, deuda.pago.participante_id, pagado),
      );
      parcial = null;
    } catch (causa) {
      const { tipo } = causa as { tipo?: string };
      error =
        tipo === 'decimal_invalido'
          ? textos.errores.motor.pagoInvalido
          : mensajeDe(causa);
    } finally {
      ocupado = false;
    }
  }

  async function copiar({ pago }: Deuda) {
    const texto = mensajeParaPedirPago(pago, formatos.idiomaNumeros);
    try {
      await navigator.clipboard.writeText(texto);
      estado.anunciar(t.copiado);
    } catch {
      sinCopiar = texto;
    }
  }
</script>

<div class="pantalla">
  <h1 tabindex="-1">{t.titulo}</h1>
  {#if !comparte}
    <p class="intro"><b>{t.vacio}.</b> {t.vacioDetalle}</p>
    <a
      class="boton"
      href={estado.datos.registros.length > 0 ? enlaces.gastos : enlaces.agregar}
    >
      {estado.datos.registros.length > 0 ? t.elegir : textos.inicio.agregarPrimera}
    </a>
  {:else}
    {#each estado.sinDividir as { suscripcion_id, fecha, error: causa } (suscripcion_id + fecha)}
      <p class="nota intro">
        <Icono nombre="alerta" />{t.sinDividir(
          estado.registro(suscripcion_id)?.suscripcion.nombre ?? '',
          formatos.diaYMes(fecha),
        )}
        {mensajeDe(causa)}
      </p>
    {/each}
    {#if deudas.length === 0}
      <p class="intro">{estado.datos.compartidos.length === 0 ? t.esperando : t.alDia}</p>
    {:else}
      <section>
        <h2>{t.saldos}</h2>
        <dl class="filas">
          {#each totales as { participante_id, moneda, le_deben, debe } (participante_id + moneda)}
            {const nombre = $derived(nombres.get(participante_id) ?? participante_id)}
            {const yo = $derived(participante_id === YO)}
            {#if le_deben > 0n}
              <div class="dato">
                <dt>{yo ? t.teDeben : t.leDeben(nombre)}</dt>
                <dd class="monto">{formatos.dinero(le_deben, moneda)}</dd>
              </div>
            {/if}
            {#if debe > 0n}
              <div class="dato">
                <dt>{yo ? t.debes : t.debe(nombre)}</dt>
                <dd class="monto">{formatos.dinero(debe, moneda)}</dd>
              </div>
            {/if}
          {/each}
        </dl>
      </section>
      <section>
        <h2>{t.pendientes}</h2>
        <ul class="filas">
          {#each deudas.slice(0, visibles) as deuda (deuda.clave)}
            {const { pago, cobro } = $derived(deuda)}
            {const contexto = $derived(
              `${titulo(deuda)}, ${t.cobro(pago.servicio, formatos.diaYMes(pago.fecha_cobro))}`,
            )}
            <li class="deuda">
              <span class="nombre">{titulo(deuda)}</span>
              <span class="monto">{formatos.dinero(pago.monto, pago.moneda)}</span>
              <span class="sub">
                {t.cobro(pago.servicio, formatos.diaYMes(pago.fecha_cobro))}
              </span>
              <div class="acciones">
                <button
                  class="accion"
                  type="button"
                  aria-label="{t.pagado}: {contexto}"
                  onclick={() => marcar(deuda)}
                >
                  {t.pagado}
                </button>
                <button
                  class="accion"
                  type="button"
                  aria-label="{t.parcial}: {contexto}"
                  onclick={() => {
                    monto = '';
                    error = '';
                    parcial = deuda;
                  }}
                >
                  {t.parcialCorto}
                </button>
                {#if cobro.pagador === YO}
                  <button
                    class="accion"
                    type="button"
                    aria-label="{t.copiar}: {contexto}"
                    onclick={() => copiar(deuda)}
                  >
                    {t.copiar}
                  </button>
                {/if}
              </div>
            </li>
          {/each}
        </ul>
        {#if deudas.length > visibles}
          <button class="accion" type="button" onclick={() => (visibles += POR_PAGINA)}>
            {t.anterioresVer(Math.min(deudas.length - visibles, POR_PAGINA))}
          </button>
        {/if}
      </section>
    {/if}
  {/if}
</div>

{#if parcial}
  <Dialogo titulo={t.parcial} cerrar={() => (parcial = null)}>
    <p>
      {titulo(parcial)}
      <b>{formatos.dinero(parcial.pago.monto, parcial.pago.moneda)}</b>.
    </p>
    <form class="campos" novalidate onsubmit={registrar}>
      <Campo
        id="pago"
        etiqueta="{t.cuanto(parcial.pago.nombre)} ({parcial.pago.moneda})"
        {error}
      >
        {#snippet children(atributos)}
          <input
            {...atributos}
            type="text"
            inputmode="decimal"
            maxlength="24"
            autocomplete="off"
            bind:value={monto}
          />
        {/snippet}
      </Campo>
      <div class="acciones">
        <button class="boton" type="submit" disabled={ocupado}>{t.registrar}</button>
        <button class="accion" type="button" onclick={() => (parcial = null)}>
          {textos.comun.cancelar}
        </button>
      </div>
    </form>
  </Dialogo>
{/if}

{#if sinCopiar}
  <Dialogo titulo={t.copiar} cerrar={() => (sinCopiar = '')}>
    <Campo id="mensaje" etiqueta={t.mensaje} ayuda={t.noCopiado}>
      {#snippet children(atributos)}
        <textarea
          {...atributos}
          rows="5"
          readonly
          onfocus={(evento) => evento.currentTarget.select()}>{sinCopiar}</textarea
        >
      {/snippet}
    </Campo>
    <button class="accion" type="button" onclick={() => (sinCopiar = '')}>
      {textos.comun.volver}
    </button>
  </Dialogo>
{/if}

<style>
  .intro {
    margin: var(--espacio-3) 0 var(--espacio-5);
    max-width: 60ch;
  }
  .deuda .nombre {
    flex: 1 1 5.5em;
  }
  .deuda {
    display: flex;
    flex-wrap: wrap;
    gap: 0 var(--espacio-4);
    padding: var(--espacio-3) 0 var(--espacio-1);
  }
  .deuda .acciones {
    column-gap: var(--espacio-4);
  }
  .deuda .sub,
  .deuda .acciones {
    flex: 1 1 100%;
  }
</style>

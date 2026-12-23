<script lang="ts">
  import AjustarCobro from '../componentes/AjustarCobro.svelte';
  import Confirmar from '../componentes/Confirmar.svelte';
  import Costo from '../componentes/Costo.svelte';
  import Desglose from '../componentes/Desglose.svelte';
  import Icono from '../componentes/Icono.svelte';
  import NotaTasas from '../componentes/NotaTasas.svelte';
  import { esEnlaceSeguro } from '../datos/formato';
  import type { Registro } from '../datos/tipos';
  import { estado } from '../estado.svelte';
  import { cicloDe, conMayuscula, textoCategoria, textoCiclo } from '../formatos';
  import { idsDe, nombreDe, repartoActual } from '../reparto';
  import { enlaces, ir } from '../ruta.svelte';
  import { textos } from '../textos';
  import {
    desgloses_de_aumento,
    precio_actual,
    proximo_con_costo,
    variaciones_de_precio,
    type DesgloseAumento,
    type VariacionPrecio,
  } from '../wasm/motor_wasm';

  const { registro }: { registro: Registro } = $props();
  const t = textos.detalle;
  let eliminando = $state(false);
  let ajustando = $state(false);
  const formatos = $derived(estado.formatos);
  const suscripcion = $derived(registro.suscripcion);
  const propia = $derived(estado.preferencias.moneda);
  const actual = $derived(precio_actual(suscripcion, estado.hoy));
  const proximo = $derived(
    proximo_con_costo(estado.sumarCargos(registro), estado.contexto),
  );
  const variaciones = $derived(variaciones_de_precio(suscripcion, estado.hoy));
  const desgloses = $derived(desgloses_de_aumento(suscripcion, propia, estado.hoy));
  const reparto = $derived(repartoActual(suscripcion));
  const enlace = $derived(suscripcion.enlace_cancelacion);

  function parteDe(id: string): string {
    const division = reparto?.division;
    if (division?.tipo === 'porcentajes') {
      const parte = division.partes.find(({ participante_id }) => participante_id === id);
      return parte ? textos.gastos.porcentaje(formatos.numero(parte.porcentaje)) : '';
    }
    if (division?.tipo === 'montos_fijos') {
      const fijo = division.montos.find(({ participante_id }) => participante_id === id);
      return fijo ? formatos.dinero(fijo.monto, division.moneda) : t.elResto;
    }
    return t.parteIgual;
  }
</script>

{#snippet variacion(titulo: string, datos: VariacionPrecio)}
  <div class="dato">
    <dt>{titulo}</dt>
    <dd>
      {#if datos.estado === 'sin_datos'}
        <span class="sub">{t.sinDatos}</span>
      {:else if datos.estado === 'no_comparables'}
        {t.noComparables(datos.anterior.moneda, datos.actual.moneda)}
      {:else if datos.diferencia === 0n}
        {t.sinCambios}
      {:else}
        <b>{formatos.dineroConSigno(datos.diferencia, datos.actual.moneda)}</b>
        {#if datos.porcentaje}({textos.gastos.porcentaje(
            formatos.numero(datos.porcentaje),
          )}){/if}
      {/if}
    </dd>
  </div>
{/snippet}

{#snippet causas(titulo: string, datos: DesgloseAumento)}
  {#if datos.estado === 'comparable'}
    <h3>{titulo}</h3>
    <p class="sub">
      {t.entre(formatos.fecha(datos.cobro_anterior), formatos.fecha(datos.cobro_actual))}
    </p>
    <dl class="filas">
      <div class="dato">
        <dt>{t.servicio}</dt>
        <dd>{formatos.dineroConSigno(datos.por_servicio, datos.moneda)}</dd>
      </div>
      <div class="dato">
        <dt>{t.cambio}</dt>
        <dd>{formatos.dineroConSigno(datos.por_tipo_de_cambio, datos.moneda)}</dd>
      </div>
      <div class="dato total">
        <dt>{t.totalCambio}</dt>
        <dd>{formatos.dineroConSigno(datos.aumento, datos.moneda)}</dd>
      </div>
    </dl>
  {:else if datos.estado === 'no_comparables'}
    <h3>{titulo}</h3>
    <p>{t.noComparables(datos.moneda_anterior, datos.moneda_actual)}</p>
  {/if}
{/snippet}

<div class="pantalla">
  <h1 tabindex="-1">{suscripcion.nombre}</h1>
  <p class="sub">
    {formatos.dinero(actual.monto, actual.moneda)}
    {textoCiclo(cicloDe(suscripcion))}, {textoCategoria(
      suscripcion.categoria,
    )}{#if suscripcion.estado !== 'activa'},
      {textos.estados[suscripcion.estado]}{/if}
  </p>
  <a class="accion" href={enlaces.editar(suscripcion.id)}>{textos.comun.editar}</a>

  <section class="proximo">
    <h2>{t.proximo}</h2>
    {#if proximo}
      <div class="dato">
        <span>
          {conMayuscula(formatos.diaSemana(proximo.cobro.fecha))}, {formatos.fecha(
            proximo.cobro.fecha,
          )}
        </span>
        <Costo resultado={proximo.resultado} />
      </div>
      {#if proximo.cobro.fin_de_prueba}
        <p class="nota"><Icono nombre="reloj" />{t.prueba}</p>
      {/if}
      {#if proximo.subio_desde}
        <p class="nota">
          <Icono nombre="sube" />{textos.inicio.subio(
            formatos.dinero(proximo.subio_desde.monto, proximo.subio_desde.moneda),
            formatos.dinero(proximo.cobro.monto, proximo.cobro.moneda),
          )}
        </p>
      {/if}
      {#if proximo.resultado.estado === 'calculado'}
        <Desglose costo={proximo.resultado.costo} origen={proximo.cobro.moneda} />
      {/if}
      <button class="accion" type="button" onclick={() => (ajustando = true)}>
        {t.otroDia}
      </button>
    {:else}
      <p>{t.sinProximo}</p>
    {/if}
  </section>

  <section>
    <h2>{t.cancelarla}</h2>
    {#if enlace && esEnlaceSeguro(enlace)}
      <a class="accion" href={enlace} target="_blank" rel="noopener noreferrer">
        {t.irACancelar}<span class="oculto"> {textos.comun.abreOtraPestana}</span>
      </a>
    {:else}
      <p>{t.sinEnlace}</p>
      <a class="accion" href={enlaces.editar(suscripcion.id)}>{t.agregarEnlace}</a>
    {/if}
  </section>

  <section>
    <h2>{t.historial}</h2>
    <ol class="filas">
      {#each suscripcion.precios.toReversed() as { desde, monto, moneda } (desde)}
        <li class="dato">
          <span>{t.desde(formatos.fecha(desde))}</span>
          <span class="monto">{formatos.dinero(monto, moneda)}</span>
        </li>
      {/each}
    </ol>
    <dl class="filas cambios">
      {@render variacion(t.desdeAnterior, variaciones.desde_anterior)}
      {@render variacion(t.ultimos12, variaciones.ultimos_12_meses)}
    </dl>
  </section>

  {#if actual.moneda !== propia || suscripcion.precios.length > 1}
    <section>
      <h2>{t.porQue}</h2>
      {#if desgloses.desde_anterior.estado === 'sin_datos' && desgloses.ultimos_12_meses.estado === 'sin_datos'}
        <p class="explica">{t.sinDesglose}</p>
      {:else}
        <p class="sub">{t.porQueAyuda}</p>
        {@render causas(t.desdeAnterior, desgloses.desde_anterior)}
        {@render causas(t.ultimos12, desgloses.ultimos_12_meses)}
      {/if}
    </section>
  {/if}

  <section>
    <h2>{t.participantes}</h2>
    {#if reparto}
      <p class="sub">{t.repartoDesde(formatos.fecha(reparto.desde))}</p>
      <ul class="filas">
        {#each idsDe(reparto) as id (id)}
          <li class="dato">
            <span>
              {nombreDe(suscripcion, id)}{#if id === reparto.pagador}<span
                  class="sub paga"
                >
                  {t.etiquetaPaga}
                </span>{/if}
            </span>
            <span class="valor">{parteDe(id)}</span>
          </li>
        {/each}
      </ul>
    {:else}
      <p>{t.sola}</p>
    {/if}
    <a class="accion" href={enlaces.compartir(suscripcion.id)}>
      {reparto ? t.cambiarReparto : t.compartir}
    </a>
  </section>

  <section>
    <button class="accion" type="button" onclick={() => (eliminando = true)}>
      {t.eliminar}
    </button>
  </section>
  <NotaTasas moneda={actual.moneda} />
</div>

{#if ajustando}
  <AjustarCobro {suscripcion} cerrar={() => (ajustando = false)} />
{/if}
{#if eliminando}
  <Confirmar
    titulo={t.confirmarEliminar(suscripcion.nombre)}
    detalle={t.confirmarDetalle}
    confirmar={textos.comun.eliminar}
    accion={async () => {
      const { id } = suscripcion;
      ir(enlaces.inicio);
      await estado.eliminar(id).catch((causa: unknown) => estado.fallar(causa));
    }}
    cerrar={() => (eliminando = false)}
  />
{/if}

<style>
  h1 + .sub {
    margin-top: var(--espacio-1);
  }
  h3 {
    margin-top: var(--espacio-4);
  }
  .nota {
    margin-bottom: var(--espacio-2);
  }
  .cambios {
    margin-top: var(--espacio-3);
  }
  .total {
    font-weight: var(--peso-monto);
  }
  .paga::before {
    content: ', ';
  }
</style>

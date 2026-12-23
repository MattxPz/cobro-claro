<script lang="ts">
  import { estado } from '../estado.svelte';
  import { cicloDe, textoCiclo } from '../formatos';
  import { enlaces } from '../ruta.svelte';
  import { textos } from '../textos';
  import type { DiaDeCobros, MesDeCobros } from '../wasm/motor_wasm';
  import Costo from './Costo.svelte';
  import Desglose from './Desglose.svelte';
  import Icono from './Icono.svelte';

  const { mes, primero }: { mes: MesDeCobros; primero: boolean } = $props();
  const t = textos.inicio;
  const formatos = $derived(estado.formatos);

  function cuando(dia: DiaDeCobros): string {
    if (dia.dias_restantes === 0) {
      return t.hoyMinuscula;
    }
    return dia.dias_restantes === 1
      ? t.mananaMinuscula
      : t.elMinuscula(formatos.diaYMes(dia.fecha));
  }
</script>

{#snippet hueco(dias: number)}
  {#if dias > 0}
    <li class="hueco" aria-hidden="true">
      <span class="vacios">
        {#each { length: dias }, indice (indice)}<i></i>{/each}
      </span>
    </li>
  {/if}
{/snippet}

<h2 class={{ oculto: primero }}>{t.lista(formatos.mes(mes.fin))}</h2>
<ol class="linea">
  {#if primero}
    <li class="hoy">
      <p class="fecha"><b>{formatos.dia(estado.hoy)}</b></p>
      <span class="estacion"></span>
      <p>{t.hoyEs(formatos.diaSemana(estado.hoy))}</p>
    </li>
  {/if}
  {#each mes.dias as dia (dia.fecha)}
    {@render hueco(dia.dias_vacios_antes)}
    <li class={{ prueba: dia.cobros.some(({ cobro }) => cobro.fin_de_prueba) }}>
      <p class="fecha">
        {#if !primero || dia.dias_restantes > 0}
          <b>{formatos.dia(dia.fecha)}</b><span>
            {formatos.diaSemanaCorto(dia.fecha)}
          </span>
        {/if}
      </p>
      <span class="estacion"></span>
      <div class="cobros">
        {#each dia.cobros as { cobro, resultado, subio_desde } (cobro.suscripcion_id)}
          {const suscripcion = $derived(
            estado.registro(cobro.suscripcion_id)?.suscripcion,
          )}
          {#if suscripcion}
            <details>
              <summary>
                <span class="nombre">{suscripcion.nombre}</span>
                <Costo {resultado} />
                <span class="sub">
                  <span class="entero">{formatos.dinero(cobro.monto, cobro.moneda)}</span>
                  {textoCiclo(cicloDe(suscripcion))}
                </span>
                <span class="ver">{t.desglose}<Icono nombre="abre" clase="gira" /></span>
                {#if cobro.fin_de_prueba}
                  <span class="nota">
                    <Icono nombre="reloj" />{t.notaPrueba(cuando(dia))}
                  </span>
                {/if}
                {#if subio_desde}
                  <span class="nota">
                    <Icono nombre="sube" />{t.subio(
                      formatos.dinero(subio_desde.monto, subio_desde.moneda),
                      formatos.dinero(cobro.monto, cobro.moneda),
                    )}
                  </span>
                {/if}
              </summary>
              <div class="dentro">
                {#if resultado.estado === 'calculado'}
                  <Desglose costo={resultado.costo} origen={cobro.moneda} />
                {/if}
                <a class="accion" href={enlaces.detalle(suscripcion.id)}>
                  {t.verDetalle}<span class="oculto">
                    {textos.compartidas.de(suscripcion.nombre)}
                  </span>
                </a>
              </div>
            </details>
          {/if}
        {/each}
      </div>
    </li>
  {/each}
  {@render hueco(mes.dias_vacios_al_final)}
  <li class="final">
    <p class="fecha">
      <b>{formatos.dia(mes.fin)}</b><span>{formatos.diaSemanaCorto(mes.fin)}</span>
    </p>
    <span class="estacion"></span>
    <div class="termina">
      <span class="nombre">{t.finDeMes(formatos.mes(mes.fin))}</span>
      {#if mes.total.cantidad > mes.total.sin_costo}
        <span class="monto">
          {formatos.dinero(mes.total.total, estado.preferencias.moneda, false)}
        </span>
      {/if}
      <span class="sub">
        {mes.total.sin_costo > 0 && !estado.consultando
          ? textos.avisos.parcial(mes.total.sin_costo)
          : t.suma(mes.total.cantidad)}
      </span>
    </div>
  </li>
</ol>

<style>
  h2:not(.oculto) {
    font-size: var(--texto-seccion);
    font-weight: var(--peso-fuerte);
    padding: var(--espacio-6) 0 var(--espacio-3);
  }
  .linea > li {
    display: grid;
    grid-template-columns: 2.25rem 1.5rem minmax(0, 1fr);
    column-gap: var(--espacio-2);
    position: relative;
  }
  .linea > li::before {
    content: '';
    position: absolute;
    left: 3.125rem;
    width: var(--linea-ancho);
    top: 0;
    bottom: 0;
    background: var(--color-linea);
  }
  .hoy {
    padding: var(--espacio-5) 0 var(--espacio-2);
  }
  .hoy p {
    font-weight: var(--peso-medio);
  }
  .fecha {
    text-align: right;
    line-height: 1;
    padding-top: var(--espacio-3);
  }
  .hoy .fecha {
    padding-top: 0;
  }
  .fecha b {
    display: block;
    font-size: var(--texto-dia);
    font-weight: var(--peso-fuerte);
  }
  .fecha span {
    font-size: var(--texto-menor);
    color: var(--color-suave);
  }
  .estacion {
    position: relative;
    width: var(--estacion-tamano);
    height: var(--estacion-tamano);
    margin-top: var(--espacio-3);
    border-radius: 50%;
    background: var(--color-fondo);
    border: var(--estacion-borde) solid var(--color-tinta);
  }
  .prueba .estacion {
    border-radius: var(--radio-marca);
    transform: rotate(45deg) scale(0.88);
  }
  .hoy .estacion {
    height: 0.5rem;
    border-radius: 0;
    border: 0;
    background: var(--color-tinta);
    margin-top: var(--espacio-1);
  }
  .final .estacion {
    border-radius: var(--radio-marca);
    background: var(--color-tinta);
  }
  .linea > li.final::before {
    bottom: auto;
    height: 1.5rem;
  }
  .vacios {
    grid-column: 2;
    position: relative;
    display: grid;
    justify-items: center;
  }
  .vacios i {
    display: block;
    height: var(--linea-dia-vacio);
    width: var(--linea-ancho);
    border-bottom: 2px solid var(--color-fondo);
  }
  .cobros {
    min-width: 0;
  }
  details {
    min-width: 0;
    border-bottom: var(--raya-ancho) solid var(--color-raya);
  }
  summary {
    gap: 0 var(--espacio-2);
    padding: var(--espacio-3) 0;
    min-height: var(--alto-fila);
    display: flex;
    flex-wrap: wrap;
  }
  summary .nombre,
  .termina .nombre {
    flex: 1 1 5.5em;
  }
  summary .sub {
    flex: 1 1 max(6em, calc(100% - 7em));
  }
  .ver {
    align-self: end;
    justify-self: end;
    white-space: nowrap;
    display: flex;
    align-items: center;
    gap: var(--espacio-1);
    color: var(--color-suave);
    font-size: var(--texto-menor);
    margin-left: auto;
  }
  .nota {
    margin-top: var(--espacio-1);
    flex: 1 1 100%;
  }
  .dentro {
    padding-bottom: var(--espacio-2);
  }
  .termina {
    padding: var(--espacio-3) 0 0;
    gap: 0 var(--espacio-2);
    display: flex;
    flex-wrap: wrap;
  }
  .termina .monto {
    font-size: var(--texto-total);
    font-weight: var(--peso-fuerte);
  }
  .termina .sub {
    flex: 1 1 100%;
  }
  @media (min-width: 60rem) {
    .linea > li {
      column-gap: var(--espacio-5);
      grid-template-columns: 3rem 1.5rem minmax(0, 1fr);
    }
    .linea > li::before {
      left: 4.875rem;
    }
    summary {
      display: grid;
      grid-template-columns: minmax(0, 3fr) minmax(0, 2fr) minmax(9rem, auto);
    }
    summary > :global(:nth-child(2)) {
      grid-column: 3;
      grid-row: 1;
    }
    summary .sub {
      grid-column: 2;
      grid-row: 1;
      padding-right: 0;
      align-self: center;
      text-align: right;
    }
    .ver {
      grid-column: 3;
      grid-row: 2;
    }
    .nota {
      grid-column: 1/3;
      margin: 0;
    }
    .dentro {
      max-width: 26rem;
      margin-left: auto;
    }
  }
</style>

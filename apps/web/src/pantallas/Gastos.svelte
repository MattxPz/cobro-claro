<script lang="ts">
  import NotaTasas from '../componentes/NotaTasas.svelte';
  import { estado } from '../estado.svelte';
  import { cicloDe, textoCategoria, textoCiclo } from '../formatos';
  import { enlaces } from '../ruta.svelte';
  import { textos } from '../textos';
  import {
    precio_actual,
    resumen_de_gastos,
    type TotalEstimado,
  } from '../wasm/motor_wasm';

  const t = textos.gastos;
  const formatos = $derived(estado.formatos);
  const resumen = $derived(resumen_de_gastos(estado.conCargos, estado.contexto));
  const mensuales = $derived(
    new Map(
      resumen.suscripciones.map(({ suscripcion_id, mensual }) => [
        suscripcion_id,
        mensual,
      ]),
    ),
  );
  const ordenadas = $derived(
    estado.datos.registros
      .map(({ suscripcion }) => suscripcion)
      .sort((a, b) => a.nombre.localeCompare(b.nombre, 'es')),
  );
  const dinero = (monto: bigint) =>
    formatos.dinero(monto, estado.preferencias.moneda, false);

  function parte(porcentaje: string, mensual: bigint): string {
    return /[1-9]/.test(porcentaje) || mensual === 0n
      ? t.porcentaje(formatos.numero(porcentaje))
      : t.casiNada;
  }
</script>

{#snippet total(titulo: string, datos: TotalEstimado, ayuda = '')}
  <div class="grande">
    <dt>{titulo}</dt>
    <dd>
      {#if datos.cantidad > datos.sin_costo || datos.cantidad === 0}
        <span class="monto">{dinero(datos.total)}</span>
      {/if}
      {#if datos.sin_costo > 0}
        <span class="sub">
          {estado.consultando
            ? textos.comun.calculando
            : textos.avisos.parcial(datos.sin_costo)}
        </span>
      {/if}
    </dd>
    {#if ayuda}<dd class="sub ayuda">{ayuda}</dd>{/if}
  </div>
{/snippet}

<div class="pantalla">
  <h1 tabindex="-1">{t.titulo(formatos.mes(estado.hoy))}</h1>
  {#if estado.datos.registros.length === 0}
    <p class="vacio">{t.vacio}</p>
    <a class="boton" href={enlaces.agregar}>{textos.inicio.agregarPrimera}</a>
  {:else}
    <dl class="filas totales">
      {@render total(t.mes, resumen.mes)}
      {@render total(t.mensual, resumen.mensual, t.mensualAyuda)}
    </dl>
    {#if resumen.categorias.length > 0}
      <section>
        <h2>{t.categorias}</h2>
        <ul>
          {#each resumen.categorias as { categoria, mensual, porcentaje } (categoria)}
            <li class="categoria">
              <span class="nombre">
                {textoCategoria(categoria)}
                {#if porcentaje}<span class="sub parte">
                    {parte(porcentaje, mensual)}
                  </span>{/if}
              </span>
              <span class="monto">{dinero(mensual)}</span>
              {#if porcentaje}
                <span class="barra" aria-hidden="true">
                  <span style:width="{porcentaje}%"></span>
                </span>
              {/if}
            </li>
          {/each}
        </ul>
      </section>
    {/if}
    <section>
      <h2>{t.todas}</h2>
      <ul class="filas">
        {#each ordenadas as suscripcion (suscripcion.id)}
          {const precio = $derived(precio_actual(suscripcion, estado.hoy))}
          {const mensual = $derived(mensuales.get(suscripcion.id))}
          <li>
            <a class="fila" href={enlaces.detalle(suscripcion.id)}>
              <span class="nombre">{suscripcion.nombre}</span>
              {#if mensual !== undefined}
                <span class="monto">{dinero(mensual)}</span>
              {:else}
                <span class="sub estado">
                  {suscripcion.estado !== 'activa'
                    ? textos.estados[suscripcion.estado]
                    : mensuales.has(suscripcion.id)
                      ? textos.comun.sinCosto
                      : t.sinEquivalente}
                </span>
              {/if}
              <span class="sub">
                {formatos.dinero(precio.monto, precio.moneda)}
                {textoCiclo(cicloDe(suscripcion))}
              </span>
            </a>
          </li>
        {/each}
      </ul>
    </section>
    <NotaTasas />
  {/if}
</div>

<style>
  .vacio {
    margin: var(--espacio-3) 0 var(--espacio-5);
  }
  .totales {
    margin-top: var(--espacio-4);
  }
  .grande {
    gap: 0 var(--espacio-4);
    align-items: baseline;
    padding: var(--espacio-3) 0;
    display: flex;
    flex-wrap: wrap;
  }
  .grande dt,
  .categoria .nombre,
  .fila .nombre {
    flex: 1 1 5.5em;
  }
  .fila .sub:not(.estado) {
    flex: 1 1 max(6em, calc(100% - 7em));
  }
  .grande dd {
    max-width: 100%;
    margin-left: auto;
    display: grid;
    justify-items: end;
  }
  .grande .ayuda {
    margin-left: 0;
    justify-items: start;
    max-width: 46ch;
    flex: 1 1 100%;
  }
  .grande .monto {
    font-size: var(--texto-dia);
    font-weight: var(--peso-fuerte);
  }
  .categoria {
    gap: var(--espacio-1) var(--espacio-4);
    align-items: center;
    padding: var(--espacio-2) 0;
    display: flex;
    flex-wrap: wrap;
  }
  .parte {
    font-weight: var(--peso-normal);
    margin-left: var(--espacio-1);
  }
  .barra {
    display: block;
    height: 0.5rem;
    background: var(--color-raya);
    flex: 1 1 100%;
  }
  .barra span {
    display: block;
    height: 100%;
    min-width: 2px;
    background: var(--color-tinta);
  }
  .fila {
    gap: 0 var(--espacio-4);
    padding: var(--espacio-3) 0;
    min-height: var(--alto-fila);
    text-decoration: none;
    display: flex;
    flex-wrap: wrap;
  }
  .categoria:first-child,
  li:first-child .fila {
    padding-top: 0;
  }
  .fila:hover .nombre {
    text-decoration: underline;
    text-underline-offset: 0.25rem;
  }
  .estado {
    text-align: right;
    margin-left: auto;
  }
</style>

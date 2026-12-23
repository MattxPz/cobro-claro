<script lang="ts">
  import { estado } from '../estado.svelte';
  import { enlaces, type Ruta } from '../ruta.svelte';
  import { textos } from '../textos';
  import { proximo_dia } from '../wasm/motor_wasm';
  import Icono, { type NombreIcono } from './Icono.svelte';

  const { ruta }: { ruta: Ruta } = $props();
  const inicio = $derived(ruta.pantalla === 'inicio');
  const dia = $derived(proximo_dia(estado.conCargos, estado.contexto));
  const unico = $derived(dia?.cobros.length === 1 ? dia.cobros[0] : undefined);
  const registro = $derived(unico && estado.registro(unico.cobro.suscripcion_id));
  const t = textos.inicio;

  const cuando = $derived(
    !dia
      ? ''
      : dia.dias_restantes === 0
        ? t.hoy
        : dia.dias_restantes === 1
          ? t.manana
          : t.el(estado.formatos.diaYMes(dia.fecha)),
  );
  const titular = $derived.by(() => {
    if (estado.datos.registros.length === 0) {
      return t.vacio;
    }
    if (!dia) {
      return t.sinProximos;
    }
    if (dia.total.sin_costo === 0) {
      return t.titular(
        cuando,
        estado.formatos.dinero(dia.total.total, estado.preferencias.moneda, false),
      );
    }
    return unico
      ? t.titular(cuando, estado.formatos.dinero(unico.cobro.monto, unico.cobro.moneda))
      : t.titularCantidad(cuando, dia.cobros.length);
  });
  const explica = $derived.by(() => {
    if (!dia) {
      return estado.datos.registros.length === 0 ? t.vacioDetalle : t.sinProximosDetalle;
    }
    if (!unico || !registro) {
      return dia.total.sin_costo === 0 ? t.son(dia.cobros.length) : '';
    }
    const prueba = !unico.cobro.fin_de_prueba
      ? ''
      : dia.dias_restantes === 0
        ? t.pruebaHoy
        : dia.dias_restantes === 1
          ? t.pruebaManana
          : t.pruebaDespues;
    return `${t.es(registro.suscripcion.nombre)} ${prueba}`.trim();
  });
  const secciones: {
    enlace: string;
    icono: NombreIcono;
    texto: string;
    propias: string[];
  }[] = [
    {
      enlace: enlaces.inicio,
      icono: 'cobros',
      texto: textos.nav.cobros,
      propias: ['inicio', 'agregar', 'detalle', 'editar', 'compartir'],
    },
    {
      enlace: enlaces.gastos,
      icono: 'gastos',
      texto: textos.nav.gastos,
      propias: ['gastos'],
    },
    {
      enlace: enlaces.compartidas,
      icono: 'compartidas',
      texto: textos.nav.compartidas,
      propias: ['compartidas'],
    },
    {
      enlace: enlaces.ajustes,
      icono: 'ajustes',
      texto: textos.nav.ajustes,
      propias: ['ajustes', 'calendario', 'avisos'],
    },
  ];
</script>

<header class={['panel', { inicio }]}>
  <div class="cabeza">
    <a class="marca" href={enlaces.inicio}>{textos.titulo}</a>
    {#if ruta.pantalla !== 'agregar'}
      <a class="accion sin-raya" href={enlaces.agregar}>
        <Icono nombre="mas" />{textos.comun.agregar}
      </a>
    {/if}
  </div>
  <div class="frase">
    <svelte:element
      this={inicio ? 'h1' : 'p'}
      class={['titular', { largo: titular.length > 38 }]}
      tabindex={inicio ? -1 : undefined}
    >
      {titular}
    </svelte:element>
    {#if explica}<p class="explica">{explica}</p>{/if}
    {#if inicio}
      {#if estado.datos.registros.length === 0}
        <a class="boton" href={enlaces.agregar}>{t.agregarPrimera}</a>
      {:else if registro}
        <a class="boton" href={enlaces.detalle(registro.suscripcion.id)}>
          {unico?.cobro.fin_de_prueba ? t.comoCancelar : t.verDetalle}
        </a>
      {/if}
    {/if}
  </div>
  <nav aria-label={textos.nav.principal}>
    <ul>
      {#each secciones as { enlace, icono, texto, propias } (enlace)}
        <li>
          <a
            href={enlace}
            aria-current={ruta.pantalla === propias[0]
              ? 'page'
              : propias.includes(ruta.pantalla)
                ? 'true'
                : undefined}
          >
            <Icono nombre={icono} /><span>{texto}</span>
          </a>
        </li>
      {/each}
    </ul>
  </nav>
</header>

<style>
  .panel {
    padding: var(--espacio-2) var(--margen-pagina) 0;
  }
  .panel.inicio {
    background: var(--color-panel);
    color: var(--color-sobre-panel);
    padding-bottom: var(--espacio-5);
  }
  .cabeza {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    align-items: center;
    min-height: 3.5rem;
  }
  .marca {
    display: inline-flex;
    align-items: center;
    min-height: var(--alto-tactil);
    font-weight: var(--peso-fuerte);
    font-size: var(--texto-marca);
    text-decoration: none;
  }
  .frase {
    display: none;
  }
  .inicio .frase {
    display: block;
  }
  .titular {
    font-size: var(--texto-titular);
    line-height: 1.08;
    font-weight: var(--peso-fuerte);
    letter-spacing: -0.02em;
    text-wrap: balance;
    margin: var(--espacio-3) 0;
  }
  .titular.largo {
    font-size: var(--texto-pantalla);
  }
  .explica {
    max-width: 34ch;
    font-size: var(--texto-explica);
  }
  .boton {
    margin-top: var(--espacio-4);
  }
  .inicio :global(:focus-visible) {
    outline-color: var(--color-sobre-panel);
  }
  nav {
    position: fixed;
    z-index: 2;
    inset: auto 0 0;
    background: var(--color-fondo);
    color: var(--color-tinta);
    border-top: var(--raya-ancho) solid var(--color-raya);
    padding-bottom: env(safe-area-inset-bottom);
  }
  .inicio nav :global(:focus-visible) {
    outline-color: var(--color-foco);
  }
  nav :global(:focus-visible) {
    outline-offset: -3px;
  }
  ul {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
  }
  li a {
    hyphens: auto;
    text-align: center;
    display: grid;
    justify-items: center;
    align-content: center;
    gap: var(--espacio-1);
    min-height: 3.75rem;
    font-size: var(--texto-nav);
    text-decoration: none;
    color: var(--color-suave);
  }
  li a[aria-current] {
    color: var(--color-tinta);
    font-weight: var(--peso-monto);
    box-shadow: inset 0 0.25rem var(--color-linea);
  }
  @media (min-width: 60rem) {
    .panel,
    .panel.inicio {
      background: var(--color-panel);
      color: var(--color-sobre-panel);
      padding: var(--espacio-5) var(--espacio-6);
      position: sticky;
      top: 0;
      height: 100vh;
      display: flex;
      flex-direction: column;
      overflow-y: auto;
    }
    .frase {
      display: block;
    }
    .titular {
      margin-top: var(--espacio-7);
    }
    .panel :global(:focus-visible),
    .inicio nav :global(:focus-visible) {
      outline-color: var(--color-sobre-panel);
    }
    nav {
      position: static;
      margin-top: auto;
      padding-top: var(--espacio-5);
      background: none;
      color: inherit;
      border: 0;
    }
    ul {
      display: block;
    }
    li a {
      display: flex;
      justify-content: flex-start;
      align-items: center;
      gap: var(--espacio-3);
      min-height: var(--alto-tactil);
      color: inherit;
    }
    li a[aria-current] {
      color: inherit;
      box-shadow: none;
      text-decoration: underline;
      text-decoration-thickness: 0.2rem;
      text-underline-offset: 0.35rem;
    }
  }
</style>

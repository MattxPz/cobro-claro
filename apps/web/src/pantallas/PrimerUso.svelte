<script lang="ts">
  import Icono from '../componentes/Icono.svelte';
  import PaisMoneda from '../componentes/PaisMoneda.svelte';
  import { mensajeDe } from '../errores';
  import { estado } from '../estado.svelte';
  import { enlaces, ir } from '../ruta.svelte';
  import { textos } from '../textos';

  const t = textos.primerUso;
  let lugar = $state({
    pais: estado.preferencias.pais,
    moneda: estado.preferencias.moneda,
  });
  let error = $state('');

  async function entrar(confirmado: boolean) {
    error = '';
    try {
      ir(confirmado ? enlaces.agregar : enlaces.inicio);
      await estado.preferir({ ...lugar, confirmado });
    } catch (causa) {
      error = mensajeDe(causa);
    }
  }
</script>

<div class="marco">
  <header>
    <p class="marca">{textos.titulo}</p>
    <h1>{t.titulo}</h1>
    <p class="explica">{t.explica}</p>
  </header>
  <main>
    <form
      onsubmit={(evento) => {
        evento.preventDefault();
        void entrar(true);
      }}
    >
      <PaisMoneda {...lugar} cambiar={(cambio) => (lugar = cambio)} />
      {#if error}<p class="nota" role="alert"><Icono nombre="alerta" />{error}</p>{/if}
      <div class="acciones">
        <button class="boton" type="submit">{t.seguir}</button>
        <button class="accion" type="button" onclick={() => entrar(false)}>
          {t.saltar}
        </button>
      </div>
      <p class="pie">{t.privado}</p>
    </form>
  </main>
</div>

<style>
  header {
    background: var(--color-panel);
    color: var(--color-sobre-panel);
    padding: var(--espacio-5) var(--espacio-4) var(--espacio-6);
  }
  .marca {
    font-weight: var(--peso-fuerte);
    font-size: var(--texto-marca);
  }
  h1 {
    font-size: var(--texto-titular);
    line-height: 1.08;
    font-weight: var(--peso-fuerte);
    letter-spacing: -0.02em;
    text-wrap: balance;
    margin: var(--espacio-6) 0 var(--espacio-3);
  }
  .explica {
    max-width: 34ch;
    font-size: var(--texto-explica);
  }
  main {
    padding: var(--espacio-6) var(--espacio-4);
    max-width: 36rem;
  }
  form {
    display: grid;
    gap: var(--espacio-5);
  }
  .pie {
    margin: 0;
  }
  @media (min-width: 60rem) {
    .marco {
      display: grid;
      grid-template-columns: 24rem minmax(0, 1fr);
      min-height: 100vh;
    }
    header {
      padding: var(--espacio-6) var(--espacio-6);
    }
    main {
      padding: calc(var(--espacio-7) * 3) var(--espacio-7) var(--espacio-7);
      max-width: 40rem;
    }
  }
</style>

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
    padding: 1.25rem 1rem 2rem;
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
    margin: 2rem 0 0.75rem;
  }
  .explica {
    max-width: 34ch;
    font-size: var(--texto-explica);
  }
  main {
    padding: 2rem 1rem;
    max-width: 36rem;
  }
  form {
    display: grid;
    gap: 1.5rem;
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
      padding: 2.5rem 2rem;
    }
    main {
      padding: 9rem 3rem 3rem;
      max-width: 40rem;
    }
  }
</style>

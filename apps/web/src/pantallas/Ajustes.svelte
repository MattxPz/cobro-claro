<script lang="ts">
  import CargoEditable from '../componentes/CargoEditable.svelte';
  import Confirmar from '../componentes/Confirmar.svelte';
  import Importar from '../componentes/Importar.svelte';
  import PaisMoneda from '../componentes/PaisMoneda.svelte';
  import TasaMoneda from '../componentes/TasaMoneda.svelte';
  import { escribirCopia } from '../datos/formato';
  import type { Preferencias, Tema } from '../datos/tipos';
  import { estado } from '../estado.svelte';
  import { COMISION_TARJETA } from '../paises';
  import { esAndroid, guardarArchivo } from '../plataforma';
  import { enlaces, ir } from '../ruta.svelte';
  import { textos } from '../textos';

  const t = textos.ajustes;
  let borrando = $state(false);
  const comision = {
    id: COMISION_TARJETA,
    nombre: textos.comisionTarjeta,
    porcentaje: '0',
  };

  async function preferir(cambio: Partial<Preferencias>) {
    try {
      await estado.preferir(cambio);
      estado.anunciar(textos.avisos.guardado);
    } catch (causa) {
      estado.fallar(causa);
    }
  }

  async function exportar() {
    try {
      const guardado = await guardarArchivo(
        escribirCopia(estado.datos, new Date()),
        `${t.archivo}-${estado.hoy}.json`,
        'application/json',
      );
      if (guardado) {
        estado.anunciar(t.exportada);
      }
    } catch (causa) {
      estado.fallar(causa);
    }
  }
</script>

<div class="pantalla">
  <h1 tabindex="-1">{t.titulo}</h1>
  <p class="explica">{t.estimaciones}</p>

  <section>
    <h2>{t.lugar}</h2>
    <PaisMoneda
      pais={estado.pais.codigo}
      moneda={estado.preferencias.moneda}
      cambiar={(lugar) => preferir({ ...lugar, confirmado: true })}
    />
  </section>

  <section>
    <h2>{t.tasas}</h2>
    {#each estado.monedasConTasa as moneda (moneda)}
      <TasaMoneda {moneda} />
    {:else}
      <p>{t.tasasNinguna}</p>
    {/each}
  </section>

  <section>
    <h2>{t.porcentajes}</h2>
    <div class="campos">
      {#each [...estado.pais.cargos, comision] as cargo (estado.pais.codigo + cargo.id)}
        <CargoEditable {cargo} />
      {/each}
    </div>
    {#if Object.keys(estado.ediciones).length > 0}
      <button
        class="accion"
        type="button"
        onclick={() =>
          estado.restaurarCargos().then(
            () => estado.anunciar(textos.avisos.guardado),
            (causa: unknown) => estado.fallar(causa),
          )}
      >
        {t.restaurar}
      </button>
    {/if}
  </section>

  <section>
    <fieldset>
      <legend><h2>{t.tema}</h2></legend>
      {#each Object.entries(t.temas) as [valor, texto] (valor)}
        <label class="marca-campo">
          <input
            type="radio"
            name="tema"
            value={valor}
            checked={estado.preferencias.tema === valor}
            onchange={() => preferir({ tema: valor as Tema })}
          />
          {texto}
        </label>
      {/each}
    </fieldset>
  </section>

  <section>
    <h2>{t.avisos}</h2>
    <p class="explica">{esAndroid ? t.avisosTelefonoAyuda : t.avisosAyuda}</p>
    {#if esAndroid}
      <a class="accion" href={enlaces.avisos}>{textos.avisosTelefono.configurar}</a>
    {:else}
      <a class="accion" href={enlaces.calendario}>{textos.calendario.abrir}</a>
    {/if}
  </section>

  <section>
    <h2>{t.datos}</h2>
    <p class="explica">{t.datosAyuda}</p>
    <div class="acciones">
      <button class="accion" type="button" onclick={exportar}>{t.exportar}</button>
      <Importar />
      <button class="accion" type="button" onclick={() => (borrando = true)}>
        {t.borrar}
      </button>
    </div>
  </section>
</div>

{#if borrando}
  <Confirmar
    titulo={t.confirmarBorrar}
    detalle={t.confirmarBorrarDetalle}
    confirmar={t.borrarTodo}
    accion={async () => {
      await estado.borrar();
      ir(enlaces.inicio);
    }}
    cerrar={() => (borrando = false)}
  />
{/if}

<style>
  h1 + .explica {
    margin-top: 0.5rem;
  }
  .campos {
    margin-top: 0.75rem;
  }
</style>

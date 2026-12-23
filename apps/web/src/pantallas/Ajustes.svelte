<script lang="ts">
  import AvisosCorreo from '../componentes/AvisosCorreo.svelte';
  import CargoEditable from '../componentes/CargoEditable.svelte';
  import Confirmar from '../componentes/Confirmar.svelte';
  import Icono from '../componentes/Icono.svelte';
  import Importar from '../componentes/Importar.svelte';
  import PaisMoneda from '../componentes/PaisMoneda.svelte';
  import TasaMoneda from '../componentes/TasaMoneda.svelte';
  import { correo } from '../correo/registro.svelte';
  import { escribirCopia } from '../datos/formato';
  import type { Preferencias, Tema } from '../datos/tipos';
  import { estado } from '../estado.svelte';
  import { COMISION_TARJETA } from '../paises';
  import { esAndroid, guardarArchivo } from '../plataforma';
  import { activar } from '../programacion.svelte';
  import { enlaces, ir } from '../ruta.svelte';
  import { textos } from '../textos';

  const t = textos.ajustes;
  let borrando = $state(false);
  let abierto = $state(false);
  let rechazado = $state(false);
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

  async function notificar(encendida: boolean) {
    rechazado = false;
    try {
      if (encendida && !(await activar())) {
        rechazado = true;
        return;
      }
      await estado.preferir({
        avisos: { ...estado.preferencias.avisos, activos: encendida },
      });
    } catch (causa) {
      estado.fallar(causa);
    }
  }

  async function escribir(encendido: boolean) {
    abierto = encendido;
    if (!encendido && correo.encendido) {
      try {
        await correo.apagar();
        if (!correo.fallo) {
          estado.anunciar(textos.correo.apagado);
        }
      } catch (causa) {
        estado.fallar(causa);
      }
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
    {#if esAndroid || correo.disponible}
      <fieldset>
        <legend><h2>{t.avisos}</h2></legend>
        {#if esAndroid}
          <p class="explica">{t.avisosElegir}</p>
          <label class="marca-campo">
            <input
              type="checkbox"
              checked={estado.preferencias.avisos.activos}
              onchange={async ({ currentTarget }) => {
                await notificar(currentTarget.checked);
                currentTarget.checked = estado.preferencias.avisos.activos;
              }}
            />
            {t.avisosNotificacion}
          </label>
          {#if rechazado}
            <p class="nota" role="alert">
              <Icono nombre="alerta" />{textos.avisosTelefono.comoPermitir}
            </p>
          {/if}
          <a class="accion" href={enlaces.avisos}>{textos.avisosTelefono.configurar}</a>
        {/if}
        {#if correo.disponible}
          <label class="marca-campo">
            <input
              type="checkbox"
              checked={abierto || correo.encendido}
              onchange={({ currentTarget }) => escribir(currentTarget.checked)}
            />
            {t.avisosCorreo}
          </label>
          {#if correo.datos.fase === 'borrando'}
            <p class="nota" role="alert">
              <Icono nombre="alerta" />{textos.correo.porBorrar}
            </p>
          {:else if abierto || correo.encendido}
            <AvisosCorreo registrado={() => (abierto = false)} />
          {:else if correo.datos.fase !== 'apagado'}
            <p class="nota" role="status">
              <Icono nombre="alerta" />
              {correo.datos.fase === 'vencido'
                ? textos.correo.vencido
                : textos.correo.perdido}
            </p>
          {/if}
        {/if}
      </fieldset>
    {:else}
      <h2>{t.avisos}</h2>
    {/if}
    {#if !esAndroid}
      <p class="explica">{t.avisosAyuda}</p>
      <a class="accion" href={enlaces.calendario}>{textos.calendario.abrir}</a>
    {/if}
  </section>

  <section>
    <h2>{t.datos}</h2>
    <p class="explica">{correo.encendido ? t.datosAyudaCorreo : t.datosAyuda}</p>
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
    detalle={correo.encendido ? t.confirmarBorrarConCorreo : t.confirmarBorrarDetalle}
    confirmar={t.borrarTodo}
    accion={async () => {
      await estado.borrar();
      await correo.apagar();
      ir(enlaces.inicio);
    }}
    cerrar={() => (borrando = false)}
  />
{/if}

<style>
  h1 + .explica {
    margin-top: var(--espacio-2);
  }
  .campos {
    margin-top: var(--espacio-3);
  }
</style>

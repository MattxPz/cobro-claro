<script lang="ts">
  import { mensajeDe } from '../errores';
  import { estado } from '../estado.svelte';
  import { textoCiclo } from '../formatos';
  import { textos } from '../textos';
  import {
    mover_cobro,
    opciones_de_ajuste,
    type OpcionDeAjuste,
    type Suscripcion,
  } from '../wasm/motor_wasm';
  import Campo from './Campo.svelte';
  import Dialogo from './Dialogo.svelte';
  import Fechas from './Fechas.svelte';

  const { suscripcion, cerrar }: { suscripcion: Suscripcion; cerrar: () => void } =
    $props();
  const t = textos.detalle;
  let real = $state('');
  let elegida = $state('0');
  let fallo = $state('');
  let ocupado = $state(false);

  const analisis = $derived.by(() => {
    if (real === '') {
      return { error: '' };
    }
    try {
      return { ajuste: opciones_de_ajuste(suscripcion, real, estado.hoy), error: '' };
    } catch (causa) {
      return { error: mensajeDe(causa) };
    }
  });

  function detalle({ como_siempre, ciclo }: OpcionDeAjuste): string {
    if (como_siempre) {
      return t.comoSiempre;
    }
    if (ciclo.tipo === 'mensual') {
      return textos.formulario.mismoDia;
    }
    return textoCiclo(ciclo).replace(/^./, (letra) => letra.toUpperCase());
  }

  async function guardar(evento: SubmitEvent) {
    evento.preventDefault();
    const { ajuste } = analisis;
    const opcion = ajuste?.opciones[Number(elegida)];
    if (ocupado || !ajuste || !opcion) {
      fallo = real === '' ? textos.errores.motor.fecha : '';
      return;
    }
    fallo = '';
    ocupado = true;
    try {
      await estado.ajustarCobro(
        mover_cobro(suscripcion, real, estado.hoy, opcion),
        ajuste.esperado,
        real,
      );
      cerrar();
      estado.anunciar(t.ajustado);
    } catch (causa) {
      fallo = mensajeDe(causa);
    } finally {
      ocupado = false;
    }
  }
</script>

<Dialogo titulo={t.otroDia} {cerrar}>
  <form class="campos" novalidate onsubmit={guardar}>
    <Campo
      id="dia-real"
      etiqueta={t.queDia}
      error={analisis.error || fallo}
      ayuda={analisis.ajuste
        ? t.enLugarDe(estado.formatos.diaYMes(analisis.ajuste.esperado))
        : undefined}
    >
      {#snippet children(atributos)}
        <input
          {...atributos}
          type="date"
          max={estado.hoy}
          bind:value={real}
          oninput={() => {
            elegida = '0';
            fallo = '';
          }}
        />
      {/snippet}
    </Campo>
    {#if analisis.ajuste}
      <Fechas
        nombre="siguientes"
        titulo={t.yElSiguiente}
        opciones={analisis.ajuste.opciones.map((opcion, indice) => ({
          valor: String(indice),
          fechas: opcion.siguientes,
          detalle: detalle(opcion),
        }))}
        bind:valor={elegida}
      />
    {/if}
    <div class="acciones">
      <button class="boton" type="submit" disabled={ocupado}>
        {textos.comun.guardar}
      </button>
      <button class="accion" type="button" onclick={cerrar}>
        {textos.comun.cancelar}
      </button>
    </div>
  </form>
</Dialogo>

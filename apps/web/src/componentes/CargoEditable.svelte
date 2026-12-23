<script lang="ts">
  import { estado } from '../estado.svelte';
  import { mensajeDe } from '../errores';
  import type { CargoDePais } from '../paises';
  import { COMISION_TARJETA } from '../paises';
  import { textos } from '../textos';
  import { leer_decimal } from '../wasm/motor_wasm';
  import Campo from './Campo.svelte';

  const {
    cargo,
  }: { cargo: Pick<CargoDePais, 'id' | 'nombre' | 'porcentaje'> & Partial<CargoDePais> } =
    $props();
  const t = textos.ajustes;
  const edicion = $derived(estado.ediciones[cargo.id]);
  const vigente = $derived(edicion?.porcentaje ?? cargo.porcentaje);
  const activo = $derived(edicion?.activo ?? !cargo.opcional);
  const propio = $derived(edicion?.porcentaje !== undefined);
  let error = $state('');
  const ayuda = $derived(
    cargo.id === COMISION_TARJETA
      ? t.comisionAyuda
      : propio
        ? t.tuyo
        : cargo.estado === 'sin_verificar'
          ? t.sinVerificar
          : t.verificado(estado.formatos.fecha(cargo.fecha_verificacion ?? estado.hoy)),
  );

  async function cambiar(evento: Event & { currentTarget: HTMLInputElement }) {
    error = '';
    const texto = evento.currentTarget.value;
    let porcentaje = '';
    try {
      porcentaje = leer_decimal(texto, estado.formatos.separador);
    } catch {
      error = t.porcentajeInvalido;
      return;
    }
    if (!/^\d{1,4}(\.\d{1,6})?$/.test(porcentaje)) {
      error = t.porcentajeInvalido;
      return;
    }
    try {
      await estado.editarCargo(cargo.id, { porcentaje });
      estado.anunciar(textos.avisos.guardado);
    } catch (causa) {
      error = mensajeDe(causa);
    }
  }
</script>

<div class="cargo">
  {#if cargo.opcional}
    <label class="marca-campo">
      <input
        type="checkbox"
        checked={activo}
        onchange={(evento) =>
          estado
            .editarCargo(cargo.id, { activo: evento.currentTarget.checked })
            .catch((causa: unknown) => (error = mensajeDe(causa)))}
      />
      {t.aplicar(cargo.nombre)}
    </label>
  {/if}
  {#if activo}
    <Campo id="cargo-{cargo.id}" etiqueta={t.porcentajeDe(cargo.nombre)} {error} {ayuda}>
      {#snippet children(atributos)}
        <input
          {...atributos}
          type="text"
          inputmode="decimal"
          maxlength="8"
          autocomplete="off"
          value={vigente ? estado.formatos.decimalEditable(vigente) : ''}
          onchange={cambiar}
        />
      {/snippet}
    </Campo>
    {#if cargo.fuentes?.[0]}
      <a class="accion" href={cargo.fuentes[0]} target="_blank" rel="noopener noreferrer">
        {t.fuente}<span class="oculto">
          {textos.compartidas.de(cargo.nombre)}
          {textos.comun.abreOtraPestana}
        </span>
      </a>
    {/if}
  {/if}
</div>

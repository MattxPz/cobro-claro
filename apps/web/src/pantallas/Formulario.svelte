<script lang="ts">
  import { tick } from 'svelte';
  import Campo from '../componentes/Campo.svelte';
  import Dialogo from '../componentes/Dialogo.svelte';
  import Fechas from '../componentes/Fechas.svelte';
  import Icono from '../componentes/Icono.svelte';
  import { esEnlaceSeguro } from '../datos/formato';
  import type { Registro } from '../datos/tipos';
  import { mensajeDe } from '../errores';
  import { estado } from '../estado.svelte';
  import { cicloDe, enumerar, textoCategoria, textoCiclo } from '../formatos';
  import { nuevoId } from '../identificador';
  import { enlaces, irSiSigueEn } from '../ruta.svelte';
  import { categoriaDe, categorias, sueleSerPrepago, sugerir } from '../servicios';
  import { textos } from '../textos';
  import {
    cambiar_ritmo,
    corregir_precio,
    corregir_primer_cobro,
    deducir_ciclos,
    fechas_al_reanudar,
    leer_monto,
    monedas,
    pausar,
    precio_actual,
    proximo_cobro,
    reanudar,
    registrar_cambio_de_precio,
    siguientes_con_ciclo,
    siguientes_fechas,
    ultimo_cobro,
    type CambioDeFecha,
    type Ciclo,
    type Moneda,
    type PrecioVigente,
    type Suscripcion,
  } from '../wasm/motor_wasm';

  const { registro }: { registro?: Registro } = $props();
  const t = textos.formulario;
  const origen = location.hash;
  const inicial = (() => registro)();
  const previa = inicial?.suscripcion;
  const vigente = previa && precio_actual(previa, estado.hoy);
  const primera = !previa && estado.datos.registros.length === 0;
  const cicloPrevio = previa && cicloDe(previa);
  const ultimo = previa && ultimo_cobro(previa, estado.hoy)?.fecha;
  const TREINTA: Ciclo = { tipo: 'cada_n_dias', dias: 30 };
  const eraTreinta = cicloPrevio?.tipo === 'cada_n_dias' && cicloPrevio.dias === 30;

  let nombre = $state(previa?.nombre ?? '');
  let precio = $state(
    vigente ? estado.formatos.editable(vigente.monto, vigente.moneda) : '',
  );
  let moneda = $state<Moneda>(vigente?.moneda ?? estado.preferencias.moneda);
  let ciclo = $state<Ciclo['tipo']>(
    eraTreinta ? 'mensual' : (cicloPrevio?.tipo ?? 'mensual'),
  );
  let cantidad = $state(
    cicloPrevio?.tipo === 'cada_n_dias'
      ? String(cicloPrevio.dias)
      : cicloPrevio?.tipo === 'cada_n_meses'
        ? String(cicloPrevio.meses)
        : '3',
  );
  let fecha = $state(previa?.primer_cobro ?? estado.hoy);
  let ritmo = $state(eraTreinta ? 'treinta' : 'mismo_dia');
  let siguiente = $state('');
  let deducido = $state('0');
  const base = $derived(ultimo && fecha === previa?.primer_cobro ? ultimo : fecha);
  const deducidos: Ciclo[] = $derived.by(() => {
    try {
      return base && siguiente ? deducir_ciclos(base, siguiente) : [];
    } catch {
      return [];
    }
  });
  const elegido = $derived(deducidos[Number(deducido)] ?? deducidos[0]);
  const siguientesCon = (posible: Ciclo) =>
    previa && fecha === previa.primer_cobro && ultimo
      ? siguientes_con_ciclo(previa, posible, estado.hoy, 2)
      : siguientes_fechas(base, posible, 2);
  const opcionesRitmo = $derived.by(() => {
    try {
      return [
        {
          valor: 'mismo_dia',
          fechas: siguientesCon({ tipo: 'mensual' }),
          detalle: t.mismoDia,
        },
        {
          valor: 'treinta',
          fechas: siguientesCon(TREINTA),
          detalle: t.cada30,
        },
        { valor: 'otra', fechas: [], detalle: t.otraFecha },
      ];
    } catch {
      return [];
    }
  });
  let prueba = $state(previa?.empezo_como_prueba ?? false);
  let incluyeElegido = $state<boolean | undefined>(inicial?.incluye_impuestos);
  const incluye = $derived(incluyeElegido ?? moneda === estado.preferencias.moneda);
  let categoriaElegida = $state<string | undefined>(previa?.categoria);
  const categoria = $derived(categoriaElegida ?? categoriaDe(nombre) ?? 'otros');
  let enlace = $state(previa?.enlace_cancelacion ?? '');
  let situacion = $state(previa?.estado ?? 'activa');
  let vuelta = $state('igual');
  let fechaVuelta = $state('');
  const reactiva = $derived(
    previa !== undefined && previa.estado !== 'activa' && situacion === 'activa',
  );
  const opcionesVuelta = $derived.by(() => {
    const leido = reactiva ? leerCiclo() : null;
    if (!previa || !leido) {
      return [];
    }
    try {
      const { suscripcion } = conCalendario(previa.id, leido);
      return [
        {
          valor: 'igual',
          fechas: fechas_al_reanudar(suscripcion, estado.hoy),
          detalle: t.vueltaIgual,
        },
        { valor: 'otra', fechas: [], detalle: t.vueltaOtra },
      ];
    } catch {
      return [];
    }
  });

  let errores = $state<Partial<Record<string, string>>>({});
  let general = $state('');
  let ocupado = $state(false);
  let avanzado = $state(false);
  let formulario: HTMLFormElement;

  let abiertas = $state(false);
  let activa = $state(-1);
  const sugerencias = $derived(abiertas ? sugerir(nombre) : []);

  let pregunta = $state.raw<{
    base: Suscripcion;
    movidas: CambioDeFecha[];
    monto: bigint;
  } | null>(null);
  let tipoCambio = $state<'correccion' | 'cambio'>('correccion');
  let desde = $state(estado.hoy);
  let errorCambio = $state('');

  const equivale = $derived.by(() => {
    if (!/[.,]/.test(precio)) {
      return undefined;
    }
    try {
      const monto = leer_monto(precio, moneda, estado.formatos.separador);
      return t.equivale(estado.formatos.dinero(monto, moneda));
    } catch {
      return undefined;
    }
  });

  function elegir(indice: number) {
    const elegida = sugerencias[indice];
    if (elegida) {
      nombre = elegida.nombre;
      abiertas = false;
      activa = -1;
    }
  }

  function teclas(evento: KeyboardEvent) {
    if (sugerencias.length === 0) {
      return;
    }
    if (evento.key === 'ArrowDown' || evento.key === 'ArrowUp') {
      evento.preventDefault();
      const paso = evento.key === 'ArrowDown' ? 1 : -1;
      activa = (activa + paso + sugerencias.length) % sugerencias.length;
    } else if (evento.key === 'Enter' && activa >= 0) {
      evento.preventDefault();
      elegir(activa);
    } else if (evento.key === 'Escape') {
      abiertas = false;
      activa = -1;
    }
  }

  function leerCiclo(): Ciclo | null {
    if (ciclo === 'mensual') {
      if (ritmo === 'otra') {
        return elegido ?? null;
      }
      return ritmo === 'treinta' ? TREINTA : { tipo: 'mensual' };
    }
    if (ciclo !== 'cada_n_dias' && ciclo !== 'cada_n_meses') {
      return { tipo: ciclo };
    }
    if (!/^[1-9]\d{0,3}$/.test(cantidad.trim())) {
      return null;
    }
    const numero = Number(cantidad);
    return ciclo === 'cada_n_dias'
      ? { tipo: ciclo, dias: numero }
      : { tipo: ciclo, meses: numero };
  }

  function conCalendario(
    id: string,
    nuevo: Ciclo,
  ): { suscripcion: Suscripcion; movidas: CambioDeFecha[] } {
    const actual = estado.registro(id)?.suscripcion ?? (previa as Suscripcion);
    if (fecha !== actual.primer_cobro) {
      const divididos = estado.datos.compartidos
        .filter(({ suscripcion_id }) => suscripcion_id === id)
        .map((cobro) => cobro.fecha);
      const { suscripcion, fechas } = corregir_primer_cobro(
        actual,
        fecha,
        nuevo,
        divididos,
      );
      return { suscripcion, movidas: fechas };
    }
    return {
      suscripcion:
        JSON.stringify(nuevo) === JSON.stringify(cicloDe(actual))
          ? actual
          : cambiar_ritmo(actual, nuevo, estado.hoy),
      movidas: [],
    };
  }

  function conEstado(suscripcion: Suscripcion): Suscripcion {
    if (suscripcion.estado === situacion) {
      return suscripcion;
    }
    return situacion === 'activa'
      ? reanudar(suscripcion, vuelta === 'otra' ? fechaVuelta : undefined, estado.hoy)
      : pausar(suscripcion, situacion, estado.hoy);
  }

  async function mostrarErrores() {
    if (errores['enlace'] || errores['vuelta']) {
      avanzado = true;
    }
    await tick();
    formulario.querySelector<HTMLElement>('[aria-invalid=true]')?.focus();
  }

  async function guardar(suscripcion: Suscripcion, movidas: CambioDeFecha[] = []) {
    ocupado = true;
    try {
      await estado.guardarRegistro({ suscripcion, incluye_impuestos: incluye }, movidas);
      pregunta = null;
      estado.anunciar(textos.avisos.guardado);
      irSiSigueEn(origen, previa ? enlaces.detalle(suscripcion.id) : enlaces.inicio);
    } finally {
      ocupado = false;
    }
  }

  async function enviar(evento: SubmitEvent) {
    evento.preventDefault();
    if (ocupado) {
      return;
    }
    general = '';
    const hallados: typeof errores = {};
    let monto = 0n;
    if (nombre.trim() === '') {
      hallados['nombre'] = t.faltaNombre;
    }
    try {
      monto = leer_monto(precio, moneda, estado.formatos.separador);
    } catch (causa) {
      const tipo = (causa as { tipo?: string }).tipo;
      hallados['precio'] = tipo === 'decimal_invalido' ? t.faltaPrecio : mensajeDe(causa);
    }
    const leido = leerCiclo();
    if (!leido) {
      if (ciclo === 'mensual') {
        hallados['siguiente'] = t.faltaSiguiente;
      } else {
        hallados['cantidad'] = textos.errores.motor.ciclo;
      }
    }
    if (!fecha) {
      hallados['fecha'] = t.faltaFecha;
    }
    if (enlace.trim() !== '' && !esEnlaceSeguro(enlace.trim())) {
      hallados['enlace'] = t.enlaceInvalido;
    }
    if (reactiva && vuelta === 'otra' && !fechaVuelta) {
      hallados['vuelta'] = t.faltaVuelta;
    }
    errores = hallados;
    if (Object.keys(hallados).length > 0 || !leido) {
      await mostrarErrores();
      return;
    }
    const comunes = {
      nombre: nombre.trim(),
      categoria,
      empezo_como_prueba: prueba,
    };
    try {
      if (!previa) {
        const nueva: Suscripcion = {
          ...comunes,
          estado: 'activa',
          ciclo: leido,
          id: nuevoId(),
          primer_cobro: fecha,
          precios: [{ desde: fecha < estado.hoy ? fecha : estado.hoy, monto, moneda }],
          ...(enlace.trim() ? { enlace_cancelacion: enlace.trim() } : {}),
        };
        proximo_cobro(nueva, estado.hoy);
        await guardar(nueva);
        return;
      }
      const { suscripcion, movidas } = conCalendario(previa.id, leido);
      const base = conEstado({ ...suscripcion, ...comunes });
      if (enlace.trim()) {
        base.enlace_cancelacion = enlace.trim();
      } else {
        delete base.enlace_cancelacion;
      }
      proximo_cobro(base, estado.hoy);
      if (vigente && (vigente.monto !== monto || vigente.moneda !== moneda)) {
        errorCambio = '';
        pregunta = { base, movidas, monto };
        return;
      }
      await guardar(base, movidas);
    } catch (causa) {
      general = mensajeDe(causa);
    }
  }

  async function resolver(evento: SubmitEvent) {
    evento.preventDefault();
    if (!pregunta || ocupado) {
      return;
    }
    const { base, movidas, monto } = pregunta;
    errorCambio = '';
    try {
      const actual = precio_actual(base, estado.hoy);
      const nuevo: PrecioVigente = {
        desde: tipoCambio === 'correccion' ? actual.desde : desde,
        monto,
        moneda,
      };
      await guardar(
        tipoCambio === 'correccion'
          ? corregir_precio(base, nuevo)
          : registrar_cambio_de_precio(base, nuevo),
        movidas,
      );
    } catch (causa) {
      errorCambio = mensajeDe(causa);
    }
  }
</script>

<div class="pantalla">
  <h1 tabindex="-1">
    {previa ? t.editar(previa.nombre) : primera ? textos.primerUso.primera : t.agregar}
  </h1>
  <form class="campos" novalidate bind:this={formulario} onsubmit={enviar}>
    <Campo id="nombre" etiqueta={t.nombre} error={errores['nombre']}>
      {#snippet children(atributos)}
        <div class="combo">
          <input
            {...atributos}
            type="text"
            maxlength="80"
            autocomplete="off"
            role="combobox"
            aria-autocomplete="list"
            aria-expanded={sugerencias.length > 0}
            aria-controls="sugerencias"
            aria-activedescendant={activa >= 0 && sugerencias[activa]
              ? `sugerencia-${activa}`
              : undefined}
            bind:value={nombre}
            oninput={() => {
              abiertas = true;
              activa = -1;
            }}
            onkeydown={teclas}
            onblur={() => (abiertas = false)}
          />
          <ul id="sugerencias" role="listbox" aria-label={t.sugerencias}>
            {#each sugerencias as sugerencia, indice (sugerencia.nombre)}
              <li
                id="sugerencia-{indice}"
                role="option"
                aria-selected={indice === activa}
                onpointermove={() => (activa = indice)}
                onpointerdown={(evento) => evento.preventDefault()}
                onclick={() => elegir(indice)}
                onkeydown={undefined}
              >
                <span class="nombre">{sugerencia.nombre}</span>
                <span class="sub">{textoCategoria(sugerencia.categoria)}</span>
              </li>
            {/each}
          </ul>
        </div>
      {/snippet}
    </Campo>
    <div class="pareja">
      <Campo id="precio" etiqueta={t.precio} error={errores['precio']} ayuda={equivale}>
        {#snippet children(atributos)}
          <input
            {...atributos}
            type="text"
            inputmode="decimal"
            autocomplete="off"
            maxlength="24"
            bind:value={precio}
          />
        {/snippet}
      </Campo>
      <Campo id="moneda" etiqueta={t.moneda}>
        {#snippet children(atributos)}
          <select {...atributos} bind:value={moneda}>
            {#each monedas() as { codigo } (codigo)}<option>{codigo}</option>{/each}
          </select>
        {/snippet}
      </Campo>
    </div>
    <label class="marca-campo">
      <input
        type="checkbox"
        checked={incluye}
        onchange={(evento) => (incluyeElegido = evento.currentTarget.checked)}
      />
      {t.incluye}
    </label>
    <div class={{ pareja: ciclo.startsWith('cada_') }}>
      <Campo id="ciclo" etiqueta={t.ciclo}>
        {#snippet children(atributos)}
          <select {...atributos} bind:value={ciclo}>
            {#each Object.entries(t.opcionesCiclo) as [valor, texto] (valor)}
              <option value={valor}>{texto}</option>
            {/each}
          </select>
        {/snippet}
      </Campo>
      {#if ciclo === 'cada_n_dias' || ciclo === 'cada_n_meses'}
        <Campo
          id="cantidad"
          etiqueta={ciclo === 'cada_n_dias' ? t.cuantosDias : t.cuantosMeses}
          error={errores['cantidad']}
        >
          {#snippet children(atributos)}
            <input
              {...atributos}
              type="text"
              inputmode="numeric"
              maxlength="4"
              bind:value={cantidad}
            />
          {/snippet}
        </Campo>
      {/if}
    </div>
    <Campo
      id="fecha"
      etiqueta={t.fecha}
      error={errores['fecha']}
      ayuda={prueba ? t.pruebaAyuda : t.fechaAyuda}
    >
      {#snippet children(atributos)}
        <input {...atributos} type="date" bind:value={fecha} />
      {/snippet}
    </Campo>
    {#if ciclo === 'mensual' && opcionesRitmo.length > 0}
      <div class="ritmo">
        <Fechas
          nombre="ritmo"
          titulo={base === fecha
            ? t.siguiente
            : t.siguienteTras(estado.formatos.diaYMes(base))}
          opciones={opcionesRitmo}
          bind:valor={ritmo}
        />
        {#if ritmo === 'otra'}
          <Campo id="siguiente" etiqueta={t.otraFechaCampo} error={errores['siguiente']}>
            {#snippet children(atributos)}
              <input {...atributos} type="date" bind:value={siguiente} />
            {/snippet}
          </Campo>
          {#if deducidos.length > 1}
            <Fechas
              nombre="deducido"
              titulo={textos.detalle.yElSiguiente}
              opciones={deducidos.map((posible, indice) => ({
                valor: String(indice),
                fechas: siguientes_fechas(siguiente, posible, 2),
                detalle: posible.tipo === 'mensual' ? t.mismoDia : textoCiclo(posible),
              }))}
              bind:valor={deducido}
            />
          {:else if elegido}
            <p class="sub" role="status">
              {t.entendido(
                textoCiclo(elegido),
                enumerar(
                  siguientes_fechas(siguiente, elegido, 2).map(estado.formatos.diaYMes),
                ),
              )}
            </p>
          {/if}
        {:else if sueleSerPrepago(nombre)}
          <p class="sub">{t.notaPrepago}</p>
        {/if}
      </div>
    {/if}
    <label class="marca-campo">
      <input type="checkbox" bind:checked={prueba} />
      {t.prueba}
    </label>
    <details bind:open={avanzado}>
      <summary class="desplegar">
        {t.avanzado}<Icono nombre="abre" clase="gira" />
      </summary>
      <div class="campos">
        <Campo id="categoria" etiqueta={t.categoria}>
          {#snippet children(atributos)}
            <select
              {...atributos}
              value={categoria}
              onchange={(evento) => (categoriaElegida = evento.currentTarget.value)}
            >
              {#each new Set([...categorias, categoria]) as opcion (opcion)}
                <option value={opcion}>{textoCategoria(opcion)}</option>
              {/each}
            </select>
          {/snippet}
        </Campo>
        <Campo
          id="enlace"
          etiqueta={t.enlace}
          error={errores['enlace']}
          ayuda={t.enlaceAyuda}
        >
          {#snippet children(atributos)}
            <input
              {...atributos}
              type="url"
              inputmode="url"
              autocomplete="off"
              placeholder="https://"
              bind:value={enlace}
            />
          {/snippet}
        </Campo>
        {#if previa}
          <Campo id="estado" etiqueta={t.estado}>
            {#snippet children(atributos)}
              <select {...atributos} bind:value={situacion}>
                {#each Object.entries(textos.estados) as [valor, texto] (valor)}
                  <option value={valor}>{texto}</option>
                {/each}
              </select>
            {/snippet}
          </Campo>
          {#if opcionesVuelta.length > 0}
            <div class="ritmo">
              <Fechas
                nombre="vuelta"
                titulo={t.vuelta}
                opciones={opcionesVuelta}
                bind:valor={vuelta}
              />
              {#if vuelta === 'otra'}
                <Campo
                  id="vuelta"
                  etiqueta={t.vueltaFecha}
                  error={errores['vuelta']}
                  ayuda={t.vueltaAyuda}
                >
                  {#snippet children(atributos)}
                    <input {...atributos} type="date" bind:value={fechaVuelta} />
                  {/snippet}
                </Campo>
              {/if}
              <p class="sub">{t.vueltaPausa}</p>
            </div>
          {/if}
        {/if}
      </div>
    </details>
    {#if general}<p class="nota" role="alert"><Icono nombre="alerta" />{general}</p>{/if}
    <div class="acciones">
      <button class="boton" type="submit" disabled={ocupado}>
        {ocupado ? textos.comun.guardando : textos.comun.guardar}
      </button>
      <a class="accion" href={previa ? enlaces.detalle(previa.id) : enlaces.inicio}>
        {primera ? textos.primerUso.ahoraNo : textos.comun.cancelar}
      </a>
    </div>
  </form>
</div>

{#if pregunta && vigente}
  <Dialogo titulo={t.cambio} cerrar={() => (pregunta = null)}>
    <p>
      {t.cambioDetalle(
        estado.formatos.dinero(vigente.monto, vigente.moneda),
        estado.formatos.dinero(pregunta.monto, moneda),
      )}
    </p>
    <form class="campos" novalidate onsubmit={resolver}>
      <div class="opciones">
        <label class="opcion">
          <input type="radio" name="cambio" value="correccion" bind:group={tipoCambio} />
          <span>
            <b>{t.correccion}</b><span class="sub bloque">{t.correccionAyuda}</span>
          </span>
        </label>
        <label class="opcion">
          <input type="radio" name="cambio" value="cambio" bind:group={tipoCambio} />
          <span>
            <b>{t.cambioReal}</b><span class="sub bloque">{t.cambioRealAyuda}</span>
          </span>
        </label>
      </div>
      {#if tipoCambio === 'cambio'}
        <Campo id="desde" etiqueta={t.desde}>
          {#snippet children(atributos)}
            <input {...atributos} type="date" bind:value={desde} />
          {/snippet}
        </Campo>
      {/if}
      {#if errorCambio}
        <p class="nota" role="alert"><Icono nombre="alerta" />{errorCambio}</p>
      {/if}
      <div class="acciones">
        <button class="boton" type="submit" disabled={ocupado}>
          {textos.comun.guardar}
        </button>
        <button class="accion" type="button" onclick={() => (pregunta = null)}>
          {textos.comun.cancelar}
        </button>
      </div>
    </form>
  </Dialogo>
{/if}

<style>
  .ritmo {
    display: grid;
    gap: var(--espacio-3);
  }
  .combo {
    position: relative;
  }
  [role='listbox'] {
    position: absolute;
    z-index: 1;
    inset: 100% 0 auto;
    background: var(--color-fondo);
    border: 1px solid var(--color-suave);
    border-top: 0;
  }
  [role='listbox']:empty {
    display: none;
  }
  [role='option'] {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: var(--espacio-4);
    min-height: var(--alto-tactil);
    padding: var(--espacio-1) var(--espacio-3);
    cursor: pointer;
  }
  [role='option'][aria-selected='true'] {
    background: var(--color-tinta);
    color: var(--color-fondo);
  }
  [role='option'][aria-selected='true'] .sub {
    color: inherit;
  }
  .opcion {
    display: flex;
    gap: var(--espacio-3);
    padding: var(--espacio-2) 0;
    min-height: var(--alto-tactil);
    cursor: pointer;
  }
  .bloque {
    display: block;
  }
</style>

import { conservar, crearAlmacenIndexedDb } from './datos/indexeddb';
import { ErrorCopia, interpretar, VERSION } from './datos/formato';
import {
  avisosIniciales,
  datosVacios,
  type Almacen,
  type Datos,
  type Preferencias,
  type Registro,
} from './datos/tipos';
import { ErrorGuardado, mensajeDe } from './errores';
import { crearFormatos } from './formatos';
import { cargosDe, paises, type EdicionCargo, type Pais } from './paises';
import { crearServicioTasas, fechaLocal } from './tasas/servicio';
import { comoTasa, type ResultadoTasa } from './tasas/tipos';
import {
  dividir_pendientes,
  poner_al_dia,
  type CambioDeFecha,
  type CobroSinDividir,
  type Contexto,
  type Moneda,
  type Suscripcion,
  type SuscripcionConCargos,
  type Tasa,
} from './wasm/motor_wasm';

const CERROJO = 'cobro-claro';
const REVISION_DEL_DIA = 30_000;

type Fase = 'cargando' | 'listo' | 'error';

function paisProbable(): Pais {
  const regiones = navigator.languages.map((idioma) =>
    idioma.split('-')[1]?.toUpperCase(),
  );
  const hallado = paises.find(({ codigo }) => regiones.includes(codigo));
  return hallado ?? (paises.find(({ codigo }) => codigo === 'MX') as Pais);
}

export class Estado {
  fase = $state<Fase>('cargando');
  motivo = $state<'abrir' | 'danados' | 'version_nueva'>('abrir');
  datos = $state.raw<Datos>(datosVacios());
  tasas = $state.raw<Partial<Record<Moneda, ResultadoTasa>>>({});
  consultando = $state(false);
  conectado = $state(navigator.onLine);
  hoy = $state(fechaLocal(new Date()));
  anuncio = $state('');
  fallo = $state('');
  sinDividir = $state.raw<CobroSinDividir[]>([]);

  preferencias: Preferencias = $derived(
    this.datos.preferencias ?? {
      pais: paisProbable().codigo,
      moneda: paisProbable().moneda,
      confirmado: false,
      tema: 'sistema',
      avisos: avisosIniciales(),
      ediciones: {},
    },
  );
  pais: Pais = $derived(
    paises.find(({ codigo }) => codigo === this.preferencias.pais) ?? paisProbable(),
  );
  formatos = $derived(crearFormatos(this.pais, this.preferencias.moneda));
  ediciones: Partial<Record<string, EdicionCargo>> = $derived(
    this.preferencias.ediciones[this.pais.codigo] ?? {},
  );
  cargos = $derived(
    cargosDe(this.pais, this.ediciones).filter(
      ({ porcentaje }) => porcentaje !== undefined,
    ),
  );
  sinVerificar = $derived(
    this.pais.cargos.filter(
      ({ id, estado }) => estado === 'sin_verificar' && !this.ediciones[id]?.porcentaje,
    ),
  );
  monedasConTasa: Moneda[] = $derived.by(() => {
    const propia = this.preferencias.moneda;
    const ajenas = this.datos.registros.flatMap(({ suscripcion }) =>
      suscripcion.precios
        .map(({ moneda }) => moneda)
        .filter((moneda) => moneda !== propia),
    );
    const todas = new Set<Moneda>(ajenas.length > 0 ? [propia, ...ajenas] : []);
    todas.delete('USD');
    return [...todas];
  });
  monedasSinTasa = $derived(
    this.monedasConTasa.filter((moneda) => this.tasas[moneda]?.estado !== 'disponible'),
  );
  contexto: Contexto = $derived({
    hoy: this.hoy,
    moneda: this.preferencias.moneda,
    tasas: this.monedasConTasa.flatMap((moneda) => this.tasaPara(moneda)),
    cargos: this.cargos,
  });
  conCargos: SuscripcionConCargos[] = $derived(
    this.datos.registros.map((registro) => this.sumarCargos(registro)),
  );

  #almacen: Almacen;
  #cola: Promise<unknown> = Promise.resolve();
  #textoTasas: string | null = null;
  #canal =
    typeof BroadcastChannel === 'undefined' ? null : new BroadcastChannel('cobro-claro');
  #consulta = 0;
  #reloj: ReturnType<typeof setTimeout> | undefined;
  #servicio = crearServicioTasas({
    deposito: {
      getItem: () => this.#textoTasas,
      setItem: (_clave, valor) => {
        this.#textoTasas = valor;
        this.aplicar((datos) => ({ ...datos, tasas: valor })).catch((error: unknown) =>
          this.fallar(error),
        );
      },
    },
  });

  constructor(almacen: Almacen = crearAlmacenIndexedDb()) {
    this.#almacen = almacen;
    window.addEventListener('online', () => {
      this.conectado = true;
      void this.actualizar();
    });
    window.addEventListener('offline', () => (this.conectado = false));
    document.addEventListener('visibilitychange', () => this.#revisarDia());
    setInterval(() => this.#revisarDia(), REVISION_DEL_DIA);
    this.#canal?.addEventListener('message', () => void this.cargar());
  }

  #revisarDia(): void {
    const hoy = fechaLocal(new Date());
    if (
      document.visibilityState === 'visible' &&
      this.fase === 'listo' &&
      hoy !== this.hoy
    ) {
      this.hoy = hoy;
      void this.actualizar();
    }
  }

  #enTurno<T>(tarea: () => Promise<T>): Promise<T> {
    const turno = this.#cola.then(() =>
      navigator.locks ? (navigator.locks.request(CERROJO, tarea) as Promise<T>) : tarea(),
    );
    this.#cola = turno.catch(() => undefined);
    return turno;
  }

  async #leer(): Promise<Datos> {
    const guardado = await this.#almacen.leer();
    return guardado ? interpretar(guardado) : datosVacios();
  }

  async #escribir(datos: Datos): Promise<void> {
    try {
      await this.#almacen.guardar({ version: VERSION, datos });
    } catch (error) {
      throw new ErrorGuardado('guardar', { cause: error });
    }
    this.datos = datos;
    this.#canal?.postMessage(null);
  }

  tasaPara(moneda: Moneda): Tasa[] {
    const resultado = this.tasas[moneda];
    if (resultado?.estado !== 'disponible') {
      return [];
    }
    const conocidos = new Set(this.cargos.map(({ id }) => id));
    const sirve = (opcion: typeof resultado.elegida) =>
      moneda !== this.preferencias.moneda ||
      opcion.cargos_incluidos.every(({ cargo_id }) => conocidos.has(cargo_id));
    const elegida = [resultado.elegida, ...resultado.opciones].find(sirve);
    return elegida ? [comoTasa(elegida)] : [];
  }

  sumarCargos({ suscripcion, incluye_impuestos }: Registro): SuscripcionConCargos {
    return {
      suscripcion,
      cargos_incluidos_en_precio: incluye_impuestos
        ? this.cargos.filter(({ clase }) => clase === 'impuesto').map(({ id }) => id)
        : [],
    };
  }

  registro(id: string): Registro | undefined {
    return this.datos.registros.find(({ suscripcion }) => suscripcion.id === id);
  }

  async cargar(): Promise<void> {
    if (this.fase !== 'listo') {
      this.fase = 'cargando';
    }
    try {
      await this.#enTurno(async () => {
        this.datos = await this.#leer();
        this.#textoTasas = this.datos.tasas;
      });
      this.fase = 'listo';
    } catch (error) {
      console.error(error);
      this.motivo = !(error instanceof ErrorCopia)
        ? 'abrir'
        : error.motivo === 'version_nueva'
          ? 'version_nueva'
          : 'danados';
      this.fase = 'error';
      return;
    }
    await this.actualizar();
  }

  aplicar(cambio: (datos: Datos) => Datos): Promise<void> {
    return this.#enTurno(async () => {
      const actuales = await this.#leer().catch((error: unknown) => {
        void this.cargar();
        throw new ErrorGuardado('leer', { cause: error });
      });
      await this.#escribir(cambio(actuales));
    });
  }

  async actualizar(): Promise<void> {
    const consulta = ++this.#consulta;
    this.consultando = true;
    try {
      const resultados = await Promise.all(
        this.monedasConTasa.map(
          async (moneda) => [moneda, await this.#servicio.consultar(moneda)] as const,
        ),
      );
      if (consulta === this.#consulta) {
        this.tasas = Object.fromEntries(resultados);
      }
    } finally {
      if (consulta === this.#consulta) {
        this.consultando = false;
      }
    }
    if (consulta === this.#consulta) {
      await this.ponerAlDia().catch((error: unknown) => this.fallar(error));
    }
  }

  async ponerAlDia(): Promise<void> {
    const registros = this.datos.registros.map((registro) => ({
      ...registro,
      suscripcion: poner_al_dia(registro.suscripcion, this.contexto),
    }));
    const divisiones = registros.map((registro) =>
      dividir_pendientes(
        this.sumarCargos(registro),
        this.contexto,
        this.datos.compartidos
          .filter(({ suscripcion_id }) => suscripcion_id === registro.suscripcion.id)
          .map(({ fecha }) => fecha),
      ),
    );
    this.sinDividir = divisiones.flatMap(({ sin_dividir }) => sin_dividir);
    const divididos = divisiones.flatMap((division) => division.divididos);
    const cambiados = new Map(
      registros
        .filter(
          ({ suscripcion }, indice) =>
            suscripcion.tasas_de_cobros?.length !==
            this.datos.registros[indice]?.suscripcion.tasas_de_cobros?.length,
        )
        .map(({ suscripcion }) => [suscripcion.id, suscripcion.tasas_de_cobros]),
    );
    if (divididos.length === 0 && cambiados.size === 0) {
      return;
    }
    await this.aplicar((datos) => {
      const vivos = new Set(datos.registros.map(({ suscripcion }) => suscripcion.id));
      const yaEstan = new Set(
        datos.compartidos.map(
          ({ suscripcion_id, fecha }) => `${suscripcion_id}|${fecha}`,
        ),
      );
      return {
        ...datos,
        registros: datos.registros.map((registro) => {
          const tasas = cambiados.get(registro.suscripcion.id);
          return tasas
            ? {
                ...registro,
                suscripcion: { ...registro.suscripcion, tasas_de_cobros: tasas },
              }
            : registro;
        }),
        compartidos: [
          ...datos.compartidos,
          ...divididos.filter(
            ({ suscripcion_id, fecha }) =>
              vivos.has(suscripcion_id) && !yaEstan.has(`${suscripcion_id}|${fecha}`),
          ),
        ],
      };
    });
  }

  async guardarRegistro(
    registro: Registro,
    movidas: CambioDeFecha[] = [],
  ): Promise<void> {
    await this.aplicar((datos) => {
      const existe = datos.registros.some(
        ({ suscripcion }) => suscripcion.id === registro.suscripcion.id,
      );
      return {
        ...datos,
        registros: existe
          ? datos.registros.map((otro) =>
              otro.suscripcion.id === registro.suscripcion.id ? registro : otro,
            )
          : [...datos.registros, registro],
        compartidos: datos.compartidos.map((cobro) => {
          const cambio =
            cobro.suscripcion_id === registro.suscripcion.id
              ? movidas.find(({ antes }) => antes === cobro.fecha)
              : undefined;
          return cambio ? { ...cobro, fecha: cambio.despues } : cobro;
        }),
      };
    });
    void conservar();
    void this.actualizar();
  }

  guardarSuscripcion(suscripcion: Suscripcion): Promise<void> {
    const actual = this.registro(suscripcion.id);
    return this.guardarRegistro({
      incluye_impuestos: actual?.incluye_impuestos ?? false,
      suscripcion,
    });
  }

  ajustarCobro(suscripcion: Suscripcion, esperado: string, real: string): Promise<void> {
    const { id } = suscripcion;
    return this.aplicar((datos) => {
      const ocupada = datos.compartidos.some(
        ({ suscripcion_id, fecha }) => suscripcion_id === id && fecha === real,
      );
      return {
        ...datos,
        registros: datos.registros.map((registro) =>
          registro.suscripcion.id === id ? { ...registro, suscripcion } : registro,
        ),
        compartidos: datos.compartidos.map((cobro) =>
          cobro.suscripcion_id === id && cobro.fecha === esperado && !ocupada
            ? { ...cobro, fecha: real }
            : cobro,
        ),
      };
    }).then(() => void this.actualizar());
  }

  eliminar(id: string): Promise<void> {
    return this.aplicar((datos) => ({
      ...datos,
      registros: datos.registros.filter(({ suscripcion }) => suscripcion.id !== id),
      compartidos: datos.compartidos.filter(
        ({ suscripcion_id }) => suscripcion_id !== id,
      ),
    }));
  }

  async preferir(cambio: Partial<Preferencias>): Promise<void> {
    await this.aplicar((datos) => ({
      ...datos,
      preferencias: { ...this.preferencias, ...datos.preferencias, ...cambio },
    }));
    void this.actualizar();
  }

  editarCargo(id: string, edicion: EdicionCargo): Promise<void> {
    return this.preferir({
      ediciones: {
        ...this.preferencias.ediciones,
        [this.pais.codigo]: {
          ...this.ediciones,
          [id]: { ...this.ediciones[id], ...edicion },
        },
      },
    });
  }

  restaurarCargos(): Promise<void> {
    const ediciones = { ...this.preferencias.ediciones };
    delete ediciones[this.pais.codigo];
    return this.preferir({ ediciones });
  }

  elegirTasa(moneda: Moneda, opcion: string): Promise<void> {
    this.#servicio.elegir(moneda, opcion);
    return this.actualizar();
  }

  fijarTasa(moneda: Moneda, porDolar: string): Promise<void> {
    this.#servicio.fijarManual(moneda, porDolar);
    return this.actualizar();
  }

  quitarTasa(moneda: Moneda): Promise<void> {
    this.#servicio.quitarManual(moneda);
    return this.actualizar();
  }

  async reemplazar(datos: Datos): Promise<void> {
    await this.#enTurno(() => this.#escribir(datos));
    void conservar();
    this.#textoTasas = datos.tasas;
    this.tasas = {};
    this.fase = 'listo';
    void this.actualizar();
  }

  async borrar(): Promise<void> {
    await this.#enTurno(() => this.#almacen.borrar()).catch((error: unknown) => {
      throw new ErrorGuardado('borrar', { cause: error });
    });
    this.datos = datosVacios();
    this.#textoTasas = null;
    this.tasas = {};
    this.sinDividir = [];
    this.fase = 'listo';
    this.#canal?.postMessage(null);
  }

  anunciar(texto: string): void {
    this.fallo = '';
    this.anuncio = '';
    clearTimeout(this.#reloj);
    this.#reloj = setTimeout(() => {
      this.anuncio = texto;
      this.#reloj = setTimeout(() => (this.anuncio = ''), 6000);
    }, 50);
  }

  fallar(error: unknown): void {
    console.error(error);
    this.anuncio = '';
    this.fallo = mensajeDe(error);
  }
}

export const estado = new Estado();

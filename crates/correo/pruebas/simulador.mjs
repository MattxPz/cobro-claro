import { readdirSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { convertV4MiniflareOptions, Miniflare, Response } from 'miniflare';

const RAIZ = fileURLToPath(new URL('..', import.meta.url));
export const DIRECCION = 'https://correo.example';
export const ORIGEN = 'https://app.example';
export const HORA = 60 * 60 * 1000;
const INICIO = Date.now();

const responder = (estado, cuerpo) =>
  new Response(JSON.stringify(cuerpo), {
    status: estado,
    headers: { 'content-type': 'application/json' },
  });

export function crearProveedor() {
  const correos = [];
  const llaves = new Map();
  const fallas = [];
  const peticiones = [];
  let siempre;

  async function atender(peticion) {
    const { pathname, origin } = new URL(peticion.url);
    const cuerpo = await peticion.text();
    const llave = peticion.headers.get('idempotency-key');
    peticiones.push({ ruta: pathname, llave, cuerpo });
    if (
      origin !== 'https://api.resend.com' ||
      !peticion.headers.get('user-agent') ||
      peticion.headers.get('authorization') !== 'Bearer clave-falsa' ||
      !llave
    ) {
      return responder(403, { name: 'validation_error', message: 'cabeceras' });
    }
    const falla = fallas.shift() ?? siempre;
    const fallar = () =>
      responder(falla.estado, { name: falla.nombre ?? '', message: '' });
    if (falla && !falla.despuesDeAceptar) {
      return fallar();
    }
    const enLote = pathname === '/emails/batch';
    let previa = llaves.get(llave);
    if (previa && previa.cuerpo !== cuerpo) {
      return responder(409, { name: 'invalid_idempotent_request', message: '' });
    }
    if (!previa) {
      const mensajes = enLote ? JSON.parse(cuerpo) : [JSON.parse(cuerpo)];
      if (mensajes.some(({ to }) => to[0].startsWith('invalido'))) {
        return responder(422, { name: 'validation_error', message: 'to' });
      }
      correos.push(...mensajes);
      const datos = mensajes.map((_, indice) => ({ id: `${llaves.size}-${indice}` }));
      previa = { cuerpo, respuesta: enLote ? { data: datos } : datos[0] };
      llaves.set(llave, previa);
    }
    return falla ? fallar() : responder(200, previa.respuesta);
  }

  return {
    correos,
    fallas,
    peticiones,
    atender,
    fallarSiempre: (falla) => (siempre = falla),
  };
}

export async function crearServidor({
  variables = {},
  proveedor = crearProveedor(),
  rafaga = 1000,
  puerto,
  direccion = DIRECCION,
  origenes = ORIGEN,
} = {}) {
  const registros = [];
  const mf = new Miniflare(
    convertV4MiniflareOptions({
      ...(puerto === undefined ? {} : { port: puerto }),
      rootPath: RAIZ,
      modulesRoot: 'build',
      modules: [
        { type: 'ESModule', path: 'build/index.js' },
        { type: 'CompiledWasm', path: 'build/index_bg.wasm' },
      ],
      compatibilityDate: '2026-12-01',
      stripCfConnectingIp: false,
      d1Databases: { BASE: 'cobro-claro-correo' },
      ratelimits: {
        RAFAGA: { namespace_id: '7301', simple: { limit: rafaga, period: 60 } },
      },
      bindings: {
        DIRECCION_PUBLICA: direccion,
        REMITENTE: 'Cobro Claro <avisos@correo.example>',
        ORIGENES: origenes,
        LIMITE_DIARIO: '100',
        LIMITE_MENSUAL: '3000',
        SECRETO: 'secreto-de-prueba-de-32-caracteres',
        RESEND_API_KEY: 'clave-falsa',
        ...variables,
      },
      outboundService: proveedor.atender,
      handleStructuredLogs: ({ message }) => registros.push(message),
    }),
  );
  await mf.ready;
  const base = await mf.getD1Database('BASE');
  for (const archivo of readdirSync(`${RAIZ}migrations`).sort()) {
    const sql = readFileSync(`${RAIZ}migrations/${archivo}`, 'utf8');
    await base.batch(
      sql
        .split(';')
        .filter((orden) => orden.trim())
        .map((orden) => base.prepare(orden)),
    );
  }

  let siguiente = 0;
  async function pedir(metodo, ruta, opciones = {}) {
    const { cuerpo, clave, ip, origen = ORIGEN, cabeceras } = opciones;
    siguiente += 1;
    const respuesta = await mf.dispatchFetch(`${DIRECCION}${ruta}`, {
      method: metodo,
      redirect: 'manual',
      headers: {
        'cf-connecting-ip': ip ?? `10.0.${siguiente >> 8}.${siguiente & 255}`,
        ...(origen ? { origin: origen } : {}),
        ...(clave ? { authorization: `Bearer ${clave}` } : {}),
        ...cabeceras,
      },
      ...(cuerpo === undefined
        ? {}
        : { body: typeof cuerpo === 'string' ? cuerpo : JSON.stringify(cuerpo) }),
    });
    const texto = await respuesta.text();
    let datos;
    try {
      datos = JSON.parse(texto);
    } catch {
      datos = undefined;
    }
    return { estado: respuesta.status, texto, datos, cabeceras: respuesta.headers };
  }

  const filas = async (sql, ...valores) =>
    (
      await base
        .prepare(sql)
        .bind(...valores)
        .all()
    ).results;

  async function programar(momento) {
    const trabajador = await mf.getWorker();
    return trabajador.scheduled({
      scheduledTime: new Date(momento),
      cron: '*/15 * * * *',
    });
  }

  async function registrar(correo, avisos, zona = 'America/Bogota') {
    const antes = proveedor.correos.length;
    const { estado, datos } = await pedir('POST', '/registro', {
      cuerpo: { correo, zona, avisos },
    });
    if (estado !== 202) {
      throw new Error(`Registro rechazado con ${estado}`);
    }
    const mensaje = await hasta(() =>
      proveedor.correos.slice(antes).find(({ to }) => to[0] === correo),
    );
    return { clave: datos.clave, mensaje };
  }

  async function alta(correo, avisos, zona) {
    const { clave, mensaje } = await registrar(correo, avisos, zona);
    const { estado } = await pedir('POST', enlaceDe(mensaje, 'confirmar'));
    if (estado !== 200) {
      throw new Error(`Confirmación rechazada con ${estado}`);
    }
    return { clave, mensaje };
  }

  return {
    mf,
    base,
    proveedor,
    registros,
    pedir,
    filas,
    programar,
    registrar,
    alta,
    cerrar: () => mf.dispose(),
  };
}

export async function hasta(condicion, espera = 8000) {
  const limite = Date.now() + espera;
  for (;;) {
    const valor = await condicion();
    if (valor) {
      return valor;
    }
    if (Date.now() > limite) {
      throw new Error('La condición no se cumplió a tiempo');
    }
    await new Promise((resolver) => setTimeout(resolver, 25));
  }
}

export const dia = (desplazamiento = 0) =>
  new Date(INICIO + desplazamiento * 24 * HORA).toISOString().slice(0, 10);

export function enlaceDe(correo, ruta) {
  const patron = new RegExp(`https?://[^\\s]+/${ruta}\\?clave=[\\w-]{43}`);
  const enlace = correo.text.match(patron)?.[0];
  if (!enlace) {
    throw new Error(`El correo no tiene enlace de ${ruta}`);
  }
  const { pathname, search } = new URL(enlace);
  return pathname + search;
}

import { afterAll, beforeAll, beforeEach, expect, test } from 'vitest';
import { crearServidor, dia, enlaceDe, hasta, HORA } from './simulador.mjs';

const TABLAS = ['personas', 'avisos', 'bajas', 'envios'];
const PASADO_MANANA = dia(2);
const MANANA_LOCAL = `${PASADO_MANANA}T13:00:00Z`;
const aviso = (servicio, fecha = PASADO_MANANA) => ({ fecha, servicio });

let servidor;
beforeAll(async () => (servidor = await crearServidor()));
afterAll(() => servidor?.cerrar());
beforeEach(async () => {
  for (const tabla of ['personas', 'limites', 'consumo']) {
    await servidor.filas(`DELETE FROM ${tabla}`);
  }
  servidor.proveedor.correos.length = 0;
});

const contar = async () =>
  Object.fromEntries(
    await Promise.all(
      TABLAS.map(async (tabla) => {
        const [{ total }] = await servidor.filas(
          `SELECT COUNT(*) AS total FROM ${tabla}`,
        );
        return [tabla, total];
      }),
    ),
  );

test('no envía avisos hasta que se confirma con el botón', async () => {
  const { pedir, programar, proveedor } = servidor;
  const { clave, mensaje } = await servidor.registrar('ana@example.com', [
    aviso('Cine secreto'),
  ]);
  expect(JSON.stringify(mensaje)).not.toContain('Cine secreto');
  const enlace = enlaceDe(mensaje, 'confirmar');

  for (let vez = 0; vez < 3; vez += 1) {
    const abierta = await pedir('GET', enlace, { origen: null });
    expect(abierta.estado).toBe(200);
    expect(abierta.texto).toContain('<form method="post">');
  }
  expect((await pedir('GET', '/estado', { clave })).datos).toEqual({ confirmado: false });
  await servidor.filas('UPDATE personas SET creada = ?', Date.parse(MANANA_LOCAL) - HORA);
  await programar(MANANA_LOCAL);
  expect(proveedor.correos).toHaveLength(1);

  await servidor.filas('UPDATE personas SET creada = ?', Date.now());
  const confirmada = await pedir('POST', enlace, { origen: 'null' });
  expect(confirmada.estado).toBe(200);
  expect((await pedir('GET', '/estado', { clave })).datos).toEqual({ confirmado: true });
  await programar(MANANA_LOCAL);
  expect(proveedor.correos).toHaveLength(2);
  expect(proveedor.correos[1]).toMatchObject({
    to: ['ana@example.com'],
    subject: 'Mañana te cobran Cine secreto',
  });
  expect((await pedir('POST', enlace)).estado).toBe(410);
});

test('a las 24 horas sin confirmar se borra todo y el enlace deja de servir', async () => {
  const { clave, mensaje } = await servidor.registrar('ana@example.com', [aviso('Cine')]);
  const ahora = Date.now();
  await servidor.filas('UPDATE personas SET creada = ?', ahora - 24 * HORA + 60_000);
  await servidor.programar(ahora);
  expect(await contar()).toEqual({ personas: 1, avisos: 1, bajas: 1, envios: 0 });

  await servidor.filas('UPDATE personas SET creada = ?', ahora - 24 * HORA);
  expect((await servidor.pedir('POST', enlaceDe(mensaje, 'confirmar'))).estado).toBe(410);
  expect((await servidor.pedir('GET', '/estado', { clave })).estado).toBe(401);
  await servidor.programar(ahora);
  expect(await contar()).toEqual({ personas: 0, avisos: 0, bajas: 0, envios: 0 });
});

test('la baja se completa con un botón o en un clic y borra todos los datos', async () => {
  const { pedir, programar, proveedor } = servidor;
  const { clave } = await servidor.alta('ana@example.com', [
    aviso('Cine'),
    aviso('Música', dia(3)),
  ]);
  await programar(MANANA_LOCAL);
  const recibido = proveedor.correos.at(-1);
  const enlace = enlaceDe(recibido, 'baja');
  const cabecera = recibido.headers['List-Unsubscribe'];
  expect(cabecera).toMatch(/^<https:\/\/correo\.example\/baja\?clave=[\w-]{43}>$/);
  expect(cabecera).toContain(enlace);
  expect(recibido.headers['List-Unsubscribe-Post']).toBe('List-Unsubscribe=One-Click');

  await pedir('GET', enlace, { origen: null });
  expect((await contar()).personas).toBe(1);

  const baja = await pedir('POST', enlace, {
    origen: null,
    cuerpo: 'List-Unsubscribe=One-Click',
    cabeceras: { 'content-type': 'application/x-www-form-urlencoded' },
  });
  expect(baja.estado).toBe(200);
  expect(await contar()).toEqual({ personas: 0, avisos: 0, bajas: 0, envios: 0 });
  const cambio = await pedir('PUT', '/avisos', {
    clave,
    cuerpo: { zona: 'America/Bogota', avisos: [aviso('Cine', dia(3))] },
  });
  expect(cambio.estado).toBe(401);
  await programar(`${dia(3)}T13:00:00Z`);
  expect(proveedor.correos).toHaveLength(2);
  expect((await pedir('POST', enlace)).estado).toBe(200);
});

test('una solicitud ajena no cambia ni borra el registro que ya existe', async () => {
  const { pedir, programar, proveedor } = servidor;
  const propia = await servidor.alta('ana@example.com', [aviso('Cine')]);
  const ajena = await servidor.registrar('ana@example.com', [aviso('Intruso')]);
  expect((await pedir('GET', '/estado', { clave: propia.clave })).datos).toEqual({
    confirmado: true,
  });
  await pedir('POST', enlaceDe(ajena.mensaje, 'baja'));
  expect(await contar()).toMatchObject({ personas: 1, avisos: 1 });
  await programar(MANANA_LOCAL);
  expect(proveedor.correos.at(-1).text).toContain('Cine');
  expect(proveedor.correos.at(-1).text).not.toContain('Intruso');
});

test('al confirmar en otro dispositivo se reemplaza la lista sin repetir avisos', async () => {
  const { pedir, programar, proveedor } = servidor;
  const primero = await servidor.alta('ana@example.com', [aviso('Cine')]);
  await programar(MANANA_LOCAL);
  const segundo = await servidor.alta(
    'ana@example.com',
    [aviso('Cine'), aviso('Música', dia(3))],
    'America/Lima',
  );
  expect((await pedir('GET', '/estado', { clave: primero.clave })).estado).toBe(401);
  expect((await pedir('GET', '/estado', { clave: segundo.clave })).datos).toEqual({
    confirmado: true,
  });
  const antes = proveedor.correos.length;
  await programar(`${PASADO_MANANA}T14:00:00Z`);
  expect(proveedor.correos).toHaveLength(antes);
  await programar(`${dia(3)}T13:00:00Z`);
  expect(proveedor.correos.at(-1).subject).toBe('Mañana te cobran Música');
  await pedir('POST', enlaceDe(primero.mensaje, 'baja'));
  expect(await contar()).toEqual({ personas: 0, avisos: 0, bajas: 0, envios: 0 });
});

test('el dispositivo cambia su lista y puede borrar su registro', async () => {
  const { pedir, filas } = servidor;
  const { clave } = await servidor.alta('ana@example.com', [
    aviso('Cine'),
    aviso('Música'),
  ]);
  const cambio = await pedir('PUT', '/avisos', {
    clave,
    cuerpo: { zona: 'America/Santiago', avisos: [aviso('Música'), aviso('Nube')] },
  });
  expect(cambio.datos).toEqual({ confirmado: true });
  expect(await filas('SELECT servicio FROM avisos ORDER BY servicio')).toEqual([
    { servicio: 'Música' },
    { servicio: 'Nube' },
  ]);
  expect(await filas('SELECT zona FROM personas')).toEqual([
    { zona: 'America/Santiago' },
  ]);
  expect((await pedir('DELETE', '/registro', { clave })).estado).toBe(204);
  expect((await contar()).personas).toBe(0);
});

test('en la base solo hay huellas, nunca claves ni direcciones de red', async () => {
  const { clave } = await servidor.alta('ana@example.com', [aviso('Cine')]);
  await servidor.programar(MANANA_LOCAL);
  const [confirmacion, recibido] = servidor.proveedor.correos;
  const { clave: otra } = (
    await servidor.pedir('POST', '/registro', {
      ip: '203.0.113.77',
      cuerpo: { correo: 'beto@example.com', zona: 'UTC', avisos: [] },
    })
  ).datos;
  const todo = JSON.stringify(
    await Promise.all(
      [...TABLAS, 'limites', 'consumo'].map((tabla) =>
        servidor.filas(`SELECT * FROM ${tabla}`),
      ),
    ),
  );
  const secretos = [
    clave,
    otra,
    enlaceDe(confirmacion, 'confirmar').split('=')[1],
    enlaceDe(recibido, 'baja').split('=')[1],
    '203.0.113.77',
  ];
  for (const secreto of secretos) {
    expect(todo).not.toContain(secreto);
  }
  await hasta(() => servidor.proveedor.correos.length === 3);
});

test('borra a quien lleva 90 días sin abrir la app', async () => {
  await servidor.alta('ana@example.com', []);
  const ahora = Date.now();
  await servidor.programar(ahora + 89 * 24 * HORA);
  expect((await contar()).personas).toBe(1);
  await servidor.programar(ahora + 91 * 24 * HORA);
  expect((await contar()).personas).toBe(0);
});

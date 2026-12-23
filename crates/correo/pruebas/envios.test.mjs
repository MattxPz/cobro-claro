import { afterEach, expect, test } from 'vitest';
import { crearServidor, dia, hasta } from './simulador.mjs';

const D = dia(2);
const OCHO_EN_BOGOTA = `${D}T13:00:00Z`;
const OCHO_Y_CUARTO = `${D}T13:15:00Z`;
const aviso = (servicio, fecha = D) => ({ fecha, servicio });

let servidor;
afterEach(async () => {
  await servidor?.cerrar();
  servidor = undefined;
});

const avisosPara = (correo) =>
  servidor.proveedor.correos.filter(
    ({ to, subject }) => to[0] === correo && subject.startsWith('Mañana'),
  );

test('agrupa los avisos del día y no los repite aunque la tarea se solape', async () => {
  servidor = await crearServidor();
  await servidor.alta('ana@example.com', [
    aviso('Música'),
    aviso('Cine'),
    aviso('Nube', dia(3)),
  ]);
  await Promise.all([
    servidor.programar(OCHO_EN_BOGOTA),
    servidor.programar(OCHO_EN_BOGOTA),
  ]);
  await servidor.programar(OCHO_Y_CUARTO);
  await servidor.programar(`${D}T16:45:00Z`);
  const [unico, ...otros] = avisosPara('ana@example.com');
  expect(otros).toEqual([]);
  expect(unico.subject).toBe('Mañana tienes 2 cobros');
  expect(unico.text).toContain('- Cine\n- Música\n');
  expect(unico.text).not.toContain('Nube');
});

test('si la tarea muere antes de anotar el envío, no se repite', async () => {
  servidor = await crearServidor();
  await servidor.alta('ana@example.com', [aviso('Cine')]);
  await servidor.programar(OCHO_EN_BOGOTA);
  await servidor.filas(`UPDATE envios SET estado = 'pendiente', servicios = '["Cine"]'`);
  await servidor.programar(OCHO_Y_CUARTO);
  expect(avisosPara('ana@example.com')).toHaveLength(1);
  expect(servidor.proveedor.peticiones.at(-1).ruta).toBe('/emails/batch');
  expect(await servidor.filas('SELECT estado, servicios FROM envios')).toEqual([
    { estado: 'enviado', servicios: null },
  ]);
});

test('una dirección rechazada no frena a las demás', async () => {
  servidor = await crearServidor();
  for (const nombre of ['ana', 'beto', 'caro', 'dani']) {
    await servidor.alta(`${nombre}@example.com`, [aviso('Cine')]);
  }
  await servidor.filas(
    `UPDATE personas SET correo = 'invalido@example.com' WHERE correo = 'caro@example.com'`,
  );
  await servidor.programar(OCHO_EN_BOGOTA);
  await servidor.programar(OCHO_Y_CUARTO);
  for (const nombre of ['ana', 'beto', 'dani']) {
    expect(avisosPara(`${nombre}@example.com`)).toHaveLength(1);
  }
  expect(
    await servidor.filas('SELECT estado, COUNT(*) AS n FROM envios GROUP BY estado'),
  ).toEqual([
    { estado: 'enviado', n: 3 },
    { estado: 'fallido', n: 1 },
  ]);
});

test('cada persona recibe el aviso en la mañana de su zona', async () => {
  servidor = await crearServidor();
  await servidor.alta('bogota@example.com', [aviso('Cine')], 'America/Bogota');
  await servidor.alta('buenosaires@example.com', [aviso('Cine')], 'America/Buenos_Aires');
  await servidor.alta('tijuana@example.com', [aviso('Cine')], 'America/Tijuana');
  await servidor.alta('auckland@example.com', [aviso('Cine')], 'Pacific/Auckland');
  const recibidos = () =>
    servidor.proveedor.correos
      .filter(({ subject }) => subject.startsWith('Mañana'))
      .map(({ to }) => to[0].split('@')[0]);

  await servidor.programar(`${dia(1)}T18:00:00Z`);
  expect(recibidos()).toEqual([]);
  await servidor.programar(`${dia(1)}T21:00:00Z`);
  expect(recibidos()).toEqual(['auckland']);
  await servidor.programar(`${D}T10:45:00Z`);
  expect(recibidos()).toHaveLength(1);
  await servidor.programar(`${D}T11:00:00Z`);
  expect(recibidos()).toEqual(['auckland', 'buenosaires']);
  await servidor.programar(OCHO_EN_BOGOTA);
  expect(recibidos()).toEqual(['auckland', 'buenosaires', 'bogota']);
  await servidor.programar(`${D}T18:30:00Z`);
  expect(recibidos()).toHaveLength(4);
});

test('si pasó la mañana, ya no envía un aviso que diría «mañana» tarde', async () => {
  servidor = await crearServidor();
  await servidor.alta('ana@example.com', [aviso('Cine')]);
  await servidor.programar(`${D}T17:00:00Z`);
  await servidor.programar(`${dia(3)}T13:00:00Z`);
  expect(avisosPara('ana@example.com')).toEqual([]);
});

test('nunca pasa del límite diario y cierra los registros antes', async () => {
  servidor = await crearServidor({ variables: { LIMITE_DIARIO: '5' } });
  for (let numero = 0; numero < 3; numero += 1) {
    await servidor.alta(`p${numero}@example.com`, [aviso('Cine')]);
  }
  await servidor.registrar('p3@example.com', [aviso('Cine')]);
  const rechazo = await servidor.pedir('POST', '/registro', {
    cuerpo: { correo: 'p4@example.com', zona: 'UTC', avisos: [] },
  });
  expect(rechazo).toMatchObject({ estado: 503, datos: { error: 'sin_cupo' } });
  expect(servidor.proveedor.correos).toHaveLength(4);

  await servidor.filas(
    `INSERT INTO personas (id, correo, zona, clave, envio, creada, actualizada, confirmada)
     SELECT 'x' || value, 'x' || value || '@example.com', 'America/Bogota', 'x' || value,
       'enviado', ?1, ?1, ?1 FROM json_each('[1,2,3,4]')`,
    Date.now(),
  );
  await servidor.filas(
    `INSERT INTO avisos SELECT id, ?1, 'Cine' FROM personas WHERE id LIKE 'x_'`,
    D,
  );
  await servidor.programar(OCHO_EN_BOGOTA);
  await servidor.programar(OCHO_Y_CUARTO);
  expect(
    servidor.proveedor.correos.filter(({ subject }) => subject.startsWith('Mañana')),
  ).toHaveLength(5);
});

test('un día futuro casi lleno también cierra los registros', async () => {
  servidor = await crearServidor({ variables: { LIMITE_DIARIO: '10' } });
  await servidor.filas(
    `INSERT INTO personas (id, correo, zona, clave, envio, creada, actualizada, confirmada)
     SELECT value, value || '@example.com', 'UTC', value, 'enviado', ?1, ?1, ?1
     FROM json_each('["a","b","c","d","e","f","g","h"]')`,
    Date.now(),
  );
  await servidor.filas(`INSERT INTO avisos SELECT id, ?1, 'Cine' FROM personas`, dia(30));
  const { estado } = await servidor.pedir('POST', '/registro', {
    cuerpo: { correo: 'ana@example.com', zona: 'UTC', avisos: [] },
  });
  expect(estado).toBe(503);
});

test('si el proveedor agota la cuota antes, deja de intentar y cierra los registros', async () => {
  servidor = await crearServidor();
  servidor.proveedor.fallarSiempre({ estado: 429, nombre: 'daily_quota_exceeded' });
  const cuerpo = { correo: 'ana@example.com', zona: 'UTC', avisos: [] };
  expect((await servidor.pedir('POST', '/registro', { cuerpo })).estado).toBe(202);
  await hasta(
    async () =>
      (await servidor.filas('SELECT enviados FROM consumo'))[0]?.enviados === 100,
  );
  expect(servidor.proveedor.peticiones).toHaveLength(1);
  expect((await servidor.pedir('POST', '/registro', { cuerpo })).datos).toEqual({
    error: 'sin_cupo',
  });
});

test('reparte a muchas personas en lotes y todas reciben el suyo', async () => {
  servidor = await crearServidor();
  await servidor.filas(
    `WITH RECURSIVE n (i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 90)
     INSERT INTO personas (id, correo, zona, clave, envio, creada, actualizada, confirmada)
     SELECT 'n' || i, 'n' || i || '@example.com', 'America/Bogota', 'n' || i, 'enviado',
       ?1, ?1, ?1 FROM n`,
    Date.now(),
  );
  await servidor.filas(
    `INSERT INTO avisos SELECT p.id, ?1, 'Servicio ' || s.value FROM personas p,
       json_each('[1,2,3,4,5]') s`,
    D,
  );
  await servidor.programar(OCHO_EN_BOGOTA);
  expect(servidor.proveedor.correos).toHaveLength(50);
  await servidor.programar(OCHO_Y_CUARTO);
  await servidor.programar(`${D}T13:30:00Z`);
  expect(new Set(servidor.proveedor.correos.map(({ to }) => to[0])).size).toBe(90);
  expect(servidor.proveedor.correos).toHaveLength(90);
  expect(servidor.proveedor.peticiones).toHaveLength(2);
});

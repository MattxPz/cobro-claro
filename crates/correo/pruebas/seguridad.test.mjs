import { afterEach, expect, test } from 'vitest';
import { crearServidor, dia, enlaceDe, hasta, ORIGEN } from './simulador.mjs';

const FECHA = dia(2);
const registro = (cambio = {}) => ({
  correo: 'ana@example.com',
  zona: 'America/Bogota',
  avisos: [{ fecha: FECHA, servicio: 'Cine' }],
  ...cambio,
});

let servidor;
afterEach(async () => {
  await servidor?.cerrar();
  servidor = undefined;
});

const registrar = (cuerpo, opciones) =>
  servidor.pedir('POST', '/registro', { cuerpo, ...opciones });

test('la respuesta es igual para un correo nuevo, registrado o que llegó a su límite', async () => {
  servidor = await crearServidor();
  await servidor.alta('ana@example.com', []);
  const respuestas = [];
  for (const correo of ['nuevo@example.com', ...Array(5).fill('ana@example.com')]) {
    const { estado, datos, cabeceras } = await registrar(registro({ correo }));
    const consulta = await servidor.pedir('GET', '/estado', { clave: datos.clave });
    respuestas.push(
      JSON.stringify([
        estado,
        Object.keys(datos),
        datos.clave.length,
        [...cabeceras.keys()].sort(),
        consulta.estado,
        consulta.datos,
      ]),
    );
  }
  expect(new Set(respuestas).size).toBe(1);
});

test('un buzón recibe como mucho tres mensajes al día, aunque cambien las variantes', async () => {
  servidor = await crearServidor();
  for (const correo of [
    'a.na@gmail.com',
    'ana+1@gmail.com',
    'an.a+2@googlemail.com',
    'ana@gmail.com',
    'ANA+3@gmail.com',
  ]) {
    expect((await registrar(registro({ correo }))).estado).toBe(202);
  }
  await hasta(() => servidor.proveedor.correos.length === 3);
  await servidor.programar(Date.now() + 5 * 60_000);
  expect(servidor.proveedor.correos).toHaveLength(3);
});

test('limita los registros por origen de red', async () => {
  servidor = await crearServidor();
  const estados = [];
  for (let numero = 0; numero < 11; numero += 1) {
    const { estado } = await registrar(registro({ correo: `p${numero}@example.com` }), {
      ip: `2001:db8:1:2::${numero}`,
    });
    estados.push(estado);
  }
  expect(estados).toEqual([...Array(10).fill(202), 429]);
  expect((await registrar(registro(), { ip: '2001:db8:1:3::1' })).estado).toBe(202);
});

test('frena las ráfagas antes de tocar la base', async () => {
  servidor = await crearServidor({ rafaga: 5 });
  const estados = [];
  for (let numero = 0; numero < 8; numero += 1) {
    estados.push((await registrar('no es json', { ip: '203.0.113.5' })).datos.error);
  }
  expect(estados.slice(0, 5)).toEqual(Array(5).fill('invalido'));
  expect(estados).toContain('demasiadas');
});

test('rechaza entradas maliciosas sin guardar nada ni enviar correos', async () => {
  servidor = await crearServidor();
  const malas = [
    'no es json',
    '[]',
    'null',
    '{"correo":',
    registro({ correo: 'ana@example.com, beto@example.com' }),
    registro({ correo: 'ana@example.com\r\nBcc: beto@example.com' }),
    registro({ correo: ['ana@example.com', 'beto@example.com'] }),
    registro({ correo: { $ne: null } }),
    registro({ zona: "UTC'; DROP TABLE personas; --" }),
    registro({ zona: '../../etc/passwd' }),
    registro({ avisos: [{ fecha: FECHA, servicio: 'x'.repeat(81) }] }),
    registro({ avisos: [{ fecha: FECHA, servicio: 'Cine\nBcc: x@example.com' }] }),
    registro({ avisos: [{ fecha: '2026-02-30', servicio: 'Cine' }] }),
    registro({ avisos: [{ fecha: dia(90), servicio: 'Cine' }] }),
    registro({ avisos: [{ fecha: FECHA, servicio: 'Cine', precio: 10 }] }),
    registro({ avisos: Array(201).fill({ fecha: FECHA, servicio: 'Cine' }) }),
    registro({ admin: true }),
  ];
  for (const cuerpo of malas) {
    expect((await registrar(cuerpo)).datos, JSON.stringify(cuerpo)).toEqual({
      error: 'invalido',
    });
  }
  const enorme = await registrar(registro({ relleno: 'x'.repeat(100_000) }));
  expect(enorme.estado).toBe(413);
  expect(await servidor.filas('SELECT * FROM personas')).toEqual([]);
  expect(servidor.proveedor.peticiones).toEqual([]);
});

test('un nombre hostil se guarda como texto y llega escapado', async () => {
  servidor = await crearServidor();
  const nombres = [
    "Robert'); DROP TABLE avisos;--",
    '<script>alert(1)</script>',
    '"><img src=x onerror=alert(1)>',
    '{{{UNSUBSCRIBE_URL}}} 🎬 ñ',
  ];
  await servidor.alta(
    'ana@example.com',
    nombres.map((servicio) => ({ fecha: FECHA, servicio })),
  );
  await servidor.programar(`${FECHA}T13:00:00Z`);
  const { html, text } = servidor.proveedor.correos.at(-1);
  expect(html).not.toMatch(/<script|<img/);
  expect(html).toContain('&lt;script&gt;alert(1)&lt;/script&gt;');
  for (const nombre of nombres) {
    expect(text).toContain(nombre);
  }
});

test('solo atiende a los orígenes, métodos y claves permitidos', async () => {
  servidor = await crearServidor();
  const { pedir } = servidor;
  const ajeno = await registrar(registro(), { origen: 'https://malo.example' });
  expect(ajeno.estado).toBe(403);
  expect(ajeno.cabeceras.get('access-control-allow-origin')).toBeNull();
  const previa = await pedir('OPTIONS', '/avisos');
  expect(previa.estado).toBe(204);
  expect(previa.cabeceras.get('access-control-allow-origin')).toBe(ORIGEN);
  expect(previa.cabeceras.get('access-control-allow-headers')).toContain('authorization');

  for (const clave of [undefined, 'x', "' OR 1=1 --", 'a'.repeat(43)]) {
    for (const [metodo, ruta] of [
      ['GET', '/estado'],
      ['PUT', '/avisos'],
      ['DELETE', '/registro'],
    ]) {
      const cuerpo = metodo === 'PUT' ? { zona: 'UTC', avisos: [] } : undefined;
      expect((await pedir(metodo, ruta, { clave, cuerpo })).estado).toBe(401);
    }
  }
  expect((await pedir('GET', '/registro')).estado).toBe(405);
  expect((await pedir('PATCH', `/baja?clave=${'a'.repeat(43)}`)).estado).toBe(405);
  for (const ruta of ['/', '/confirmar', '/baja?clave=x', '/confirmar?clave=<script>']) {
    const { estado, texto } = await pedir('POST', ruta);
    expect(estado).toBe(404);
    expect(texto).not.toContain('<script>');
  }
});

test('las páginas no filtran la clave ni cargan nada de fuera', async () => {
  servidor = await crearServidor();
  const { mensaje } = await servidor.registrar('ana@example.com', []);
  for (const ruta of ['confirmar', 'baja']) {
    const enlace = enlaceDe(mensaje, ruta);
    const { cabeceras, texto } = await servidor.pedir('GET', enlace, { origen: null });
    expect(cabeceras.get('referrer-policy')).toBe('no-referrer');
    expect(cabeceras.get('cache-control')).toBe('no-store');
    expect(cabeceras.get('content-security-policy')).toContain("default-src 'none'");
    expect(cabeceras.get('content-security-policy')).toContain("frame-ancestors 'none'");
    expect(texto).not.toContain(enlace.split('=')[1]);
    expect(texto).not.toMatch(/https?:\/\//);
  }
});

test('los registros no contienen correos, servicios ni claves, tampoco al fallar', async () => {
  servidor = await crearServidor();
  const avisos = [{ fecha: FECHA, servicio: 'Servicio Delicado' }];
  const { clave, mensaje } = await servidor.alta('persona.delicada@example.com', avisos);
  await servidor.programar(`${FECHA}T13:00:00Z`);
  await registrar(registro({ correo: 'persona.delicada@example.com', zona: 'Marte' }));
  await servidor.filas('DROP TABLE limites');
  const falla = await registrar(registro({ correo: 'persona.delicada@example.com' }));
  expect(falla).toMatchObject({ estado: 503, datos: { error: 'temporal' } });
  await servidor.programar(`${FECHA}T13:15:00Z`);
  await hasta(() => servidor.registros.join('').includes('"falla":"tarea"'));

  const todo = servidor.registros.join('');
  expect(todo).toContain('"enviados":1');
  expect(todo).toContain('"falla":"servicio"');
  for (const dato of [
    'delicada',
    'Delicado',
    '@example.com',
    clave,
    enlaceDe(mensaje, 'baja').split('=')[1],
    enlaceDe(mensaje, 'confirmar').split('=')[1],
  ]) {
    expect(todo).not.toContain(dato);
  }
});

test('sin configurar, no acepta registros', async () => {
  servidor = await crearServidor({ variables: { REMITENTE: '' } });
  expect((await registrar(registro())).datos).toEqual({ error: 'sin_configurar' });
  await servidor.cerrar();
  servidor = await crearServidor({ variables: { SECRETO: 'corto' } });
  expect((await registrar(registro())).datos).toEqual({ error: 'sin_configurar' });
});

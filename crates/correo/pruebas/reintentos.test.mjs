import { expect, test } from 'vitest';
import { crearServidor, dia, hasta } from './simulador.mjs';

const D = dia(2);
const OCHO_EN_BOGOTA = `${D}T13:00:00Z`;
const OCHO_Y_CUARTO = `${D}T13:15:00Z`;
const aviso = (servicio) => ({ fecha: D, servicio });

async function abrir(onTestFinished) {
  const servidor = await crearServidor();
  onTestFinished(() => servidor.cerrar());
  return servidor;
}

const avisosPara = (servidor, correo) =>
  servidor.proveedor.correos.filter(
    ({ to, subject }) => to[0] === correo && subject.startsWith('Mañana'),
  );

test.concurrent(
  'si el proveedor acepta pero la respuesta se pierde, no se repite',
  async ({ onTestFinished }) => {
    const servidor = await abrir(onTestFinished);
    await servidor.alta('ana@example.com', [aviso('Cine')]);
    await servidor.alta('beto@example.com', [aviso('Cine')]);
    servidor.proveedor.fallarSiempre({ estado: 500, despuesDeAceptar: true });
    await servidor.programar(OCHO_EN_BOGOTA);
    expect(await servidor.filas('SELECT DISTINCT estado FROM envios')).toEqual([
      { estado: 'pendiente' },
    ]);
    servidor.proveedor.fallarSiempre(undefined);
    await servidor.alta('caro@example.com', [aviso('Cine')]);
    await servidor.programar(OCHO_Y_CUARTO);
    for (const correo of ['ana@example.com', 'beto@example.com', 'caro@example.com']) {
      expect(avisosPara(servidor, correo)).toHaveLength(1);
    }
    expect(await servidor.filas('SELECT DISTINCT estado FROM envios')).toEqual([
      { estado: 'enviado' },
    ]);
  },
  20_000,
);

test.concurrent(
  'si alguien se da de baja a mitad de un lote dudoso, nadie recibe dos',
  async ({ onTestFinished }) => {
    const servidor = await abrir(onTestFinished);
    await servidor.alta('ana@example.com', [aviso('Cine')]);
    const { clave } = await servidor.alta('beto@example.com', [aviso('Cine')]);
    servidor.proveedor.fallarSiempre({ estado: 500, despuesDeAceptar: true });
    await servidor.programar(OCHO_EN_BOGOTA);
    servidor.proveedor.fallarSiempre(undefined);
    await servidor.pedir('DELETE', '/registro', { clave });
    await servidor.programar(OCHO_Y_CUARTO);
    expect(avisosPara(servidor, 'ana@example.com')).toHaveLength(1);
    expect(avisosPara(servidor, 'beto@example.com')).toHaveLength(1);
  },
  20_000,
);

test.concurrent(
  'reintenta los fallos temporales en la misma tarea y en la siguiente',
  async ({ onTestFinished }) => {
    const servidor = await abrir(onTestFinished);
    await servidor.alta('ana@example.com', [aviso('Cine')]);
    servidor.proveedor.fallas.push({ estado: 503 });
    await servidor.programar(OCHO_EN_BOGOTA);
    expect(avisosPara(servidor, 'ana@example.com')).toHaveLength(1);

    await servidor.alta('beto@example.com', [aviso('Cine')]);
    servidor.proveedor.fallarSiempre({ estado: 429, nombre: 'rate_limit_exceeded' });
    await servidor.programar(OCHO_Y_CUARTO);
    expect(avisosPara(servidor, 'beto@example.com')).toHaveLength(0);
    const [{ enviados: antes }] = await servidor.filas(
      'SELECT enviados FROM consumo WHERE dia = ?',
      D,
    );
    servidor.proveedor.fallarSiempre(undefined);
    await servidor.programar(`${D}T13:30:00Z`);
    expect(avisosPara(servidor, 'beto@example.com')).toHaveLength(1);
    expect(await servidor.filas('SELECT enviados FROM consumo WHERE dia = ?', D)).toEqual(
      [{ enviados: antes + 1 }],
    );
  },
  20_000,
);

test.concurrent(
  'reintenta la confirmación que no salió y no la duplica',
  async ({ onTestFinished }) => {
    const servidor = await abrir(onTestFinished);
    servidor.proveedor.fallarSiempre({ estado: 500, despuesDeAceptar: true });
    await servidor.pedir('POST', '/registro', {
      cuerpo: { correo: 'ana@example.com', zona: 'UTC', avisos: [] },
    });
    await hasta(() => servidor.proveedor.peticiones.length === 3);
    servidor.proveedor.fallarSiempre(undefined);
    await servidor.programar(Date.now() + 5 * 60_000);
    expect(servidor.proveedor.peticiones).toHaveLength(4);
    expect(servidor.proveedor.correos).toHaveLength(1);
    await servidor.programar(Date.now() + 20 * 60_000);
    expect(servidor.proveedor.peticiones).toHaveLength(4);
  },
  20_000,
);

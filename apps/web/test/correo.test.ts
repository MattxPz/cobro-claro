import { beforeEach, describe, expect, test } from 'vitest';
import { crearCliente, ErrorCorreo, type Cliente } from '../src/correo/cliente';
import { leerServidor } from '../src/correo/direccion';
import { crearLista, limpiarNombre } from '../src/correo/lista';
import { RegistroDeCorreo } from '../src/correo/registro.svelte';
import type { AvisoProgramado } from '../src/wasm/motor_wasm';

const CLAVE = 'a'.repeat(43);
const vacia = { zona: 'America/Bogota', avisos: [] };
const conUno = { ...vacia, avisos: [{ fecha: '2027-01-09', servicio: 'Cine' }] };

const aviso = (id: string, fecha: string): AvisoProgramado => ({
  numero: 1,
  identificador: id,
  fecha_aviso: fecha,
  dias_anticipacion: 1,
  cobro: {
    suscripcion_id: id,
    fecha: '2027-01-10',
    monto: 98765n,
    moneda: 'USD',
    fin_de_prueba: false,
  },
  resultado: { estado: 'no_disponible', error: { tipo: 'monto_negativo' } },
});

describe('dirección del servidor', () => {
  test('sin una dirección segura, la opción no existe', () => {
    for (const mala of [
      undefined,
      '',
      'correo.example.com',
      'http://correo.example.com',
      'javascript:alert(1)',
    ]) {
      expect(leerServidor(mala)).toBeNull();
    }
    expect(leerServidor('https://correo.example.com/')).toBe(
      'https://correo.example.com',
    );
    expect(leerServidor('http://localhost:8787')).toBe('http://localhost:8787');
  });
});

describe('lista de avisos', () => {
  test('solo lleva fecha y nombre, sin repetidos ni nombres vacíos', () => {
    const nombres: Record<string, string> = { a: 'Cine', b: 'Cine', c: '\u200b' };
    const lista = crearLista(
      [aviso('a', '2027-01-09'), aviso('b', '2027-01-09'), aviso('c', '2027-01-09')],
      (id) => nombres[id],
    );
    expect(lista).toEqual([{ fecha: '2027-01-09', servicio: 'Cine' }]);
  });

  test('limpia lo que el servidor rechazaría', () => {
    expect(limpiarNombre('  Cine\r\nen\u202eCasa ')).toBe('Cine  en Casa');
    expect([...limpiarNombre('🎬'.repeat(100))]).toHaveLength(80);
  });
});

describe('cliente', () => {
  const responder = (estado: number, cuerpo: unknown) =>
    crearCliente('https://c.example', () =>
      Promise.resolve(new Response(JSON.stringify(cuerpo), { status: estado })),
    );

  test('traduce cada respuesta a un motivo claro', async () => {
    for (const [estado, cuerpo, motivo] of [
      [503, { error: 'sin_cupo' }, 'sin_cupo'],
      [429, { error: 'demasiadas' }, 'demasiadas'],
      [401, { error: 'sin_acceso' }, 'sin_acceso'],
      [500, 'x', 'temporal'],
      [202, { clave: 'corta' }, 'temporal'],
    ] as const) {
      await expect(
        responder(estado, cuerpo).registrar('ana@example.com', vacia),
      ).rejects.toMatchObject({ motivo });
    }
    const sinRed = crearCliente('https://c.example', () => Promise.reject(new Error()));
    await expect(sinRed.consultar(CLAVE)).rejects.toMatchObject({
      motivo: 'sin_conexion',
    });
  });
});

describe('registro del dispositivo', () => {
  let llamadas: string[];
  let confirmado: boolean;
  let falla: ErrorCorreo | null;
  const anotar = <T>(nombre: string, valor: T): Promise<T> => {
    llamadas.push(nombre);
    return falla ? Promise.reject(falla) : Promise.resolve(valor);
  };
  const cliente: Cliente = {
    registrar: () => anotar('registrar', CLAVE),
    consultar: () => anotar('consultar', confirmado),
    cambiar: () => anotar('cambiar', confirmado),
    borrar: () => anotar('borrar', undefined),
  };

  beforeEach(() => {
    localStorage.clear();
    llamadas = [];
    confirmado = false;
    falla = null;
  });

  test('empieza apagado y no llama al servidor', async () => {
    const registro = new RegistroDeCorreo(cliente);
    await registro.sincronizar(conUno);
    expect(registro.datos.fase).toBe('apagado');
    expect(llamadas).toEqual([]);
    expect(new RegistroDeCorreo(null).disponible).toBe(false);
  });

  test('solo envía la lista cuando cambia', async () => {
    const registro = new RegistroDeCorreo(cliente);
    await registro.pedir('ana@example.com', vacia);
    await registro.sincronizar(vacia);
    confirmado = true;
    await registro.sincronizar(conUno);
    await registro.sincronizar(conUno);
    expect(llamadas).toEqual(['registrar', 'consultar', 'cambiar']);
    expect(new RegistroDeCorreo(cliente).datos).toMatchObject({
      fase: 'activo',
      correo: 'ana@example.com',
    });
  });

  test('distingue una solicitud vencida de una baja', async () => {
    const registro = new RegistroDeCorreo(cliente);
    await registro.pedir('ana@example.com', vacia);
    falla = new ErrorCorreo('sin_acceso');
    await registro.sincronizar(vacia);
    expect(registro.datos).toMatchObject({ fase: 'vencido', clave: '', correo: '' });

    falla = null;
    confirmado = true;
    await registro.pedir('ana@example.com', vacia);
    await registro.sincronizar(vacia);
    falla = new ErrorCorreo('sin_acceso');
    await registro.sincronizar(conUno);
    expect(registro.datos.fase).toBe('perdido');
  });

  test('sin internet recuerda que falta borrar y lo intenta después', async () => {
    const registro = new RegistroDeCorreo(cliente);
    await registro.pedir('ana@example.com', vacia);
    falla = new ErrorCorreo('sin_conexion');
    await registro.apagar();
    const otro = new RegistroDeCorreo(cliente);
    expect(otro.datos).toMatchObject({ fase: 'borrando', correo: '' });
    falla = null;
    await otro.sincronizar(vacia);
    expect(otro.datos.fase).toBe('apagado');
    expect(localStorage).toHaveLength(0);
  });
});

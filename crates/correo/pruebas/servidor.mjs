import { createServer } from 'node:http';
import { crearServidor } from './simulador.mjs';

const servidor = await crearServidor({
  puerto: 4175,
  direccion: 'http://localhost:4175',
  origenes: 'http://localhost:4174',
});

createServer(async (peticion, respuesta) => {
  const { pathname, searchParams } = new URL(peticion.url, 'http://localhost:4176');
  const responder = (datos) => {
    respuesta.setHeader('content-type', 'application/json');
    respuesta.end(JSON.stringify(datos));
  };
  if (pathname === '/correos') {
    responder(servidor.proveedor.correos);
  } else if (pathname === '/tarea') {
    await servidor.programar(searchParams.get('momento'));
    responder(null);
  } else {
    respuesta.statusCode = 404;
    respuesta.end();
  }
}).listen(4176);

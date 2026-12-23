const PREFIJO = 'cobro-claro-';
const NOMBRE = `${PREFIJO}__VERSION__`;
const ARCHIVOS = __ARCHIVOS__;

const base = new URL(self.registration.scope);
const inicio = new URL('index.html', base).href;

self.addEventListener('install', (evento) => {
  evento.waitUntil(
    caches
      .open(NOMBRE)
      .then((cache) =>
        cache.addAll(
          ARCHIVOS.map(
            (archivo) => new Request(new URL(archivo, base), { cache: 'reload' }),
          ),
        ),
      ),
  );
});

self.addEventListener('activate', (evento) => {
  evento.waitUntil(
    caches
      .keys()
      .then((nombres) =>
        Promise.all(
          nombres
            .filter((nombre) => nombre.startsWith(PREFIJO) && nombre !== NOMBRE)
            .map((nombre) => caches.delete(nombre)),
        ),
      )
      .then(() => self.clients.claim()),
  );
});

self.addEventListener('message', ({ data }) => {
  if (data === 'actualizar') {
    self.skipWaiting();
  }
});

self.addEventListener('fetch', (evento) => {
  const { request } = evento;
  const url = new URL(request.url);
  if (
    request.method !== 'GET' ||
    url.origin !== base.origin ||
    !url.pathname.startsWith(base.pathname)
  ) {
    return;
  }
  const esInicio =
    request.mode === 'navigate' &&
    (url.pathname === base.pathname || url.href.split(/[?#]/)[0] === inicio);
  evento.respondWith(
    caches
      .open(NOMBRE)
      .then((cache) => cache.match(esInicio ? inicio : request))
      .then((guardado) => guardado ?? fetch(request)),
  );
});

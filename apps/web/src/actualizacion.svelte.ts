import { esAndroid } from './plataforma';

export const actualizacion = $state({ disponible: false });

let pedida = false;

function avisar(trabajador: ServiceWorker | null): void {
  if (trabajador?.state === 'installed' && navigator.serviceWorker.controller) {
    actualizacion.disponible = true;
  }
}

export async function registrar(): Promise<void> {
  if (esAndroid || !import.meta.env.PROD || !('serviceWorker' in navigator)) {
    return;
  }
  navigator.serviceWorker.addEventListener('controllerchange', () => {
    if (pedida) {
      location.reload();
    }
  });
  try {
    const registro = await navigator.serviceWorker.register(
      new URL('sw.js', document.baseURI),
      { updateViaCache: 'none' },
    );
    const vigilar = () => {
      const nuevo = registro.installing;
      nuevo?.addEventListener('statechange', () => avisar(nuevo));
      avisar(registro.waiting);
    };
    registro.addEventListener('updatefound', vigilar);
    vigilar();
    document.addEventListener('visibilitychange', () => {
      if (document.visibilityState === 'visible' && navigator.onLine) {
        registro.update().catch((error: unknown) => console.warn(error));
      }
    });
  } catch (error) {
    console.warn(error);
  }
}

function esperar(trabajador: ServiceWorker): Promise<void> {
  return new Promise((resolver) => {
    const revisar = () => {
      if (trabajador.state !== 'installing') {
        resolver();
      }
    };
    trabajador.addEventListener('statechange', revisar);
    revisar();
  });
}

export async function actualizar(): Promise<void> {
  const registro = await navigator.serviceWorker?.getRegistration();
  try {
    if (registro && !registro.waiting) {
      await registro.update();
      if (registro.installing) {
        await esperar(registro.installing);
      }
    }
  } catch (error) {
    console.warn(error);
  }
  if (registro?.waiting) {
    pedida = true;
    registro.waiting.postMessage('actualizar');
  } else {
    location.reload();
  }
}

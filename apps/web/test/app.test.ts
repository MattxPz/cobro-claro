import { readFileSync } from 'node:fs';
import { flushSync, mount, unmount } from 'svelte';
import { expect, test } from 'vitest';
import App from '../src/App.svelte';
import { initSync } from '../src/wasm/motor_wasm';

test('la web muestra el texto devuelto por el motor', () => {
  initSync({ module: readFileSync('src/wasm/motor_wasm_bg.wasm') });

  const app = mount(App, { target: document.body });
  flushSync();

  expect(document.body.querySelector('p')?.textContent).toBe(
    'El motor de Cobro Claro está funcionando.',
  );

  void unmount(app);
});

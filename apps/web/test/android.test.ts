import { readFileSync } from 'node:fs';
import { expect, test } from 'vitest';

const leer = (ruta: string) => readFileSync(`../android/${ruta}`, 'utf8');
const configuracion = JSON.parse(leer('tauri.conf.json')) as {
  identifier: string;
  version: string;
  app: { windows: { useHttpsScheme: boolean }[] };
};

test('la identidad y el origen de la app no cambian, porque se perderían los datos', () => {
  expect(configuracion.identifier).toBe('io.github.mattxpz.cobroclaro');
  expect(configuracion.app.windows.map(({ useHttpsScheme }) => useHttpsScheme)).toEqual([
    false,
  ]);
});

test('el plugin de avisos queda en la versión revisada', () => {
  expect(leer('Cargo.toml')).toContain('tauri-plugin-notification = "=2.8.1"');
  expect(leer('Cargo.lock').replaceAll('\r', '')).toContain(
    'name = "tauri-plugin-notification"\nversion = "2.8.1"',
  );
});

test('la versión sale de un solo lugar', () => {
  const { version } = JSON.parse(readFileSync('../../package.json', 'utf8')) as {
    version: string;
  };
  expect(configuracion.version).toBe('../../package.json');
  for (const manifiesto of [
    leer('Cargo.toml'),
    readFileSync('../../Cargo.toml', 'utf8'),
  ]) {
    expect(/^version = "([^"]+)"/m.exec(manifiesto)?.[1]).toBe(version);
  }
});

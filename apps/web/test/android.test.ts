import { existsSync, readFileSync } from 'node:fs';
import { expect, test } from 'vitest';

const leer = (ruta: string) => readFileSync(`../android/${ruta}`, 'utf8');
const configuracion = JSON.parse(leer('tauri.conf.json')) as {
  identifier: string;
  version: string;
  bundle: { icon: string[] };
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

test('el icono va en cada aviso, porque el plugin cierra la app si recibe configuración', () => {
  expect(configuracion).not.toHaveProperty('plugins.notification');
  const icono = /const ICONO = '([^']+)'/.exec(
    readFileSync('src/android.ts', 'utf8'),
  )?.[1];
  expect(icono).toBeDefined();
  expect(existsSync(`../android/recursos/drawable/${icono}.xml`)).toBe(true);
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

test('los iconos tienen canal de transparencia, como exige Tauri', () => {
  const COLOR_CON_TRANSPARENCIA = 6;
  const { icon: iconos } = configuracion.bundle;
  expect(iconos.length).toBeGreaterThan(0);
  for (const icono of iconos) {
    const png = readFileSync(`../android/${icono}`);
    expect(png.subarray(1, 4).toString(), icono).toBe('PNG');
    expect(png.readUInt8(24), icono).toBe(8);
    expect(png.readUInt8(25), icono).toBe(COLOR_CON_TRANSPARENCIA);
  }
});

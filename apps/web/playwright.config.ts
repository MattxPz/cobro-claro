import { defineConfig } from '@playwright/test';

const CON_CORREO = 'node_modules/.web-con-correo';

export default defineConfig({
  testDir: 'e2e',
  fullyParallel: true,
  forbidOnly: Boolean(process.env['CI']),
  expect: { timeout: 10_000 },
  use: {
    baseURL: 'http://localhost:4173',
    locale: 'es-CO',
    timezoneId: 'America/Bogota',
    serviceWorkers: 'block',
    viewport: { width: 360, height: 740 },
  },
  webServer: [
    {
      command: 'npx vite build && npx vite preview --port 4173 --strictPort',
      url: 'http://localhost:4173',
      env: { VITE_SERVIDOR_CORREO: '' },
      reuseExistingServer: false,
    },
    {
      command: `npx vite build --outDir ${CON_CORREO} && npx vite preview --outDir ${CON_CORREO} --port 4174 --strictPort --bypass-lock`,
      url: 'http://localhost:4174',
      env: { VITE_SERVIDOR_CORREO: 'http://localhost:4175' },
      reuseExistingServer: false,
    },
    {
      command: 'node ../../crates/correo/pruebas/servidor.mjs',
      url: 'http://localhost:4176/correos',
      reuseExistingServer: false,
    },
  ],
});

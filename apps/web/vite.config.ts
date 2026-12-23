import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vitest/config';
import { instalable } from './instalable.ts';
import { textos } from './src/textos.ts';

export default defineConfig({
  base: './',
  plugins: [
    svelte(),
    {
      name: 'titulo',
      transformIndexHtml: (html) =>
        html
          .replace('%TITULO%', textos.titulo)
          .replace('%DESCRIPCION%', textos.descripcion),
    },
    instalable(),
  ],
  resolve: process.env['VITEST'] ? { conditions: ['browser'] } : {},
  test: {
    environment: 'jsdom',
    include: ['test/**/*.test.ts'],
  },
});

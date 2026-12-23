import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vitest/config';
import { textos } from './src/textos.ts';

export default defineConfig({
  plugins: [
    svelte(),
    {
      name: 'titulo',
      transformIndexHtml: (html) => html.replace('%TITULO%', textos.titulo),
    },
  ],
  resolve: process.env['VITEST'] ? { conditions: ['browser'] } : {},
  test: {
    environment: 'jsdom',
    include: ['test/**/*.test.ts'],
  },
});

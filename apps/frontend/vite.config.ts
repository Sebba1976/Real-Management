import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vite';

export default defineConfig({
  // Relative asset URLs keep the shared build usable from a packaged local index.html.
  base: './',
  plugins: [svelte()],
});


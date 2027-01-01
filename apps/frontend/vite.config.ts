import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vite';
import packageJson from './package.json';

export default defineConfig({
  // Relative asset URLs keep the shared build usable from a packaged local index.html.
  base: './',
  plugins: [svelte()],
  define: { 'import.meta.env.VITE_APP_VERSION': JSON.stringify(packageJson.version) },
});


import { svelte } from '@sveltejs/vite-plugin-svelte'
import { svelteTesting } from '@testing-library/svelte/vite'
import { defineConfig } from 'vitest/config'

export default defineConfig({
  plugins: [svelte(), svelteTesting()],
  clearScreen: false,
  server: { port: 5173, strictPort: true, watch: { ignored: ['**/src-tauri/**', '**/target/**'] } },
  test: {
    environment: 'jsdom',
    include: ['src/**/*.test.ts'],
    coverage: { include: ['src/**/*.{ts,svelte}'], exclude: ['src/main.ts', 'src/**/*.test.ts'] },
  },
})

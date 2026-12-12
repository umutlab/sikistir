import { svelte } from '@sveltejs/vite-plugin-svelte'
import { svelteTesting } from '@testing-library/svelte/vite'
import { defineConfig } from 'vitest/config'

export default defineConfig({
  plugins: [svelte(), svelteTesting()],
  clearScreen: false,
  // Keeps fonts as files; the content security policy does not allow data: fonts.
  build: { assetsInlineLimit: 0 },
  server: { port: 5173, strictPort: true, watch: { ignored: ['**/src-tauri/**', '**/target/**'] } },
  test: {
    environment: 'jsdom',
    setupFiles: ['src/test-setup.ts'],
    include: ['src/**/*.test.ts'],
    coverage: { include: ['src/**/*.{ts,svelte}'], exclude: ['src/main.ts', 'src/test-setup.ts', 'src/**/*.test.ts'] },
  },
})

import { defineConfig, devices } from '@playwright/test';

/** The smoke suite runs against a server with a throwaway database (`make e2e-server`, then `make web-e2e`). */
export default defineConfig({
  testDir: './e2e',
  workers: 1,
  reporter: 'list',
  outputDir: '.home/e2e-results',
  use: {
    baseURL: process.env['E2E_BASE_URL'] ?? 'http://127.0.0.1:8091',
    trace: 'retain-on-failure',
  },
  projects: [{ name: 'chromium', use: { ...devices['Desktop Chrome'] } }],
});

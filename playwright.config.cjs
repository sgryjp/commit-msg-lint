const { defineConfig } = require('@playwright/test');

module.exports = defineConfig({
  testDir: './web/tests/browser',
  use: { baseURL: 'http://127.0.0.1:4173' },
  webServer: { command: 'python3 -m http.server 4173 --directory site', port: 4173, reuseExistingServer: !process.env.CI },
});

import { defineConfig } from "@playwright/test";

// The end-to-end tests run against the real server (see e2e/fixtures.ts). In a sandbox without
// the browsers of Playwright, CODESKIMR_CHROMIUM names a Chromium that is installed already.
const executablePath = process.env["CODESKIMR_CHROMIUM"];

export default defineConfig({
  testDir: "e2e",
  workers: 1,
  fullyParallel: false,
  retries: 0,
  timeout: 60_000,
  // The runners of the CI are slow when the server reads a project for the first time (rules,
  // search index); the 5 s of the default failed a test now and then without a fault in the UI.
  expect: { timeout: 15_000 },
  reporter: "list",
  use: {
    browserName: "chromium",
    locale: "en-US",
    trace: "off",
    screenshot: "only-on-failure",
    launchOptions: executablePath ? { executablePath } : {},
  },
});

import { svelte } from "@sveltejs/vite-plugin-svelte";
import tailwindcss from "@tailwindcss/vite";
import { svelteTesting } from "@testing-library/svelte/vite";
import { defineConfig } from "vite-plus";
import { playwright } from "vite-plus/test/browser-playwright";

import playwrightConfig from "./playwright.config.ts";
import { recordTimings } from "./scripts/timings.ts";
import { rustWasm } from "./scripts/wasm.ts";

export default defineConfig({
  plugins: [
    rustWasm(),
    recordTimings(),
    tailwindcss(),
    svelte({
      compilerOptions: {
        // Packages may still use the syntax of Svelte 4.
        runes: ({ filename }) => (filename.includes("node_modules") ? undefined : true),
      },
    }),
    // The tests run in a browser already. Without this, it takes the browser's conditions away.
    svelteTesting({ resolveBrowser: false }),
  ],
  publicDir: "static",
  build: { outDir: "build" },
  // Tauri expects this exact port, see `devUrl` in `crates/desktop/tauri.conf.json`.
  server: {
    port: 5173,
    strictPort: true,
    // Shows the page's errors and warnings in the terminal. Vite only does so by itself for agents.
    forwardConsole: true,
  },
  // Vite would find these later, and then load the tests again while they run.
  optimizeDeps: { include: ["@testing-library/user-event", "cn"] },
  // A real browser, because others have no layout, so editors, canvases and scrolling do not work.
  test: {
    include: ["src/**/*.test.ts"],
    setupFiles: ["src/lib/testing/setup.ts"],
    browser: {
      enabled: true,
      headless: true,
      provider: playwright({ launchOptions: playwrightConfig.use?.launchOptions ?? {} }),
      instances: [{ browser: "chromium" }],
      viewport: { width: 1280, height: 800 },
      screenshotFailures: false,
    },
  },
});

// The panels' bundle, embedded in the Tauri binary from dist/ (ADR 0067). `pnpm --filter
// @atelier/desktop dev` serves it at 3300 for a shell built without `custom-protocol`.
import { defineConfig } from "vite";

export default defineConfig({
  base: "./",
  clearScreen: false,
  oxc: { jsx: { runtime: "automatic" } },
  build: {
    outDir: "dist",
    emptyOutDir: true,
    target: "safari17",
  },
  server: {
    port: 3300,
    strictPort: true,
  },
});

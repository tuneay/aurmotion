// The gallery (the design file, ADR 0042): `pnpm --filter @atelier/ui gallery`.
import { defineConfig } from "vite";

export default defineConfig({
  root: "gallery",
  base: "./",
  oxc: { jsx: { runtime: "automatic" } },
  build: { outDir: "dist", emptyOutDir: true },
});

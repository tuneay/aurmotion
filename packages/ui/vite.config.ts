// The design file (ADR 0042): `pnpm --filter @atelier/ui gallery`. Two pages: the components
// (index.html) and the screens with the feel prototypes (screens.html, A6.5).
import { fileURLToPath } from "node:url";
import { defineConfig } from "vite";

export default defineConfig({
  root: "gallery",
  base: "./",
  oxc: { jsx: { runtime: "automatic" } },
  build: {
    outDir: "dist",
    emptyOutDir: true,
    rollupOptions: {
      input: {
        index: fileURLToPath(new URL("./gallery/index.html", import.meta.url)),
        screens: fileURLToPath(new URL("./gallery/screens.html", import.meta.url)),
      },
    },
  },
});

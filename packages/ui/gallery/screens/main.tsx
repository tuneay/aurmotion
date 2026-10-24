// Mounts the screens page: `pnpm --filter @atelier/ui gallery`, then /screens.html.
import "@atelier/tokens/tokens.css";
import "../../src/ui.css";
import "./screens.css";
import { StrictMode } from "react";
import { I18nProvider } from "react-aria-components";
import { createRoot } from "react-dom/client";
import { App } from "./app";

const root = document.getElementById("root");
if (root) {
  createRoot(root).render(
    <StrictMode>
      <I18nProvider locale="tr-TR">
        <App />
      </I18nProvider>
    </StrictMode>,
  );
}

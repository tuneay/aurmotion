// Mounts the panels. The canvas and the timeline are not here: the engine draws them on the
// native surface over the middle of this page (ADR 0019, rule 4; ADR 0068).
import "@atelier/tokens/tokens.css";
import "@atelier/ui/ui.css";
import "./app.css";
import { Component, type ErrorInfo, type ReactNode, StrictMode } from "react";
import { I18nProvider } from "react-aria-components";
import { createRoot } from "react-dom/client";
import { App } from "./app";
import { reportErrors, send } from "./bridge";
import { startProbe } from "./latency";

/** A render error is shown in words and sent to the shell's log, never a blank panel. */
class Boundary extends Component<{ readonly children: ReactNode }, { error: string | null }> {
  override state = { error: null };

  static getDerivedStateFromError(error: unknown) {
    return { error: String(error) };
  }

  override componentDidCatch(error: unknown, info: ErrorInfo) {
    send({
      kind: "report",
      what: `render: ${String(error)} ${info.componentStack ?? ""}`.slice(0, 500),
      width: 0,
      height: 0,
    });
  }

  override render() {
    return this.state.error ? (
      <p className="d-note">panel hatası: {this.state.error}</p>
    ) : (
      this.props.children
    );
  }
}

reportErrors();
startProbe((what, ms) => send({ kind: "latency", what, ms }));
const root = document.getElementById("root");
if (root) {
  createRoot(root).render(
    <StrictMode>
      <I18nProvider locale="tr-TR">
        <Boundary>
          <App />
        </Boundary>
      </I18nProvider>
    </StrictMode>,
  );
}

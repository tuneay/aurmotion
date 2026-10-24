// The screens page renders every screen in its three states without a browser, and the editor's
// proof is computed, not typed: applying the director's suggestion from the palette yields the
// frame counts film.ts derives by hashing.
import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { I18nProvider } from "react-aria-components";
import { beforeAll, describe, expect, it } from "vitest";
import { App } from "../gallery/screens/app";
import { applyOps, changedFrames, DOC, FRAMES, OPS } from "../gallery/screens/film";

beforeAll(() => {
  // happy-dom has no layout, no canvas and no observers; the stand-ins draw nothing here.
  class Observer {
    observe() {}
    unobserve() {}
    disconnect() {}
  }
  Object.assign(globalThis, { ResizeObserver: Observer });
  if (typeof PerformanceObserver === "undefined") {
    Object.assign(globalThis, { PerformanceObserver: undefined });
  }
});

const mount = () => render(<I18nProvider locale="tr-TR">{<App />}</I18nProvider>);

async function pick(group: string, option: string) {
  const user = userEvent.setup();
  const radio = within(screen.getByRole("radiogroup", { name: group })).getByRole("radio", {
    name: option,
  });
  await user.click(radio);
}

const SCREENS: readonly { label: string; expects: RegExp }[] = [
  { label: "Ana ekran", expects: /Ne anlatmak istiyorsun\?/ },
  { label: "Marka merkezi", expects: /Marka merkezi|Kuzey/ },
  { label: "Kütüphane", expects: /Primitifler/ },
  { label: "Dışa aktarım", expects: /Çıktı profilleri/ },
  { label: "Hesap", expects: /Krediler/ },
  { label: "Editör", expects: /Sahneler/ },
  { label: "İnceleme", expects: /Hash raporu/ },
];

describe("screens", () => {
  for (const fill of ["Boş", "Dolu", "Hata"]) {
    it(`renders every screen in the "${fill}" state`, async () => {
      mount();
      await pick("Durum", fill);
      for (const s of SCREENS) {
        await pick("Ekran", s.label);
        expect(screen.getAllByText(s.expects).length).toBeGreaterThan(0);
      }
    });
  }

  it("shows the empty editor as a project without layers", async () => {
    mount();
    await pick("Durum", "Boş");
    await pick("Ekran", "Editör");
    expect(screen.getByText(/Henüz katman yok/)).toBeTruthy();
    expect(screen.getByText("Henüz düzenleme yok")).toBeTruthy();
  });

  it("says a failed proof in words in the error editor", async () => {
    mount();
    await pick("Durum", "Hata");
    await pick("Ekran", "Editör");
    expect(await screen.findByText(/kapsam dışında 3 karenin hash'i farklı/)).toBeTruthy();
  });

  it("applies the director's suggestion from the palette and proves it by hashing", async () => {
    const user = userEvent.setup();
    mount();
    await pick("Ekran", "Editör");
    await user.keyboard("{Meta>}k{/Meta}");
    const query = await screen.findByRole("searchbox", { name: "Komut ara" });
    if (document.activeElement !== query) act(() => query.focus());
    await user.keyboard("kartı");
    await user.keyboard("{Enter}");
    const op = OPS[0];
    if (!op) throw new Error("no op");
    const changed = changedFrames(DOC, applyOps(DOC, [op])).length;
    expect(changed).toBe(21);
    const proof = await screen.findByText(
      new RegExp(`${changed} kare değişti · kalan ${FRAMES - changed} kare aynı, hash eşit`),
      {},
      { timeout: 6000 },
    );
    expect(proof).toBeTruthy();
  }, 10000);

  it("navigates with the palette and asks the director with the query", async () => {
    const user = userEvent.setup();
    mount();
    await user.keyboard("{Meta>}k{/Meta}");
    const query = await screen.findByRole("searchbox", { name: "Komut ara" });
    if (document.activeElement !== query) act(() => query.focus());
    await user.keyboard("kapanış daha sakin olsun");
    const ask = await screen.findByText(/Yönetmene sor: kapanış daha sakin olsun/);
    await user.click(ask);
    expect(await screen.findByText(/Yönetmen soruyu aldı/)).toBeTruthy();
  });
});

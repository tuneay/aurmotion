// The screen surfaces (A6.5) work from the keyboard alone, like every other component.
import { act, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { I18nProvider, type Key } from "react-aria-components";
import { describe, expect, it, vi } from "vitest";
import {
  Badge,
  Button,
  Checkbox,
  Dialog,
  DropZone,
  EmptyState,
  Link,
  Meter,
  Notice,
  Progress,
  Swatch,
  Tab,
  TabList,
  Table,
  TabPanel,
  Tabs,
  TextArea,
  TextField,
  Tile,
  TileGrid,
} from "../src/index";

const tr = (ui: React.ReactNode) => render(<I18nProvider locale="tr-TR">{ui}</I18nProvider>);

describe("TextField and TextArea", () => {
  it("is reached with tab, takes typing and says its error in words", async () => {
    const user = userEvent.setup();
    const onChange = vi.fn();
    tr(
      <TextField
        label="Ürün adresi"
        placeholder="https://"
        onChange={onChange}
        errorMessage="Site taranamadı"
      />,
    );
    await user.tab();
    const input = screen.getByRole("textbox", { name: "Ürün adresi" });
    expect(input).toBe(document.activeElement);
    await user.keyboard("kuzey.app");
    expect(onChange).toHaveBeenLastCalledWith("kuzey.app");
    expect(input.getAttribute("aria-invalid")).toBe("true");
    expect(screen.getByText("Site taranamadı")).toBeTruthy();
  });

  it("keeps a hidden label for screen readers", () => {
    tr(<TextArea label="Ne anlatmak istiyorsun?" labelHidden size="query" />);
    expect(screen.getByRole("textbox", { name: "Ne anlatmak istiyorsun?" })).toBeTruthy();
  });
});

describe("Checkbox", () => {
  it("toggles with space and reports its state", async () => {
    const user = userEvent.setup();
    const onChange = vi.fn();
    tr(<Checkbox onChange={onChange}>Kartı 3 kare geciktir</Checkbox>);
    await user.tab();
    await user.keyboard(" ");
    expect(onChange).toHaveBeenCalledWith(true);
    const box = screen.getByRole("checkbox", { name: "Kartı 3 kare geciktir" });
    expect((box as HTMLInputElement).checked).toBe(true);
  });
});

function TabsHarness() {
  const [key, setKey] = useState<Key>("primitives");
  return (
    <Tabs orientation="vertical" selectedKey={key} onSelectionChange={setKey}>
      <TabList label="Kütüphane">
        <Tab id="primitives">Primitifler</Tab>
        <Tab id="references">Emsaller</Tab>
      </TabList>
      <TabPanel id="primitives">Yedi primitif</TabPanel>
      <TabPanel id="references">Henüz emsal yok</TabPanel>
    </Tabs>
  );
}

describe("Tabs", () => {
  it("moves with arrow keys and shows the selected panel", async () => {
    const user = userEvent.setup();
    tr(<TabsHarness />);
    await user.tab();
    expect(screen.getByRole("tab", { name: "Primitifler" })).toBe(document.activeElement);
    expect(screen.getByRole("tabpanel").textContent).toBe("Yedi primitif");
    await user.keyboard("{ArrowDown}");
    expect(screen.getByRole("tab", { name: "Emsaller" }).getAttribute("aria-selected")).toBe(
      "true",
    );
    expect(screen.getByRole("tabpanel").textContent).toBe("Henüz emsal yok");
  });
});

describe("TileGrid", () => {
  it("moves and selects with arrows, opens with enter", async () => {
    const user = userEvent.setup();
    const onOpen = vi.fn();
    const onSelect = vi.fn();
    tr(
      <TileGrid label="Son projeler" onOpen={onOpen} onSelect={onSelect}>
        <Tile id="launch" name="Lansman filmi" media={<span />} meta="Kuzey · 10 sn" />
        <Tile id="feature" name="Paylaşım özelliği" media={<span />} />
      </TileGrid>,
    );
    await user.tab();
    // The row is named by its label and described by its meta; both are in the accessible name.
    expect(screen.getByRole("row", { name: /Lansman filmi/ })).toBe(document.activeElement);
    // Selection follows focus; a selected tile stays selected (space does not clear it).
    await user.keyboard("{ArrowRight}");
    expect(screen.getByRole("row", { name: /Paylaşım özelliği/ })).toBe(document.activeElement);
    expect(onSelect).toHaveBeenLastCalledWith("feature");
    await user.keyboard(" ");
    expect(onSelect).toHaveBeenLastCalledWith("feature");
    await user.keyboard("{Enter}");
    expect(onOpen).toHaveBeenCalledWith("feature");
  });

  it("renders its empty state instead of nothing", () => {
    tr(
      <TileGrid
        label="Emsaller"
        renderEmptyState={() => <EmptyState title="Beğendiğin bir video göster" />}
      >
        {[]}
      </TileGrid>,
    );
    expect(screen.getByRole("heading", { name: "Beğendiğin bir video göster" })).toBeTruthy();
  });
});

describe("Notice, Badge, Progress, Meter", () => {
  it("says a state in words and in a mark; an error is an alert", () => {
    tr(
      <>
        <Notice state="error">Render başarısız; 180 kredi iade edildi</Notice>
        <Notice state="ok">Kalite kapısı geçti</Notice>
        <Badge state="ok">L3</Badge>
      </>,
    );
    expect(screen.getByRole("alert").textContent).toContain("180 kredi iade edildi");
    expect(screen.getByRole("status").textContent).toBe("Kalite kapısı geçti");
    expect(screen.getByText("L3").getAttribute("data-state")).toBe("ok");
  });

  it("exposes progress and meter values to assistive technology", () => {
    tr(
      <>
        <Progress label="Master 4K" value={149} maxValue={240} valueText="149 / 240 kare" />
        <Progress label="Yönetmen düşünüyor" />
        <Meter label="Bu ay" value={1240} maxValue={3000} valueText="1.240 / 3.000 kredi" />
      </>,
    );
    const bars = screen.getAllByRole("progressbar");
    expect(bars[0]?.getAttribute("aria-valuetext")).toBe("149 / 240 kare");
    expect(bars[1]?.hasAttribute("aria-valuenow")).toBe(false);
    expect(screen.getByRole("meter").getAttribute("aria-valuetext")).toBe("1.240 / 3.000 kredi");
  });
});

describe("Table and Swatch", () => {
  it("has column headers and aligns numbers to the end", () => {
    tr(
      <Table
        label="Kullanım"
        columns={[
          { id: "step", label: "Adım" },
          { id: "credits", label: "Kredi", align: "end" },
        ]}
        rows={[{ id: "routes", cells: ["Rota üretimi", "40"] }]}
        footer={["Toplam", "40"]}
      />,
    );
    expect(screen.getByRole("columnheader", { name: "Kredi" }).getAttribute("data-align")).toBe(
      "end",
    );
    expect(screen.getByRole("table", { name: "Kullanım" })).toBeTruthy();
    expect(screen.getAllByRole("cell").at(-1)?.textContent).toBe("40");
  });

  it("reads a swatch by name and value", () => {
    tr(<Swatch color="#0e1726" name="Lacivert" value="#0e1726" size="l" />);
    expect(screen.getByRole("img", { name: "Lacivert #0e1726" })).toBeTruthy();
  });
});

function DialogHarness() {
  const [open, setOpen] = useState(false);
  return (
    <>
      <Button onPress={() => setOpen(true)}>Üretimi başlat</Button>
      <Dialog
        isOpen={open}
        onOpenChange={setOpen}
        title="Hikâye ve tempo tamam mı?"
        actions={
          <Button variant="primary" onPress={() => setOpen(false)}>
            Başlat
          </Button>
        }
      >
        Tahmini üretim 620 kredi.
      </Dialog>
    </>
  );
}

describe("Dialog", () => {
  it("opens from a button, is titled, and esc closes it and returns focus", async () => {
    const user = userEvent.setup();
    tr(<DialogHarness />);
    await user.tab();
    await user.keyboard("{Enter}");
    const dialog = await screen.findByRole("dialog", { name: "Hikâye ve tempo tamam mı?" });
    expect(dialog.textContent).toContain("620 kredi");
    await user.keyboard("{Escape}");
    await act(() => new Promise((r) => setTimeout(r, 400)));
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(document.activeElement?.textContent).toBe("Üretimi başlat");
  });
});

describe("DropZone and Link", () => {
  it("is labelled and offers the file picker as a button", async () => {
    const user = userEvent.setup();
    const onFiles = vi.fn();
    tr(
      <>
        <DropZone label="Logo, font ve marka rehberini buraya bırak" onFiles={onFiles} />
        <Link href="https://example.test/paylas">Paylaşım bağlantısı</Link>
      </>,
    );
    expect(screen.getByLabelText("Logo, font ve marka rehberini buraya bırak")).toBeTruthy();
    const pick = screen.getByRole("button", { name: "Dosya seç" });
    const input = document.querySelector("input[type=file]");
    expect(input).toBeTruthy();
    await user.tab();
    await user.tab();
    expect(pick).toBe(document.activeElement);
    expect(screen.getByRole("link", { name: "Paylaşım bağlantısı" }).getAttribute("href")).toBe(
      "https://example.test/paylas",
    );
  });
});

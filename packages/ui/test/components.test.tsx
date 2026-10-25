// Every component works from the keyboard alone and shows where focus is (tasarim-sistemi.md §8).
import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { I18nProvider } from "react-aria-components";
import { describe, expect, it, vi } from "vitest";
import {
  Avatar,
  Button,
  type CommandGroup,
  CommandPalette,
  Icon,
  IconButton,
  Kbd,
  LayerRow,
  List,
  Marker,
  Menu,
  MenuItem,
  MenuTrigger,
  Popover,
  Proof,
  SceneRow,
  SegmentedControl,
  Slider,
  StatusItem,
  Toggle,
  usePaletteShortcut,
  ValueField,
  VersionRow,
} from "../src/index";

const tr = (ui: React.ReactNode) => render(<I18nProvider locale="tr-TR">{ui}</I18nProvider>);

function SegmentHarness() {
  const [tab, setTab] = useState<"design" | "motion">("design");
  return (
    <SegmentedControl
      label="Sekme"
      segments={[
        { id: "design", label: "Tasarım" },
        { id: "motion", label: "Hareket" },
      ]}
      selected={tab}
      onChange={setTab}
    />
  );
}

const GROUPS: CommandGroup[] = [
  {
    id: "go",
    title: "Git",
    commands: [
      { id: "export", label: "Dışa aktar" },
      { id: "undo", label: "Geri al", shortcut: ["⌘", "Z"] },
    ],
  },
];

function PaletteHarness({ onAction }: { onAction: (id: unknown) => void }) {
  const [open, setOpen] = useState(false);
  usePaletteShortcut(() => setOpen(true));
  return (
    <>
      <Button>Odak</Button>
      <CommandPalette
        isOpen={open}
        onOpenChange={setOpen}
        groups={GROUPS}
        onAction={onAction}
        placeholder="Ara"
      />
    </>
  );
}

describe("Button", () => {
  it("is reached with tab, pressed with enter and space, and shows its focus ring", async () => {
    const user = userEvent.setup();
    const onPress = vi.fn();
    tr(<Button onPress={onPress}>Dışa aktar</Button>);
    await user.tab();
    const button = screen.getByRole("button", { name: "Dışa aktar" });
    expect(button).toBe(document.activeElement);
    expect(button.hasAttribute("data-focus-visible")).toBe(true);
    await user.keyboard("{Enter}");
    await user.keyboard(" ");
    expect(onPress).toHaveBeenCalledTimes(2);
  });

  it("keeps the label's case as written: sentence case, never uppercased", () => {
    tr(<Button variant="primary">Dışa aktar</Button>);
    expect(screen.getByRole("button").textContent).toBe("Dışa aktar");
  });
});

describe("IconButton", () => {
  it("has its label as name and shows it with the shortcut on keyboard focus", async () => {
    const user = userEvent.setup();
    tr(
      <IconButton label="Geri al" shortcut={["⌘", "Z"]}>
        <Icon name="undo" />
      </IconButton>,
    );
    await user.tab();
    expect(screen.getByRole("button", { name: "Geri al" })).toBe(document.activeElement);
    const tip = await screen.findByRole("tooltip");
    expect(tip.textContent).toContain("Geri al");
    expect(within(tip).getByLabelText("komut z")).toBeTruthy();
  });
});

describe("SegmentedControl", () => {
  it("moves with arrow keys and selects with space", async () => {
    const user = userEvent.setup();
    tr(<SegmentHarness />);
    await user.tab();
    expect(document.activeElement?.textContent).toBe("Tasarım");
    await user.keyboard("{ArrowRight}");
    expect(document.activeElement?.textContent).toBe("Hareket");
    await user.keyboard(" ");
    expect(screen.getByRole("radio", { name: "Hareket" }).getAttribute("aria-checked")).toBe(
      "true",
    );
    expect(screen.getByRole("radio", { name: "Tasarım" }).getAttribute("aria-checked")).toBe(
      "false",
    );
  });
});

describe("Toggle and Slider", () => {
  it("toggles with space", async () => {
    const user = userEvent.setup();
    const onChange = vi.fn();
    tr(<Toggle label="Vuruşa yapıştır" onChange={onChange} />);
    await user.tab();
    await user.keyboard(" ");
    expect(onChange).toHaveBeenCalledWith(true);
    expect(screen.getByRole("switch", { name: "Vuruşa yapıştır" })).toBeTruthy();
  });

  it("steps with arrow keys and shows the value in Turkish", async () => {
    const user = userEvent.setup();
    const onChange = vi.fn();
    tr(
      <Slider
        label="Opaklık"
        defaultValue={62}
        onChange={onChange}
        formatOptions={{ style: "unit", unit: "percent" }}
      />,
    );
    await user.tab();
    await user.keyboard("{ArrowRight}");
    expect(onChange).toHaveBeenLastCalledWith(63);
    expect(document.querySelector("output")?.textContent).toBe("%63");
  });
});

describe("ValueField", () => {
  it("steps with arrow keys and commits a typed value with enter", async () => {
    const user = userEvent.setup();
    const onChange = vi.fn();
    tr(<ValueField label="Süre" defaultValue={0.5} step={0.05} unit="sn" onChange={onChange} />);
    await user.tab();
    const input = screen.getByRole("textbox", { name: "Süre" });
    expect(input).toBe(document.activeElement);
    await user.keyboard("{ArrowUp}");
    expect(onChange).toHaveBeenLastCalledWith(0.55);
    await user.clear(input);
    await user.type(input, "0,8{Enter}");
    expect(onChange).toHaveBeenLastCalledWith(0.8);
  });

  it("does not group digits: a value reads as typed", () => {
    tr(<ValueField label="x" defaultValue={1284} />);
    expect((screen.getByRole("textbox") as HTMLInputElement).value).toBe("1284");
  });

  it("scrubs from the label; under reduced motion each step lands at once", () => {
    document.documentElement.dataset.motion = "reduced";
    const onChange = vi.fn();
    tr(<ValueField label="Döndürme" defaultValue={0} onChange={onChange} />);
    const label = screen.getByText("Döndürme");
    label.setPointerCapture = () => {};
    act(() => {
      label.dispatchEvent(
        new PointerEvent("pointerdown", { bubbles: true, button: 0, pointerId: 1, clientX: 100 }),
      );
      label.dispatchEvent(
        new PointerEvent("pointermove", { bubbles: true, pointerId: 1, clientX: 120 }),
      );
    });
    // 20 px at 2 px a step is 10 steps.
    expect(onChange).toHaveBeenLastCalledWith(10);
    act(() => {
      label.dispatchEvent(
        new PointerEvent("pointermove", {
          bubbles: true,
          pointerId: 1,
          clientX: 120,
          shiftKey: true,
        }),
      );
    });
    expect(onChange).toHaveBeenLastCalledWith(100);
  });

  it("follows the pointer on motion.drag and comes to rest exactly on the target", async () => {
    document.documentElement.dataset.motion = "full";
    const values: number[] = [];
    tr(<ValueField label="Döndürme" defaultValue={0} onChange={(v) => values.push(v)} />);
    const label = screen.getByText("Döndürme");
    label.setPointerCapture = () => {};
    act(() => {
      label.dispatchEvent(
        new PointerEvent("pointerdown", { bubbles: true, button: 0, pointerId: 1, clientX: 0 }),
      );
      label.dispatchEvent(
        new PointerEvent("pointermove", { bubbles: true, pointerId: 1, clientX: 100 }),
      );
    });
    await act(() => new Promise((r) => setTimeout(r, 600)));
    expect(values.length).toBeGreaterThan(2);
    expect(values[0]).toBeLessThan(50);
    expect(values.at(-1)).toBe(50);
    expect(values.every((v) => Number.isInteger(v))).toBe(true);
  });
});

describe("Menu", () => {
  it("opens from the keyboard, moves with arrows, runs with enter and returns focus", async () => {
    const user = userEvent.setup();
    const onAction = vi.fn();
    tr(
      <MenuTrigger>
        <Button>Görünüm</Button>
        <Popover>
          <Menu onAction={onAction}>
            <MenuItem id="checker">Dama</MenuItem>
            <MenuItem id="black" shortcut={["⌘", "B"]}>
              Siyah
            </MenuItem>
          </Menu>
        </Popover>
      </MenuTrigger>,
    );
    await user.tab();
    await user.keyboard("{ArrowDown}");
    const menu = await screen.findByRole("menu");
    // happy-dom leaves focus on the popover where a browser moves it to the first item (checked
    // in the gallery); start from the menu so the rest is the browser's path.
    if (!menu.contains(document.activeElement)) act(() => menu.focus());
    expect(document.activeElement?.textContent).toBe("Dama");
    await user.keyboard("{ArrowDown}");
    expect(document.activeElement?.textContent).toContain("Siyah");
    await user.keyboard("{Enter}");
    expect(onAction.mock.calls[0]?.[0]).toBe("black");
  });

  it("closes with esc and gives focus back to its trigger", async () => {
    const user = userEvent.setup();
    tr(
      <MenuTrigger>
        <Button>Görünüm</Button>
        <Popover>
          <Menu>
            <MenuItem id="a">Dama</MenuItem>
          </Menu>
        </Popover>
      </MenuTrigger>,
    );
    await user.tab();
    await user.keyboard("{Enter}");
    await screen.findByRole("menu");
    await user.keyboard("{Escape}");
    expect(document.activeElement?.textContent).toContain("Görünüm");
  });
});

describe("List", () => {
  it("moves the selection with arrow keys", async () => {
    const user = userEvent.setup();
    const onSelect = vi.fn();
    tr(
      <List aria-label="Katmanlar" onSelect={onSelect}>
        <LayerRow id="title" name="Başlık" type="text" />
        <LayerRow id="card" name="Ürün kartı" type="shape" />
      </List>,
    );
    await user.tab();
    await user.keyboard("{ArrowDown}");
    expect(onSelect).toHaveBeenLastCalledWith("card");
    expect(screen.getByRole("option", { name: "Ürün kartı" }).getAttribute("aria-selected")).toBe(
      "true",
    );
  });

  it("names a scene row by its name", () => {
    tr(
      <List aria-label="Sahneler">
        <SceneRow id="open" name="Açılış" span="0:00 – 0:02" thumbnail={<span />} />
      </List>,
    );
    expect(screen.getByRole("option", { name: "Açılış" })).toBeTruthy();
  });

  it("names a version row by its name and marks the current state", () => {
    tr(
      <List aria-label="Sürümler">
        <VersionRow id="ilk" name="ilk" meta="kayıt 1" current />
        <VersionRow id="sürüm 2" name="sürüm 2" meta="kayıt 7" />
      </List>,
    );
    expect(screen.getByRole("option", { name: "ilk" })).toBeTruthy();
    expect(screen.getAllByRole("img", { name: "şimdiki durum" })).toHaveLength(1);
  });
});

describe("People and marks", () => {
  it("reads an avatar by name and a marker by kind; the tooltip says the rest", async () => {
    const user = userEvent.setup();
    tr(
      <>
        <Avatar person={{ name: "Ece", color: 1 }} />
        <Marker kind="warning" message="Logo vuruştan 133 ms önce giriyor." />
        <Marker
          kind="comment"
          author={{ name: "Ece", color: 1 }}
          message="Kart biraz daha geç gelsin."
        />
      </>,
    );
    expect(screen.getByRole("img", { name: "Ece" }).textContent).toBe("E");
    await user.tab();
    expect(screen.getByRole("button", { name: "Uyarı" })).toBe(document.activeElement);
    expect((await screen.findByRole("tooltip")).textContent).toContain("133 ms");
    await user.tab();
    expect(screen.getByRole("button", { name: "Yorum: Ece" })).toBe(document.activeElement);
  });

  it("speaks key symbols by name", () => {
    tr(<Kbd keys={["⌘", "⇧", "K"]} />);
    expect(screen.getByLabelText("komut shift k").textContent).toBe("⌘⇧K");
  });
});

describe("CommandPalette", () => {
  it("opens on ⌘K, filters as you type, runs with enter and closes", async () => {
    const user = userEvent.setup();
    const onAction = vi.fn();
    tr(<PaletteHarness onAction={onAction} />);
    await user.keyboard("{Meta>}k{/Meta}");
    const query = await screen.findByRole("searchbox", { name: "Komut ara" });
    // A browser focuses the query on open (checked in the gallery); happy-dom leaves focus on
    // the dialog, so put it where the browser does.
    if (document.activeElement !== query) act(() => query.focus());
    await user.keyboard("geri");
    expect(screen.queryByText("Dışa aktar")).toBeNull();
    await user.keyboard("{Enter}");
    expect(onAction).toHaveBeenCalledWith("undo");
  });

  it("closes with esc", async () => {
    const user = userEvent.setup();
    tr(<PaletteHarness onAction={() => {}} />);
    await user.keyboard("{Meta>}k{/Meta}");
    await screen.findByRole("dialog");
    await user.keyboard("{Escape}");
    await act(() => new Promise((r) => setTimeout(r, 400)));
    expect(screen.queryByRole("dialog")).toBeNull();
  });
});

describe("Proof", () => {
  it("states the proof with Turkish numbers", () => {
    tr(<Proof changed={21} unchanged={1240} mismatched={0} onUndo={() => {}} />);
    const status = screen.getByRole("status");
    expect(status.textContent).toContain("21 kare değişti · kalan 1.240 kare aynı, hash eşit");
    expect(status.getAttribute("data-state")).toBe("ok");
    expect(screen.getByRole("button", { name: "Geri al" })).toBeTruthy();
  });

  it("says a failed proof in words, not only in color", () => {
    tr(<Proof changed={21} unchanged={216} mismatched={3} />);
    const status = screen.getByRole("status");
    expect(status.getAttribute("data-state")).toBe("error");
    expect(status.textContent).toContain("kapsam dışında 3 karenin hash'i farklı");
    expect(screen.getByRole("img", { name: "hata" }).getAttribute("data-icon")).toBe("error");
  });
});

describe("StatusItem", () => {
  it("gives each state its own shape and name, not only its color", () => {
    tr(
      <>
        <StatusItem state="ok">kaydedildi</StatusItem>
        <StatusItem state="warn">library_token</StatusItem>
        <StatusItem state="error">kare çizilemedi</StatusItem>
        <StatusItem>kare 12</StatusItem>
      </>,
    );
    const shapes = ["doğrulandı", "uyarı", "hata"].map((name) =>
      screen.getByRole("img", { name }).getAttribute("data-icon"),
    );
    expect(shapes).toEqual(["check", "warning", "error"]);
    expect(screen.getAllByRole("img")).toHaveLength(3);
  });
});

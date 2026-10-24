// The command palette (⌘K): every action is reachable from here (tasarim-sistemi.md §2.10).
// Over the canvas it is native (ADR 0019 rule 4); this is the panel version, for the home
// screen, the brand center and any window without a canvas.
import { type ReactNode, useEffect } from "react";
import {
  Autocomplete,
  Collection,
  Dialog,
  Header,
  Input,
  type Key,
  Menu,
  MenuItem,
  MenuSection,
  Modal,
  ModalOverlay,
  SearchField,
  useFilter,
} from "react-aria-components";
import { Icon } from "./icons";
import { Kbd } from "./overlays";

/** One command. */
export interface Command {
  readonly id: Key;
  /** Sentence case; also what the query matches. */
  readonly label: string;
  readonly icon?: ReactNode;
  /** Letter shortcuts are shown here, never on a label. */
  readonly shortcut?: readonly string[];
}

/** A titled group of commands, e.g. "Öneriler" or "Git". */
export interface CommandGroup {
  readonly id: Key;
  readonly title: string;
  readonly commands: readonly Command[];
}

/** Props of {@link CommandPalette}. */
export interface CommandPaletteProps {
  readonly isOpen: boolean;
  readonly onOpenChange: (isOpen: boolean) => void;
  readonly groups: readonly CommandGroup[];
  readonly onAction: (id: Key) => void;
  /** The query's placeholder, in sentence case. */
  readonly placeholder: string;
  /** Every change of the query; a screen adds a command built from it, e.g. "Yönetmene sor: …". */
  readonly onQueryChange?: (query: string) => void;
}

/** Opens the palette on ⌘K (Ctrl K off the Mac). */
export function usePaletteShortcut(open: () => void) {
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && !e.altKey && e.key.toLowerCase() === "k") {
        e.preventDefault();
        open();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [open]);
}

/**
 * A 560 px palette on `raised` with `radius.2xl` over a `scrim`; it opens with `motion.quick`.
 * Typing filters; ↑↓ move, ↵ runs, esc closes. The footer says so.
 */
export function CommandPalette({
  isOpen,
  onOpenChange,
  groups,
  onAction,
  placeholder,
  onQueryChange,
}: CommandPaletteProps) {
  const { contains } = useFilter({ sensitivity: "base" });
  return (
    <ModalOverlay className="ui-scrim" isOpen={isOpen} onOpenChange={onOpenChange} isDismissable>
      <Modal className="ui-palette">
        <Dialog className="ui-palette-dialog" aria-label="Komut paleti">
          {({ close }) => (
            <Autocomplete filter={contains}>
              <SearchField
                className="ui-palette-query"
                aria-label="Komut ara"
                autoFocus
                {...(onQueryChange ? { onChange: onQueryChange } : {})}
              >
                <Icon name="search" />
                <Input placeholder={placeholder} />
              </SearchField>
              <Menu
                className="ui-palette-list"
                items={groups}
                onAction={(id) => {
                  onAction(id);
                  close();
                }}
                renderEmptyState={() => <div className="ui-palette-empty">Sonuç yok</div>}
              >
                {(group) => (
                  <MenuSection id={group.id} className="ui-palette-group">
                    <Header className="ui-menu-header">{group.title}</Header>
                    <Collection items={group.commands}>
                      {(c) => (
                        <MenuItem id={c.id} textValue={c.label} className="ui-palette-item">
                          {c.icon}
                          <span className="ui-menu-label">{c.label}</span>
                          {c.shortcut ? <Kbd keys={c.shortcut} /> : null}
                        </MenuItem>
                      )}
                    </Collection>
                  </MenuSection>
                )}
              </Menu>
              <footer className="ui-palette-foot" aria-hidden="true">
                <span>
                  <Kbd keys={["↑", "↓"]} /> gez
                </span>
                <span>
                  <Kbd keys={["↵"]} /> seç
                </span>
                <span>
                  <Kbd keys={["esc"]} /> kapat
                </span>
              </footer>
            </Autocomplete>
          )}
        </Dialog>
      </Modal>
    </ModalOverlay>
  );
}

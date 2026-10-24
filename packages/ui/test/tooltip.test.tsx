// Its own file: React Aria keeps tooltips "warm" across a module, and this test needs them cold.
import { motion } from "@atelier/tokens";
import { act, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import { Icon, IconButton } from "../src/index";

it("waits motion.hint before a hover tooltip, not the framework's delay", async () => {
  const user = userEvent.setup();
  render(
    <>
      <span>Dış</span>
      <IconButton label="Oynat">
        <Icon name="play" />
      </IconButton>
    </>,
  );
  // A pointer was used before, as in the app; React Aria opens hover tooltips only then.
  await user.click(screen.getByText("Dış"));
  await user.hover(screen.getByRole("button", { name: "Oynat" }));
  await act(() => new Promise((r) => setTimeout(r, motion.hint.ms - 100)));
  expect(screen.queryByRole("tooltip")).toBeNull();
  await act(() => new Promise((r) => setTimeout(r, 200)));
  expect(screen.getByRole("tooltip").textContent).toContain("Oynat");
});

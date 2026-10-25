/**
 * Rest and hover shapes of the button icons. Each pair shares its path commands, so Motion morphs
 * one into the other instead of jumping (test/icons.test.ts).
 */
export const ICON_PATHS = {
  download: [
    { rest: "M8 2.75V9.25", hover: "M8 5.25V11.75" },
    { rest: "M5 6.75L8 9.75L11 6.75", hover: "M5 9.25L8 12.25L11 9.25" },
    { rest: "M2.75 10.25V13.25H13.25V10.25", hover: "M2.75 8.25V13.25H13.25V8.25" },
  ],
  /** Onward: the arrow steps forward and its shaft draws out behind it. */
  arrow: [
    { rest: "M3.25 8H11.75", hover: "M3.25 8H13.25" },
    { rest: "M8.25 4.5L11.75 8L8.25 11.5", hover: "M9.75 4.5L13.25 8L9.75 11.5" },
  ],
} as const;

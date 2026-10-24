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
} as const;

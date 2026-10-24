// Prints the experiment's table (docs/a4.0-sdk-deney-raporu.md §3) as Markdown.
//
//   node experiment/measure.ts

import { measure, type Row, total } from "./density.ts";

const rows = await measure();
const ratio = (a: number, b: number) => (a / b).toFixed(2).replace(".", ",");
const line = (label: string, r: Omit<Row, "name">) =>
  `| ${label} | ${r.rawBytes} | ${r.rawCompactBytes} | ${r.sdkBytes} | ${ratio(r.rawBytes, r.sdkBytes)} / ${ratio(r.rawCompactBytes, r.sdkBytes)} | ${r.rawTokens} | ${r.rawCompactTokens} | ${r.sdkTokens} | ${ratio(r.rawTokens, r.sdkTokens)} / ${ratio(r.rawCompactTokens, r.sdkTokens)} |`;
const lines = [
  "| Belge | Ham, okunur (bayt) | Ham, sıkışık (bayt) | SDK (bayt) | Bayt oranı okunur / sıkışık | Ham, okunur (token) | Ham, sıkışık (token) | SDK (token) | Token oranı okunur / sıkışık |",
  "|---|---|---|---|---|---|---|---|---|",
  ...rows.map((r) => line(r.name, r)),
  line("**Toplam**", {
    rawBytes: total(rows, "rawBytes"),
    rawCompactBytes: total(rows, "rawCompactBytes"),
    rawTokens: total(rows, "rawTokens"),
    rawCompactTokens: total(rows, "rawCompactTokens"),
    sdkBytes: total(rows, "sdkBytes"),
    sdkTokens: total(rows, "sdkTokens"),
  }),
];
process.stdout.write(`${lines.join("\n")}\n`);

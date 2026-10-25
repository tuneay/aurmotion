/**
 * Questions a buyer asks before paying, each answered from the decision or flow it rests on.
 * `source` points at that document; "draft" marks an answer that waits on the founder.
 */
export interface Question {
  readonly q: string;
  readonly a: string;
  readonly source: string;
}

export const questions: readonly Question[] = [
  {
    q: "What is a credit?",
    a: "The one unit a film spends. Routes and animatics cost little; production and the final render cost the most. Before any expensive step you see the estimate, and only what the step really used is charged.",
    source: "docs/adr/0010-kredi-tabanli-fiyat.md",
  },
  {
    q: "What doesn't cost credits?",
    a: "Direct edits, previews, comments and sharing are always free.",
    source: "docs/adr/0010-kredi-tabanli-fiyat.md",
  },
  {
    q: "What if a render fails?",
    a: "If it fails on our side, its credits come back automatically. Every film shows which step spent what.",
    source: "docs/urun-akisi.md §12",
  },
  {
    q: "Do I need to know motion design?",
    a: "No. There's no timeline to learn first: start from your brand and a sentence. When you want control, click any moment and say what to change, or move it by hand.",
    source: "docs/urun-akisi.md §5",
  },
  {
    q: "Will it use my brand's fonts?",
    a: "It reads your colors, type, logo and tone, and asks before it uses a font it can't license.",
    source: "docs/urun-akisi.md §3 A1",
  },
  {
    q: "Is it only for Mac?",
    a: "You make films in the Mac app and review them anywhere in the browser. Windows comes in a later release.",
    source: "docs/urun-akisi.md §13",
  },
  {
    q: "Can I cancel anytime?",
    a: "Yes. Your plan runs to the end of the period you paid for, and your films stay yours to export.",
    source: "draft",
  },
];

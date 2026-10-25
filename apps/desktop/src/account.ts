// The account as the panels say it (ADR 0079): the role in Turkish and the person's color.
// Pure, so it is tested without the bridge.
import type { AccountView } from "@atelier/types/desktop";
import type { PersonColor } from "@atelier/ui";

/** The roles' names (urun-akisi.md §7); an unknown slug is shown as it is. */
export function memberRoleName(role: string): string {
  switch (role) {
    case "owner":
      return "sahip";
    case "editor":
      return "editör";
    case "commenter":
      return "yorumcu";
    default:
      return role;
  }
}

/** One of the six collaborator colors, the same for a person on every launch. */
export function personColor(email: string): PersonColor {
  let sum = 0;
  for (const c of email) sum += c.codePointAt(0) ?? 0;
  return ((sum % 6) + 1) as PersonColor;
}

/** The status bar's word for the cloud, if it has one: offline or a failed sign in. */
export function cloudStatus(
  account: AccountView,
): { readonly text: string; readonly detail: string; readonly error: boolean } | null {
  if (account.state === "offline") {
    return {
      text: "çevrimdışı",
      detail: "Buluta ulaşılamıyor; oturum saklı, bağlantı gelince yeniden denenir.",
      error: false,
    };
  }
  if (account.state === "signed_out" && account.problem) {
    return { text: account.problem.text, detail: account.problem.detail, error: true };
  }
  return null;
}

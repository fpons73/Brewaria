/** Keyboard shortcuts of 05-UI-UX §5 (`Esc` is handled by each dialog). */
export type ShortcutAction = "search" | "newBeer" | "newItem" | "import" | "backup";

export const SHORTCUT_KEYS: Record<ShortcutAction, string> = {
  search: "Control+K",
  newBeer: "Control+N",
  newItem: "Control+Shift+N",
  import: "Control+I",
  backup: "Control+B",
};

type KeyLike = Pick<KeyboardEvent, "key" | "ctrlKey" | "metaKey" | "shiftKey" | "altKey">;

export function matchShortcut(event: KeyLike): ShortcutAction | null {
  if (!(event.ctrlKey || event.metaKey) || event.altKey) return null;
  switch (event.key.toLowerCase()) {
    case "k":
      return event.shiftKey ? null : "search";
    case "n":
      return event.shiftKey ? "newItem" : "newBeer";
    case "i":
      return event.shiftKey ? null : "import";
    case "b":
      return event.shiftKey ? null : "backup";
    default:
      return null;
  }
}

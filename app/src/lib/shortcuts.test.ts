import { describe, expect, it } from "vitest";

import { matchShortcut } from "@/lib/shortcuts";

const key = (k: string, mods: Partial<{ ctrl: boolean; shift: boolean; alt: boolean; meta: boolean }> = {}) => ({
  key: k,
  ctrlKey: mods.ctrl ?? true,
  shiftKey: mods.shift ?? false,
  altKey: mods.alt ?? false,
  metaKey: mods.meta ?? false,
});

describe("matchShortcut (T6.7)", () => {
  it("maps the shortcuts of 05-UI-UX §5", () => {
    expect(matchShortcut(key("k"))).toBe("search");
    expect(matchShortcut(key("n"))).toBe("newBeer");
    expect(matchShortcut(key("N", { shift: true }))).toBe("newItem");
    expect(matchShortcut(key("i"))).toBe("import");
    expect(matchShortcut(key("B"))).toBe("backup");
  });

  it("ignores plain keys, Alt combinations and unknown keys", () => {
    expect(matchShortcut(key("k", { ctrl: false }))).toBeNull();
    expect(matchShortcut(key("k", { alt: true }))).toBeNull();
    expect(matchShortcut(key("x"))).toBeNull();
    expect(matchShortcut(key("Escape"))).toBeNull();
  });
});

import { describe, expect, it } from "vitest";
import { contentTitle } from "./views/main-view";
import { isEscapeKey } from "./views/secondary-view";
import { copySelectedContent, copySelectedGroups, filterEntries, filterRemoved, formatShortcutForDisplay, hotkeyFromKeyboardEvent, isCopySelectionShortcut, normalizeShortcut, ruleValueIsValid, selectIdsByPointer, shouldHandleGlobalShortcut, shortcutsMatch, toggleSelectedId, validateShortcut } from "./state";

describe("clipboard list filtering", () => {
  it("matches content case-insensitively and preserves order", () => {
    const result = filterEntries(
      [{ content: "Deploy API" }, { content: "Readme" }, { content: "API token" }],
      "api",
    );
    expect(result.map((entry) => entry.content)).toEqual(["Deploy API", "API token"]);
  });
});

describe("settings and recycle bin state", () => {
  it("recognizes Escape for closing the QR lightbox", () => {
    expect(isEscapeKey({ key: "Escape" })).toBe(true);
    expect(isEscapeKey({ key: "Enter" })).toBe(false);
  });

  it("searches removed content and reason", () => {
    const result = filterRemoved([{ content: "API key", reason: "manual delete" } as never], "manual");
    expect(result).toHaveLength(1);
  });

  it("requires a positive integer rule value", () => {
    expect(ruleValueIsValid("threshold", 3)).toBe(true);
    expect(ruleValueIsValid("top_n", 0)).toBe(false);
  });

  it("toggles selected history ids without duplicates", () => {
    expect(toggleSelectedId([], 4)).toEqual([4]);
    expect(toggleSelectedId([4, 7], 4)).toEqual([7]);
    expect(toggleSelectedId([4, 7], 9)).toEqual([4, 7, 9]);
  });

  it("copies selected entries in their current list order", () => {
    expect(copySelectedContent([{ id: 1, content: "first" }, { id: 2, content: "second" }, { id: 3, content: "third" }], [3, 1])).toBe("first\nthird");
  });

  it("combines selected content from both panels", () => {
    expect(copySelectedGroups([
      { entries: [{ id: 1, content: "history" }], selectedIds: [1] },
      { entries: [{ id: 2, content: "frequent" }], selectedIds: [2] },
    ])).toBe("history\nfrequent");
  });

  it("supports single, ctrl, and shift selection", () => {
    const order = [1, 2, 3, 4, 5];
    expect(selectIdsByPointer(order, [2, 3], 5, { ctrlKey: false, metaKey: false, shiftKey: false })).toEqual([5]);
    expect(selectIdsByPointer(order, [2, 3], 5, { ctrlKey: true, metaKey: false, shiftKey: false })).toEqual([2, 3, 5]);
    expect(selectIdsByPointer(order, [2], 5, { ctrlKey: false, metaKey: false, shiftKey: true })).toEqual([2, 3, 4, 5]);
  });

  it("recognizes copy shortcuts on both Windows and macOS", () => {
    expect(isCopySelectionShortcut({ key: "c", ctrlKey: true, metaKey: false })).toBe(true);
    expect(isCopySelectionShortcut({ key: "c", ctrlKey: false, metaKey: true })).toBe(true);
    expect(isCopySelectionShortcut({ key: "c", ctrlKey: false, metaKey: false })).toBe(false);
  });

  it("does not handle global shortcuts while settings are open", () => {
    expect(shouldHandleGlobalShortcut(true)).toBe(false);
    expect(shouldHandleGlobalShortcut(false)).toBe(true);
  });

  it("validates shortcuts and normalizes platform-neutral modifiers", () => {
    expect(validateShortcut("Ctrl+Shift+V")).toEqual({ valid: true, message: "" });
    expect(validateShortcut("Ctrl+Shift").valid).toBe(false);
    expect(validateShortcut("Ctrl+Ctrl+V").valid).toBe(false);
    expect(normalizeShortcut("Ctrl+Shift+V")).toBe("Control+Shift+V");
  });

  it("matches Tauri's canonical Ctrl shortcut event with the saved shortcut", () => {
    expect(shortcutsMatch("control+shift+KeyB", "Control+Shift+B")).toBe(true);
  });

  it("shows platform-neutral shortcuts with platform-specific modifiers", () => {
    expect(formatShortcutForDisplay("CommandOrControl+Alt+C", "windows")).toBe("Ctrl+Alt+C");
    expect(formatShortcutForDisplay("CommandOrControl+Alt+C", "macos")).toBe("Command+Option+C");
  });

  it("keeps a physical Control modifier after saving and reloading on macOS", () => {
    const recorded = hotkeyFromKeyboardEvent({ key: "v", ctrlKey: true, shiftKey: false, altKey: false, metaKey: false });
    expect(recorded).toBe("Control+V");
    expect(validateShortcut(recorded ?? "")).toEqual({ valid: true, message: "" });
    expect(normalizeShortcut(recorded ?? "")).toBe("Control+V");
    expect(formatShortcutForDisplay(normalizeShortcut(recorded ?? ""), "macos")).toBe("Control+V");
  });

  it("keeps both Control and Command when saving a combined macOS shortcut", () => {
    const recorded = hotkeyFromKeyboardEvent({ key: "c", ctrlKey: true, shiftKey: false, altKey: false, metaKey: true });
    const displayed = formatShortcutForDisplay(recorded ?? "", "macos");
    expect(normalizeShortcut(displayed)).toBe("Control+Command+C");
    expect(formatShortcutForDisplay(normalizeShortcut(displayed), "macos")).toBe("Control+Command+C");
  });

  it("uses platform-specific names for the Control modifier", () => {
    expect(formatShortcutForDisplay("Control+Command+C", "macos")).toBe("Control+Command+C");
    expect(formatShortcutForDisplay("Control+Command+C", "windows")).toBe("Ctrl+Win+C");
  });

  it("records a keyboard shortcut in a readable order", () => {
    expect(hotkeyFromKeyboardEvent({ key: "c", ctrlKey: true, shiftKey: true, altKey: false, metaKey: false })).toBe("Control+Shift+C");
    expect(hotkeyFromKeyboardEvent({ key: "F5", ctrlKey: false, shiftKey: false, altKey: true, metaKey: false })).toBe("Alt+F5");
    expect(hotkeyFromKeyboardEvent({ key: "Shift", ctrlKey: false, shiftKey: true, altKey: false, metaKey: false })).toBeNull();
  });

  it("escapes complete content for hover preview", () => {
    expect(contentTitle(`A <B> & \"quoted\"`)).toBe("A &lt;B&gt; &amp; &quot;quoted&quot;");
  });
});

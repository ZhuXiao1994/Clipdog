import type { ClipboardEntry } from "./types";
export function filterEntries<T extends Pick<ClipboardEntry, "content">>(entries: T[], query: string): T[] {
  const normalized = query.trim().toLocaleLowerCase();
  return normalized ? entries.filter((entry) => entry.content.toLocaleLowerCase().includes(normalized)) : entries;
}

export function filterRemoved<T extends { content: string; reason: string }>(entries: T[], query: string): T[] {
  const normalized = query.trim().toLocaleLowerCase();
  return normalized ? entries.filter((entry) => `${entry.content} ${entry.reason}`.toLocaleLowerCase().includes(normalized)) : entries;
}

export function ruleValueIsValid(method: "threshold" | "top_n", value: number | null): boolean {
  return Number.isInteger(value) && (value ?? 0) > 0 && (method === "threshold" || method === "top_n");
}

export function toggleSelectedId(selected: number[], id: number): number[] {
  return selected.includes(id) ? selected.filter((selectedId) => selectedId !== id) : [...selected, id];
}

export function selectIdsByPointer(order: number[], selected: number[], id: number, modifiers: Pick<MouseEvent, "ctrlKey" | "metaKey" | "shiftKey">): number[] {
  const index = order.indexOf(id);
  if (index < 0) return selected;
  if (modifiers.shiftKey && selected.length) {
    const anchor = order.indexOf(selected[selected.length - 1]);
    if (anchor >= 0) {
      const start = Math.min(anchor, index);
      const end = Math.max(anchor, index);
      return order.slice(start, end + 1);
    }
  }
  if (modifiers.ctrlKey || modifiers.metaKey) return toggleSelectedId(selected, id);
  return [id];
}

export function copySelectedContent<T extends { id: number; content: string }>(entries: T[], selectedIds: number[]): string {
  return entries.filter((entry) => selectedIds.includes(entry.id)).map((entry) => entry.content).join("\n");
}

export function copySelectedGroups<T extends { id: number; content: string }>(groups: Array<{ entries: T[]; selectedIds: number[] }>): string {
  return groups.map((group) => copySelectedContent(group.entries, group.selectedIds)).filter(Boolean).join("\n");
}

export function isCopySelectionShortcut(event: Pick<KeyboardEvent, "key" | "ctrlKey" | "metaKey">): boolean {
  return event.key.toLowerCase() === "c" && (event.ctrlKey || event.metaKey);
}

export function shouldHandleGlobalShortcut(settingsOpen: boolean): boolean {
  return !settingsOpen;
}

export function validateShortcut(value: string): { valid: boolean; message: string } {
  const parts = value.split("+").map((part) => part.trim()).filter(Boolean);
  if (!parts.length) return { valid: true, message: "" };
  if (parts.length < 2) return { valid: false, message: "快捷键至少需要一个修饰键和一个按键。" };
  const normalized = parts.map((part) => part.toLowerCase());
  if (new Set(normalized).size !== normalized.length) return { valid: false, message: "快捷键不能包含重复按键。" };
  const modifiers = new Set(["ctrl", "control", "command", "cmd", "commandorcontrol", "cmdorcontrol", "commandorctrl", "cmdorctrl", "win", "windows", "meta", "super", "shift", "alt", "option"]);
  const keyParts = normalized.filter((part) => !modifiers.has(part));
  if (keyParts.length !== 1) return { valid: false, message: "快捷键只能包含一个主按键。" };
  if (!parts.some((part) => modifiers.has(part.toLowerCase()))) return { valid: false, message: "快捷键必须包含修饰键。" };
  if (!/^[a-z0-9]$/i.test(keyParts[0]) && !/^f(?:[1-9]|1[0-2])$/i.test(keyParts[0])) return { valid: false, message: "主按键必须是字母、数字或 F1-F12。" };
  return { valid: true, message: "" };
}

export function normalizeShortcut(value: string): string {
  const parts = value.split("+").map((part) => part.trim()).filter(Boolean);
  const modifiers = new Set(["CommandOrControl", "Control", "Command", "Shift", "Alt"]);
  const normalized = parts.map((part) => {
    const lower = part.toLowerCase();
    if (["ctrl", "control"].includes(lower)) return "Control";
    if (["cmd", "command", "win", "windows", "meta", "super"].includes(lower)) return "Command";
    if (["commandorcontrol", "cmdorcontrol", "commandorctrl", "cmdorctrl"].includes(lower)) return "CommandOrControl";
    if (["shift"].includes(lower)) return "Shift";
    if (["alt", "option"].includes(lower)) return "Alt";
    if (/^key[a-z]$/i.test(part)) return part.slice(-1).toUpperCase();
    if (/^digit[0-9]$/i.test(part)) return part.slice(-1);
    return `${lower.charAt(0).toUpperCase()}${lower.slice(1)}`;
  });
  const key = normalized.find((part) => !modifiers.has(part));
  return ["CommandOrControl", "Control", "Command", "Shift", "Alt"].filter((modifier) => normalized.includes(modifier)).concat(key ? [key] : []).join("+");
}

export function shortcutsMatch(actual: string, configured: string): boolean {
  return normalizeShortcut(actual) === normalizeShortcut(configured);
}

export type ShortcutPlatform = "macos" | "windows";

export function formatShortcutForDisplay(value: string, platform: ShortcutPlatform): string {
  const labels = platform === "macos"
    ? { CommandOrControl: "Command", Control: "Control", Command: "Command", Alt: "Option" }
    : { CommandOrControl: "Ctrl", Control: "Ctrl", Command: "Win", Alt: "Alt" };
  return normalizeShortcut(value).split("+").map((part) => labels[part as keyof typeof labels] ?? part).join("+");
}

export function hotkeyFromKeyboardEvent(event: Pick<KeyboardEvent, "key" | "ctrlKey" | "shiftKey" | "altKey" | "metaKey">): string | null {
  const modifiers = [event.ctrlKey ? "Control" : "", event.metaKey ? "Command" : "", event.shiftKey ? "Shift" : "", event.altKey ? "Alt" : ""].filter(Boolean);
  if (["Control", "Shift", "Alt", "Meta", "OS", "Command"].includes(event.key)) return null;
  const key = event.key === " " ? "Space" : event.key.length === 1 ? event.key.toUpperCase() : event.key;
  return [...modifiers, key].join("+");
}

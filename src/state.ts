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

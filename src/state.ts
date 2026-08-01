import type { ClipboardEntry } from "./types";
export function filterEntries<T extends Pick<ClipboardEntry, "content">>(entries: T[], query: string): T[] {
  const normalized = query.trim().toLocaleLowerCase();
  return normalized ? entries.filter((entry) => entry.content.toLocaleLowerCase().includes(normalized)) : entries;
}

export type ClipboardEntry = { id: number; content: string; content_hash: string; created_at: string; updated_at: string };
export type PinnedEntry = ClipboardEntry & { source: string; sort_order: number };
export type RemovedEntry = ClipboardEntry & { pinned_at: string; removed_at: string; reason: string };
export type AutoRule = { id: number; enabled: boolean; period: "daily" | "weekly" | "monthly"; method: "threshold" | "top_n"; threshold: number | null; top_n: number | null };
export type AppState = { selectedDate: string; historyQuery: string; pinnedQuery: string; history: ClipboardEntry[]; pinned: PinnedEntry[]; selectedHistory: number[]; selectedPinned: number[]; selectionMode: "checkbox" | "shortcut"; monitoring: boolean; statusMessage: string };

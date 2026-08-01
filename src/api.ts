import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { ClipboardEntry, PinnedEntry, RemovedEntry } from "./types";
export const api = {
  listHistory: (date: string, query: string) => invoke<ClipboardEntry[]>("list_history", { date, query }),
  listPinned: (query: string) => invoke<PinnedEntry[]>("list_pinned", { query }),
  listRemoved: (query: string) => invoke<RemovedEntry[]>("list_removed", { query }),
  createPinned: (content: string) => invoke<number>("create_pinned", { content, createdAt: new Date().toISOString() }),
  deletePinned: (id: number) => invoke<void>("delete_pinned", { id }),
  restoreRemoved: (id: number) => invoke<void>("restore_removed", { id }),
  setMonitoring: (enabled: boolean) => invoke<{ enabled: boolean }>("set_monitoring", { enabled }),
  copyText: (content: string) => invoke<void>("copy_text", { content }),
  getSetting: (key: string) => invoke<string | null>("get_setting", { key }),
  setSetting: (key: string, value: string) => invoke<void>("set_setting", { key, value }),
  onClipboardUpdated: (handler: () => void) => listen("clipboard-updated", handler),
  onPinnedUpdated: (handler: () => void) => listen("pinned-updated", handler),
};

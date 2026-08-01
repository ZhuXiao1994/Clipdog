import "./styles.css";
import { api } from "./api";
import { renderMainView } from "./views/main-view";
import { renderPinnedView, renderRemovedView, renderSettingsView } from "./views/secondary-view";
import { register } from "@tauri-apps/plugin-global-shortcut";
import { enable as enableAutostart, disable as disableAutostart, isEnabled as isAutostartEnabled } from "@tauri-apps/plugin-autostart";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { AppState } from "./types";
const root = document.querySelector<HTMLElement>("#app")!;
const state: AppState = { selectedDate: new Date().toISOString().slice(0, 10), historyQuery: "", pinnedQuery: "", history: [], pinned: [], selectedHistory: [], selectionMode: "checkbox", monitoring: true, statusMessage: "监听已启动，最新复制内容会自动出现在顶部。" };
async function refresh() { try { [state.history, state.pinned] = await Promise.all([api.listHistory(state.selectedDate, state.historyQuery), api.listPinned(state.pinnedQuery)]); state.statusMessage = `已加载 ${state.history.length} 条历史记录和 ${state.pinned.length} 条固定内容。`; } catch (error) { state.statusMessage = `加载失败：${String(error)}`; } render(); }
function render() { renderMainView(root, state, { refresh, copy: (content) => void api.copyText(content), batchCopy: (ids) => void api.copyText(state.history.filter((entry) => ids.includes(entry.id)).map((entry) => entry.content).join("\n")), addPinned: async (content) => { await api.createPinned(content); await refresh(); }, moveToPinned: async (content) => { await api.createPinned(content); await refresh(); }, deleteHistory: async (id) => { await api.deleteHistory(id); await refresh(); }, batchDeleteHistory: async (ids) => { if (!ids.length || !window.confirm(`确定删除选中的 ${ids.length} 条历史记录吗？`)) return; for (const id of ids) await api.deleteHistory(id); state.selectedHistory = []; await refresh(); }, deletePinned: async (id) => { await api.deletePinned(id); await refresh(); }, editPinned: async (id, current) => { const content = window.prompt("编辑固定内容", current); if (content && content !== current) { await api.updatePinned(id, content); await refresh(); } }, reorderPinned: async (from, to) => { const [item] = state.pinned.splice(from, 1); state.pinned.splice(to, 0, item); await api.reorderPinned(state.pinned.map((entry, index) => [entry.id, index])); render(); }, toggleMonitoring: async () => { const result = await api.setMonitoring(!state.monitoring); state.monitoring = result.enabled; render(); }, openRemoved: () => void openRemoved(), openSettings: () => void openSettings(), openQuick: () => renderPinnedView(root, state.pinned, { back: render, copy: (content) => void api.copyText(content) }) }); }
async function openRemoved(query = "") { const entries = await api.listRemoved(query); renderRemovedView(root, entries, { back: render, refresh: (nextQuery) => void openRemoved(nextQuery), copy: (content) => void api.copyText(content), restore: async (id) => { await api.restoreRemoved(id); await openRemoved(query); }, delete: async (id) => { await api.deleteRemoved(id); await openRemoved(query); }, clear: async () => { await api.clearRemoved(); await openRemoved(); } }); }
async function openSettings() { const [selectionMode, retentionDays, rules, autostart] = await Promise.all([api.getSetting("selection_mode"), api.getSetting("history_retention_days"), api.listRules(), isAutostartEnabled()]); renderSettingsView(root, { selectionMode: selectionMode ?? "checkbox", retentionDays: retentionDays ?? "30", rules, autostart }, { back: render, save: async (mode, days, nextRules, shouldAutostart) => { state.selectionMode = mode as AppState["selectionMode"]; state.selectedHistory = []; await api.setSetting("selection_mode", mode); await api.setSetting("history_retention_days", days); await api.saveRules(nextRules); if (shouldAutostart) await enableAutostart(); else await disableAutostart(); state.statusMessage = "设置已保存。"; render(); } }); }
void api.onClipboardUpdated(() => void refresh()); void api.onPinnedUpdated(() => void refresh()); void (async () => { const mode = await api.getSetting("selection_mode"); if (mode === "checkbox" || mode === "click") state.selectionMode = mode; render(); await refresh(); })();
void registerShortcuts();

async function registerShortcuts() {
  try {
    await register(["CommandOrControl+Shift+V", "CommandOrControl+Shift+B"], (event) => {
      if (event.state !== "Pressed") return;
      void getCurrentWindow().show(); void getCurrentWindow().setFocus();
      state.statusMessage = event.shortcut.endsWith("B") ? "固定区快捷键已触发。" : "主窗口快捷键已触发。";
      render();
    });
  } catch (error) { state.statusMessage = `快捷键注册失败：${String(error)}`; render(); }
}

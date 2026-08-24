import "./styles.css";
import "./polish.css";
import { api } from "./api";
import { renderMainView } from "./views/main-view";
import { renderPinnedView, renderRemovedView, renderSettingsView } from "./views/secondary-view";
import { register, unregisterAll } from "@tauri-apps/plugin-global-shortcut";
import { enable as enableAutostart, disable as disableAutostart, isEnabled as isAutostartEnabled } from "@tauri-apps/plugin-autostart";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { WebviewWindow } from "@tauri-apps/api/webviewWindow";
import type { AppState } from "./types";
import { formatShortcutForDisplay, normalizeShortcut, shouldHandleGlobalShortcut, validateShortcut } from "./state";
const root = document.querySelector<HTMLElement>("#app")!;
const shortcutPlatform = /Mac|iPhone|iPad|iPod/.test(navigator.platform) ? "macos" : "windows" as const;
const state: AppState = { selectedDate: new Date().toISOString().slice(0, 10), historyQuery: "", pinnedQuery: "", history: [], pinned: [], selectedHistory: [], selectedPinned: [], selectionMode: "checkbox", monitoring: true, statusMessage: "监听已启动，最新复制内容会自动出现在顶部。" };
const closeModal = () => root.querySelector<HTMLElement>("[data-modal]")?.remove();
let refreshSequence = 0;
let shortcutsSuspended = false;
async function refresh() { const active = document.activeElement as HTMLInputElement | null; const focusId = active?.id === "history-query" || active?.id === "pinned-query" ? active.id : null; const selectionStart = active?.selectionStart ?? null; const selectionEnd = active?.selectionEnd ?? null; const sequence = ++refreshSequence; try { const [history, pinned] = await Promise.all([api.listHistory(state.selectedDate, state.historyQuery), api.listPinned(state.pinnedQuery)]); if (sequence !== refreshSequence) return; state.history = history; state.pinned = pinned; state.statusMessage = `已加载 ${state.history.length} 条历史记录和 ${state.pinned.length} 条常用内容。`; } catch (error) { if (sequence === refreshSequence) state.statusMessage = `加载失败：${String(error)}`; } render(); if (focusId) { const input = document.getElementById(focusId) as HTMLInputElement | null; input?.focus(); if (selectionStart !== null && selectionEnd !== null) input?.setSelectionRange(selectionStart, selectionEnd); } }
function render() { if (root.querySelector("[data-modal]")) return; renderMainView(root, state, { refresh, copy: (content) => void api.copyText(content), copySelectedHistory: (ids) => void api.copyText(state.history.filter((entry) => ids.includes(entry.id)).map((entry) => entry.content).join("\n")), addPinned: async (content) => { await api.createPinned(content); await refresh(); }, moveSelectedHistory: async (ids) => { for (const id of ids) { const entry = state.history.find((item) => item.id === id); if (entry) await api.createPinned(entry.content); } state.selectedHistory = []; await refresh(); }, deleteSelectedHistory: async (ids) => { if (!ids.length || !window.confirm(`确定删除选中的 ${ids.length} 条历史记录吗？`)) return; for (const id of ids) await api.deleteHistory(id); state.selectedHistory = []; await refresh(); }, deletePinned: async (id) => { await api.deletePinned(id); await refresh(); }, deleteSelectedPinned: async (ids) => { if (!ids.length || !window.confirm(`确定删除选中的 ${ids.length} 条常用内容吗？`)) return; for (const id of ids) await api.deletePinned(id); state.selectedPinned = []; await refresh(); }, editPinned: async (id, current) => { const content = window.prompt("编辑常用内容", current); if (content && content !== current) { await api.updatePinned(id, content); await refresh(); } }, reorderPinned: async (from, to) => { const [item] = state.pinned.splice(from, 1); state.pinned.splice(to, 0, item); await api.reorderPinned(state.pinned.map((entry, index) => [entry.id, index])); render(); }, toggleMonitoring: async () => { const result = await api.setMonitoring(!state.monitoring); state.monitoring = result.enabled; render(); }, openRemoved: () => void openRemoved(), openSettings: () => void openSettings(), openQuick: () => void openQuickWindow() }); }

async function openQuickWindow() {
  try {
    const existing = await WebviewWindow.getByLabel("quick");
    if (existing) { await existing.show(); await existing.setFocus(); return; }
    const mainWindow = getCurrentWindow();
    const [mainPosition, mainSize, scaleFactor] = await Promise.all([mainWindow.outerPosition(), mainWindow.outerSize(), mainWindow.scaleFactor()]);
    const quickWidth = 380;
    const quickHeight = 600;
    const quickX = Math.round((mainPosition.x + (mainSize.width - quickWidth * scaleFactor) / 2) / scaleFactor);
    const quickY = Math.round((mainPosition.y + (mainSize.height - quickHeight * scaleFactor) / 2) / scaleFactor);
    const quick = new WebviewWindow("quick", { url: "index.html?quick=1", title: "常用区快窗", x: quickX, y: quickY, width: quickWidth, height: quickHeight, minWidth: 320, minHeight: 420, resizable: true, focus: true, alwaysOnTop: true });
    quick.once("tauri://error", (event) => { state.statusMessage = `常用区快窗打开失败：${String(event.payload)}`; render(); });
  } catch (error) { state.statusMessage = `常用区快窗打开失败：${String(error)}`; render(); }
}
async function openRemoved() { closeModal(); const entries = await api.listRemoved(""); renderRemovedView(root, entries, { back: closeModal, copy: (content) => void api.copyText(content), restore: async (id) => { await api.restoreRemoved(id); await openRemoved(); }, delete: async (id) => { await api.deleteRemoved(id); await openRemoved(); }, clear: async () => { await api.clearRemoved(); await openRemoved(); } }); }
async function resumeShortcuts() { shortcutsSuspended = false; await registerShortcuts(); }
async function openSettings() { closeModal(); shortcutsSuspended = true; await unregisterAll(); const [selectionMode, retentionDays, mainHotkey, pinnedHotkey, rules, autostart] = await Promise.all([api.getSetting("selection_mode"), api.getSetting("history_retention_days"), api.getSetting("main_hotkey"), api.getSetting("pinned_hotkey"), api.listRules(), isAutostartEnabled()]); renderSettingsView(root, { selectionMode: selectionMode ?? "checkbox", retentionDays: retentionDays ?? "30", mainHotkey: formatShortcutForDisplay(mainHotkey ?? "CommandOrControl+Shift+V", shortcutPlatform), pinnedHotkey: formatShortcutForDisplay(pinnedHotkey ?? "CommandOrControl+Shift+B", shortcutPlatform), rules, autostart }, { back: () => { closeModal(); void resumeShortcuts(); }, save: async (mode, days, nextMainHotkey, nextPinnedHotkey, nextRules, shouldAutostart) => { const feedback = root.querySelector<HTMLElement>("[data-settings-feedback]"); try { const mainValidation = validateShortcut(nextMainHotkey); const pinnedValidation = validateShortcut(nextPinnedHotkey); const normalizedMain = normalizeShortcut(nextMainHotkey); const normalizedPinned = normalizeShortcut(nextPinnedHotkey); if (!mainValidation.valid) { if (feedback) feedback.textContent = `主窗口快捷键无效：${mainValidation.message}`; return; } if (!pinnedValidation.valid) { if (feedback) feedback.textContent = `常用区快捷键无效：${pinnedValidation.message}`; return; } if (normalizedMain && normalizedPinned && normalizedMain.toLowerCase() === normalizedPinned.toLowerCase()) { if (feedback) feedback.textContent = "两个快捷键不能相同。"; return; } state.selectionMode = mode as AppState["selectionMode"]; state.selectedHistory = []; await api.setSetting("selection_mode", mode); await api.setSetting("history_retention_days", days); await api.setSetting("main_hotkey", normalizedMain); await api.setSetting("pinned_hotkey", normalizedPinned); await api.saveRules(nextRules); let autostartWarning = ""; try { if (shouldAutostart) await enableAutostart(); else await disableAutostart(); } catch (error) { autostartWarning = `，但开机启动未生效：${String(error)}`; } await resumeShortcuts(); state.statusMessage = `设置已保存${autostartWarning}`; closeModal(); render(); } catch (error) { if (feedback) feedback.textContent = `保存失败：${String(error)}`; } } }); }
async function initQuickWindow() { document.body.classList.add("quick-window"); const load = async () => { const entries = await api.listPinned(""); renderPinnedView(root, entries, { copy: (content) => void api.copyText(content) }); }; await load(); void api.onPinnedUpdated(() => void load()); }
if (new URLSearchParams(window.location.search).has("quick")) { void initQuickWindow(); } else { void api.onClipboardUpdated(() => void refresh()); void api.onPinnedUpdated(() => void refresh()); void api.onOpenQuick(() => void openQuickWindow()); void (async () => { const mode = await api.getSetting("selection_mode"); if (mode === "checkbox" || mode === "shortcut") state.selectionMode = mode; const monitoring = await api.getSetting("monitoring_enabled"); state.monitoring = monitoring !== "false"; render(); await refresh(); })(); void registerShortcuts(); }

async function registerShortcuts() {
  try {
    if (shortcutsSuspended) return;
    const [mainHotkey, pinnedHotkey] = await Promise.all([api.getSetting("main_hotkey"), api.getSetting("pinned_hotkey")]);
    if (shortcutsSuspended) return;
    const mainShortcut = normalizeShortcut(mainHotkey ?? "CommandOrControl+Shift+V");
    const pinnedShortcut = normalizeShortcut(pinnedHotkey ?? "CommandOrControl+Shift+B");
    await unregisterAll();
    if (shortcutsSuspended) return;
    if (mainShortcut) await register(mainShortcut, (event) => {
      if (!shouldHandleGlobalShortcut(shortcutsSuspended) || event.state !== "Pressed") return;
      void getCurrentWindow().show(); void getCurrentWindow().setFocus();
      state.statusMessage = "主窗口快捷键已触发。";
      render();
    });
    if (pinnedShortcut) await register(pinnedShortcut, (event) => {
      if (!shouldHandleGlobalShortcut(shortcutsSuspended) || event.state !== "Pressed") return;
      void openQuickWindow();
    });
  } catch (error) {
    const message = String(error);
    state.statusMessage = `快捷键注册失败：${message}${message.includes("not allowed") ? "（应用缺少 global-shortcut 权限，请重新构建）" : ""}`;
    render();
  }
}

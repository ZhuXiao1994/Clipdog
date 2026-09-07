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
import { setLanguage, t, type Language, type TranslationKey } from "./i18n";
const root = document.querySelector<HTMLElement>("#app")!;
const shortcutPlatform = /Mac|iPhone|iPad|iPod/.test(navigator.platform) ? "macos" : "windows" as const;
const state: AppState = { selectedDate: new Date().toISOString().slice(0, 10), historyQuery: "", pinnedQuery: "", history: [], pinned: [], selectedHistory: [], selectedPinned: [], selectionMode: "checkbox", monitoring: true, statusMessage: t("statusMonitoringStarted") };
const closeModal = () => root.querySelector<HTMLElement>("[data-modal]")?.remove();
function applyLanguage() { document.title = t("appName"); void getCurrentWindow().setTitle(t("appName")); }
function showLanguageSelection(): Promise<void> {
  return new Promise((resolve) => {
    root.insertAdjacentHTML("beforeend", `<div class="modal-backdrop" data-modal="language"><section class="modal-card modal-language"><div class="modal-head"><div><span class="section-kicker">LANGUAGE</span><h1>${t("languageSelectTitle")}</h1><p class="subtitle">${t("languageSelectSubtitle")}</p></div></div><div class="language-options"><button class="language-option" data-language="zh">${t("languageZh")}</button><button class="language-option" data-language="en">${t("languageEn")}</button><button class="language-option" data-language="ar">${t("languageAr")}</button></div></section></div>`);
    const modal = root.querySelector<HTMLElement>("[data-modal='language']")!;
    modal.querySelectorAll<HTMLButtonElement>("[data-language]").forEach((button) => button.addEventListener("click", async () => {
      const language = button.dataset.language as Language;
      await api.setSetting("language", language);
      setLanguage(language);
      applyLanguage();
      modal.remove();
      resolve();
    }));
  });
}
let refreshSequence = 0;
let shortcutsSuspended = false;
async function refresh() { const active = document.activeElement as HTMLInputElement | null; const focusId = active?.id === "history-query" || active?.id === "pinned-query" ? active.id : null; const selectionStart = active?.selectionStart ?? null; const selectionEnd = active?.selectionEnd ?? null; const sequence = ++refreshSequence; try { const [history, pinned] = await Promise.all([api.listHistory(state.selectedDate, state.historyQuery), api.listPinned(state.pinnedQuery)]); if (sequence !== refreshSequence) return; state.history = history; state.pinned = pinned; state.statusMessage = t("statusLoaded", { n: state.history.length, m: state.pinned.length }); } catch (error) { if (sequence === refreshSequence) state.statusMessage = t("statusLoadFailed", { error: String(error) }); } render(); if (focusId) { const input = document.getElementById(focusId) as HTMLInputElement | null; input?.focus(); if (selectionStart !== null && selectionEnd !== null) input?.setSelectionRange(selectionStart, selectionEnd); } }
function render() { if (root.querySelector("[data-modal]")) return; renderMainView(root, state, { refresh, copy: (content) => void api.copyText(content), copySelectedHistory: (ids) => void api.copyText(state.history.filter((entry) => ids.includes(entry.id)).map((entry) => entry.content).join("\n")), addPinned: async (content) => { await api.createPinned(content); await refresh(); }, moveSelectedHistory: async (ids) => { for (const id of ids) { const entry = state.history.find((item) => item.id === id); if (entry) await api.createPinned(entry.content); } state.selectedHistory = []; await refresh(); }, deleteSelectedHistory: async (ids) => { if (!ids.length || !window.confirm(t("confirmDeleteHistory", { n: ids.length }))) return; for (const id of ids) await api.deleteHistory(id); state.selectedHistory = []; await refresh(); }, deletePinned: async (id) => { await api.deletePinned(id); await refresh(); }, deleteSelectedPinned: async (ids) => { if (!ids.length || !window.confirm(t("confirmDeletePinned", { n: ids.length }))) return; for (const id of ids) await api.deletePinned(id); state.selectedPinned = []; await refresh(); }, editPinned: async (id, current) => { const content = window.prompt(t("promptEditPinned"), current); if (content && content !== current) { await api.updatePinned(id, content); await refresh(); } }, reorderPinned: async (from, to) => { const [item] = state.pinned.splice(from, 1); state.pinned.splice(to, 0, item); await api.reorderPinned(state.pinned.map((entry, index) => [entry.id, index])); render(); }, toggleMonitoring: async () => { const result = await api.setMonitoring(!state.monitoring); state.monitoring = result.enabled; render(); }, openRemoved: () => void openRemoved(), openSettings: () => void openSettings(), openQuick: () => void openQuickWindow() }); }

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
    const quick = new WebviewWindow("quick", { url: "index.html?quick=1", title: t("quickWindowTitle"), x: quickX, y: quickY, width: quickWidth, height: quickHeight, minWidth: 320, minHeight: 420, resizable: true, focus: true, alwaysOnTop: true });
    quick.once("tauri://error", (event) => { state.statusMessage = t("statusQuickOpenFailed", { error: String(event.payload) }); render(); });
  } catch (error) { state.statusMessage = t("statusQuickOpenFailed", { error: String(error) }); render(); }
}
async function openRemoved() { closeModal(); const entries = await api.listRemoved(""); renderRemovedView(root, entries, { back: closeModal, copy: (content) => void api.copyText(content), restore: async (id) => { await api.restoreRemoved(id); await openRemoved(); }, delete: async (id) => { await api.deleteRemoved(id); await openRemoved(); }, clear: async () => { await api.clearRemoved(); await openRemoved(); } }); }
async function resumeShortcuts() { shortcutsSuspended = false; await registerShortcuts(); }
async function openSettings() { closeModal(); shortcutsSuspended = true; await unregisterAll(); const [selectionMode, retentionDays, mainHotkey, pinnedHotkey, rules, autostart, language] = await Promise.all([api.getSetting("selection_mode"), api.getSetting("history_retention_days"), api.getSetting("main_hotkey"), api.getSetting("pinned_hotkey"), api.listRules(), isAutostartEnabled(), api.getSetting("language")]); renderSettingsView(root, { selectionMode: selectionMode ?? "checkbox", retentionDays: retentionDays ?? "30", mainHotkey: formatShortcutForDisplay(mainHotkey ?? "CommandOrControl+Shift+V", shortcutPlatform), pinnedHotkey: formatShortcutForDisplay(pinnedHotkey ?? "CommandOrControl+Shift+B", shortcutPlatform), rules, autostart, language: (language as Language) ?? "zh" }, { back: () => { closeModal(); void resumeShortcuts(); }, save: async (mode, days, nextMainHotkey, nextPinnedHotkey, nextRules, shouldAutostart, nextLanguage) => { const feedback = root.querySelector<HTMLElement>("[data-settings-feedback]"); try { const mainValidation = validateShortcut(nextMainHotkey); const pinnedValidation = validateShortcut(nextPinnedHotkey); const normalizedMain = normalizeShortcut(nextMainHotkey); const normalizedPinned = normalizeShortcut(nextPinnedHotkey); if (!mainValidation.valid) { if (feedback) feedback.textContent = t("mainHotkeyInvalid", { message: t(mainValidation.code as TranslationKey) }); return; } if (!pinnedValidation.valid) { if (feedback) feedback.textContent = t("pinnedHotkeyInvalid", { message: t(pinnedValidation.code as TranslationKey) }); return; } if (normalizedMain && normalizedPinned && normalizedMain.toLowerCase() === normalizedPinned.toLowerCase()) { if (feedback) feedback.textContent = t("shortcutsSame"); return; } state.selectionMode = mode as AppState["selectionMode"]; state.selectedHistory = []; await api.setSetting("selection_mode", mode); await api.setSetting("history_retention_days", days); await api.setSetting("main_hotkey", normalizedMain); await api.setSetting("pinned_hotkey", normalizedPinned); await api.saveRules(nextRules); let autostartWarning = ""; try { if (shouldAutostart) await enableAutostart(); else await disableAutostart(); } catch (error) { autostartWarning = t("autostartWarning", { error: String(error) }); } await api.setSetting("language", nextLanguage); setLanguage(nextLanguage); applyLanguage(); await resumeShortcuts(); state.statusMessage = `${t("settingsSaved")}${autostartWarning}`; closeModal(); render(); } catch (error) { if (feedback) feedback.textContent = t("saveFailed", { error: String(error) }); } } }); }
async function initQuickWindow() { document.body.classList.add("quick-window"); const language = await api.getSetting("language"); if (language) setLanguage(language as Language); applyLanguage(); const load = async () => { const entries = await api.listPinned(""); renderPinnedView(root, entries, { copy: (content) => void api.copyText(content) }); }; await load(); void api.onPinnedUpdated(() => void load()); }
if (new URLSearchParams(window.location.search).has("quick")) { void initQuickWindow(); } else { void api.onClipboardUpdated(() => void refresh()); void api.onPinnedUpdated(() => void refresh()); void api.onOpenQuick(() => void openQuickWindow()); void (async () => { const language = await api.getSetting("language"); if (!language) { await showLanguageSelection(); } else { setLanguage(language as Language); } applyLanguage(); const mode = await api.getSetting("selection_mode"); if (mode === "checkbox" || mode === "shortcut") state.selectionMode = mode; const monitoring = await api.getSetting("monitoring_enabled"); state.monitoring = monitoring !== "false"; render(); await refresh(); })(); void registerShortcuts(); }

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
      state.statusMessage = t("statusShortcutTriggered");
      render();
    });
    if (pinnedShortcut) await register(pinnedShortcut, (event) => {
      if (!shouldHandleGlobalShortcut(shortcutsSuspended) || event.state !== "Pressed") return;
      void openQuickWindow();
    });
  } catch (error) {
    const message = String(error);
    state.statusMessage = `${t("statusShortcutRegisterFailed", { message })}${message.includes("not allowed") ? t("shortcutPermissionHint") : ""}`;
    render();
  }
}

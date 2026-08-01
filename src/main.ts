import "./styles.css";
import { api } from "./api";
import { renderMainView } from "./views/main-view";
import type { AppState } from "./types";
const root = document.querySelector<HTMLElement>("#app")!;
const state: AppState = { selectedDate: new Date().toISOString().slice(0, 10), historyQuery: "", pinnedQuery: "", history: [], pinned: [], monitoring: true, statusMessage: "监听已启动，最新复制内容会自动出现在顶部。" };
async function refresh() { try { [state.history, state.pinned] = await Promise.all([api.listHistory(state.selectedDate, state.historyQuery), api.listPinned(state.pinnedQuery)]); state.statusMessage = `已加载 ${state.history.length} 条历史记录和 ${state.pinned.length} 条固定内容。`; } catch (error) { state.statusMessage = `加载失败：${String(error)}`; } render(); }
function render() { renderMainView(root, state, { refresh, copy: (content) => void api.copyText(content), addPinned: async (content) => { await api.createPinned(content); await refresh(); }, deletePinned: async (id) => { await api.deletePinned(id); await refresh(); }, toggleMonitoring: async () => { const result = await api.setMonitoring(!state.monitoring); state.monitoring = result.enabled; render(); }, openRemoved: () => { state.statusMessage = "回收站窗口将在下一阶段接入。"; render(); }, openSettings: () => { state.statusMessage = "设置窗口将在下一阶段接入。"; render(); } }); }
void api.onClipboardUpdated(() => void refresh()); void api.onPinnedUpdated(() => void refresh()); render(); void refresh();

# 托盘点击行为 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 让托盘左键双击显示主窗口、左键单击无动作、右键显示现有菜单。

**Architecture:** 在 Rust 侧抽取一个纯事件分流函数，将 Tauri 托盘事件映射为“显示主窗口”或忽略；Tauri 2.11 的双击使用独立的 `TrayIconEvent::DoubleClick` 变体。托盘 builder 显式关闭左键菜单，保留 Tauri 默认开启的右键菜单。实际窗口显示逻辑继续使用现有 `show` 与 `set_focus`，托盘菜单保持绑定让右键继续由 Tauri 菜单机制处理。

**Tech Stack:** Rust、Tauri 2 tray-icon、Cargo test/check。

## Global Constraints

- 不改变托盘菜单内容、快捷键、窗口关闭隐藏策略或剪切板功能。
- 左键单击必须无动作。
- 左键双击必须显示并聚焦 `main` 窗口。
- 右键单击必须保留现有托盘菜单行为。

---

### Task 1: Add the failing tray event routing test

**Files:**
- Create: `src-tauri/src/platform/tray_behavior.rs`
- Modify: `src-tauri/src/platform/mod.rs`

**Interfaces:**
- Produces `pub(crate) fn should_show_main_window(button: MouseButton, is_double_click: bool) -> bool` for the Tauri adapter and tests.

- [ ] **Step 1: Write the failing test**

Add tests for left single click, left double click, and right double click. Call `should_show_main_window(MouseButton::Left, false)`, `should_show_main_window(MouseButton::Left, true)`, and `should_show_main_window(MouseButton::Right, true)`; expect `false`, `true`, and `false` respectively. This tests the behavior without requiring a GUI or constructing platform position data.

- [ ] **Step 2: Run the focused test to verify it fails**

Run `cargo test tray_behavior` from `src-tauri`. Expected: compilation/test failure because the routing function does not yet exist.

- [ ] **Step 3: Implement the minimal pure routing function**

Implement `should_show_main_window` as `is_double_click && button == MouseButton::Left`. Keep the function free of window or application state.

- [ ] **Step 4: Run the focused test to verify it passes**

Run `cargo test tray_behavior` from `src-tauri`. Expected: all routing tests pass.

- [ ] **Step 5: Commit**

Run `git add src-tauri/src/platform/tray_behavior.rs src-tauri/src/platform/mod.rs && git commit -m "test: cover tray click routing"` when repository permissions allow it.

### Task 2: Wire Tauri tray events to the existing window action

**Files:**
- Modify: `src-tauri/src/lib.rs`
- Modify: `src-tauri/src/platform/mod.rs`

**Interfaces:**
- Consumes `platform::tray_behavior::should_show_main_window`.
- Produces a tray builder with explicit event handling while preserving `.menu(&menu)` and existing menu events.

- [ ] **Step 1: Preserve the routing regression test**

Keep the three assertions from Task 1 as the regression proof; no GUI-dependent test is needed because the window side effect is already covered by the existing menu action and the adapter only invokes it after the pure predicate returns true.

- [ ] **Step 2: Run the focused test before wiring**

Run `cargo test tray_behavior` from `src-tauri` and confirm it remains green before changing the adapter.

- [ ] **Step 3: Add the tray icon event callback**

Register `on_tray_icon_event` on `TrayIconBuilder`, and call `.show_menu_on_left_click(false)`; Tauri 2.11 has no public right-click setter, so its default right-click menu behavior remains enabled. Match `TrayIconEvent::DoubleClick { button: MouseButton::Left, .. }`, pass `(MouseButton::Left, true)` to the routing helper, and only when it returns true find the `main` window and call `show` followed by `set_focus`. Ignore `TrayIconEvent::Click` and all other variants. Leave `.menu(&menu)` and `.on_menu_event(...)` intact so right-click still opens the menu and menu items retain their behavior.

- [ ] **Step 4: Run Rust tests and compile checks**

Run `cargo test` and `cargo check` from `src-tauri`. Expected: exit code 0 with no test failures or compile errors.

- [ ] **Step 5: Run the frontend build**

Run `npm run build` from the repository root to ensure the Tauri-side change does not disturb the application build.

- [ ] **Step 6: Commit**

Run `git add src-tauri/src/lib.rs src-tauri/src/platform/mod.rs src-tauri/src/platform/tray_behavior.rs && git commit -m "fix: map tray clicks to window and menu"` when repository permissions allow it.

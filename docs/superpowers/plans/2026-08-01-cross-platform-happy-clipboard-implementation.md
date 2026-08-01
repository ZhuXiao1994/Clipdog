# Cross-Platform Happy Clipboard Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a new Tauri 2 clipboard manager for Windows and macOS with Rust-owned storage/services and a TypeScript UI.

**Architecture:** Rust owns domain logic, SQLite repositories, clipboard processing, and Tauri commands/events. TypeScript owns views, local presentation state, and command/event clients. Platform-specific system integration stays behind Rust adapters.

**Tech Stack:** Tauri 2, Rust 2021, rusqlite, serde, TypeScript, Vite, vanilla DOM UI.

## Global Constraints

- First release supports Windows and macOS only.
- The database is new and does not import or migrate legacy .NET/WPF data.
- First release has no data import or export.
- Only text clipboard content is supported.
- Rust production behavior must have a failing test before implementation code is written.
- Verification must include `npm run build` and `cargo test`.

---

### Task 1: Rust domain and new SQLite storage

**Files:**
- Modify: `src-tauri/Cargo.toml`
- Modify: `src-tauri/src/lib.rs`
- Create: `src-tauri/src/domain/mod.rs`
- Create: `src-tauri/src/storage/mod.rs`
- Test: Rust unit tests inside `src-tauri/src/domain/mod.rs` and `src-tauri/src/storage/mod.rs`

**Interfaces:**
- `domain::hash_text(content: &str) -> String`
- `domain::RulePeriod`, `RuleMethod`, `AutoRule`, `ClipboardEntry`, `PinnedEntry`, `RemovedEntry`
- `storage::Database::open(path: impl AsRef<Path>) -> Result<Database, AppError>`
- `Database::initialize()`, `list_history(date: &str, query: &str)`, `list_pinned(query: &str)`, `list_removed(query: &str)`
- `Database::insert_history(content, hash, created_at)`, `Database::insert_pinned(...)`, `Database::move_pinned_to_removed(...)`, `Database::restore_removed(id)`

- [ ] Write failing tests for stable text hashing, whitespace filtering, schema initialization, history filtering, pinned ordering, and restore behavior.
- [ ] Run `cargo test` and verify the new tests fail because the modules and APIs do not exist.
- [ ] Add SQLite/serialization dependencies and implement the domain types plus fresh schema described in the design document.
- [ ] Implement parameterized repository queries and transactions without legacy migration code.
- [ ] Run `cargo test` and verify the storage/domain tests pass.
- [ ] Commit `feat: add rust domain and sqlite storage`.

### Task 2: Rust services, rules, and Tauri commands/events

**Files:**
- Modify: `src-tauri/src/lib.rs`
- Create: `src-tauri/src/error.rs`
- Create: `src-tauri/src/services/mod.rs`
- Create: `src-tauri/src/services/clipboard.rs`
- Create: `src-tauri/src/services/rules.rs`
- Create: `src-tauri/src/commands.rs`
- Create: `src-tauri/src/events.rs`
- Test: service unit tests in `src-tauri/src/services/rules.rs`

**Interfaces:**
- `services::RuleService::apply(db, content, hash, now) -> Result<bool, AppError>`
- Commands: `list_history`, `list_pinned`, `list_removed`, `create_pinned`, `update_pinned`, `delete_pinned`, `restore_removed`, `save_rules`, `get_settings`, `set_setting`, `copy_text`
- Events: `clipboard-updated`, `pinned-updated`, `monitoring-state-changed`

- [ ] Write failing tests for daily/weekly/monthly windows, threshold rules, Top N rules, and auto-pinned source labels.
- [ ] Run the focused Rust tests and verify they fail for the expected missing service behavior.
- [ ] Implement services with injected database access and structured errors; keep commands thin and free of SQL.
- [ ] Register commands and event payload types in the Tauri builder.
- [ ] Run focused tests followed by `cargo test`.
- [ ] Commit `feat: add rust services and tauri commands`.

### Task 3: Frontend application shell and main clipboard UI

**Files:**
- Modify: `src/main.ts`
- Replace: `src/styles.css`
- Modify: `index.html`
- Create: `src/api.ts`
- Create: `src/state.ts`
- Create: `src/types.ts`
- Create: `src/views/main-view.ts`

**Interfaces:**
- `api.listHistory(date, query)`, `api.listPinned(query)`, `api.createPinned(content)`, `api.copyText(content)`
- `AppState` contains `selectedDate`, `historyQuery`, `pinnedQuery`, `history`, `pinned`, `monitoring`, and `statusMessage`.

- [ ] Add a front-end behavior test or testable pure state functions for case-insensitive filtering and selected-date updates.
- [ ] Run the front-end test/check and verify the new behavior is not implemented.
- [ ] Implement the Tauri invoke/listen client, state store, and main two-column UI.
- [ ] Add accessible controls for refresh, search, date, copy, delete, and move-to-pinned.
- [ ] Run `npm run build` and fix TypeScript/CSS errors.
- [ ] Commit `feat: build main clipboard interface`.

### Task 4: Settings, recycle bin, and pinned quick window

**Files:**
- Modify: `src/main.ts`
- Modify: `src/api.ts`
- Create: `src/views/settings-view.ts`
- Create: `src/views/removed-view.ts`
- Create: `src/views/pinned-view.ts`
- Modify: `src-tauri/src/commands.rs`
- Modify: `src-tauri/src/services/mod.rs`

- [ ] Write failing front-end tests for rule editor state and recycle-bin filtering.
- [ ] Run the focused checks and verify they fail for missing behavior.
- [ ] Implement settings persistence, rule editing, recycle-bin actions, and quick-window rendering.
- [ ] Implement pinned reorder persistence as one ordered id update.
- [ ] Run `npm run build` and `cargo test`.
- [ ] Commit `feat: add settings recycle bin and quick view`.

### Task 5: Clipboard monitoring and Windows/macOS system integration

**Files:**
- Modify: `src-tauri/Cargo.toml`
- Modify: `src-tauri/src/lib.rs`
- Create: `src-tauri/src/platform/mod.rs`
- Create: `src-tauri/src/platform/clipboard.rs`
- Create: `src-tauri/src/platform/tray.rs`
- Create: `src-tauri/src/platform/hotkey.rs`
- Create: `src-tauri/src/platform/autostart.rs`
- Modify: `src-tauri/tauri.conf.json`
- Modify: `src-tauri/capabilities/default.json`
- Modify: `README.md`

- [ ] Write failing adapter tests for text read/write normalization and invalid shortcut parsing.
- [ ] Run focused tests and verify the expected failures.
- [ ] Implement the cross-platform clipboard adapter, background monitor, tray actions, global shortcuts, and user-level autostart.
- [ ] Make platform capability failures non-fatal and expose status to the UI.
- [ ] Run `cargo test`, `npm run build`, and a Tauri development/build check available on the host.
- [ ] Commit `feat: add cross-platform system integration`.

### Task 6: Final verification and delivery documentation

**Files:**
- Modify: `README.md`
- Modify: `src-tauri/tauri.conf.json`
- Test: full Rust and front-end verification commands

- [ ] Run `cargo test` from `src-tauri` and record the result.
- [ ] Run `npm run build` from the project root and record the result.
- [ ] Run `npm run tauri build` if the installed host toolchains support it; otherwise record the exact missing prerequisite.
- [ ] Inspect `git diff`, confirm no legacy import/migration code or sample greet UI remains, and verify the design scope line by line.
- [ ] Commit `docs: document cross-platform development and packaging`.

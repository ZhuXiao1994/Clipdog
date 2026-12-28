<p align="center">
  <img src="src-tauri/icons/128x128@2x.png" width="112" alt="Clipdog app icon">
</p>

<h1 align="center">Clipdog</h1>

<p align="center">
  <strong>English</strong> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ar.md">العربية</a>
</p>

<p align="center">
  <a href="https://www.tiredwork.icu/">Website</a> · <a href="https://github.com/ZhuXiao1994/Clipdog">GitHub</a> · <a href="https://gitee.com/the368day/happy-clipboard">Gitee</a>
</p>

Clipdog (小狗剪切板) is a cross-platform clipboard manager built with Tauri 2, Rust, and TypeScript. The initial release targets Windows and macOS.

## Features

- Background clipboard monitoring with copy history
- Date filtering, search, and copy
- Frequent area: add, copy, delete, edit, drag to reorder, and move items from history
- Recycle Bin: restore items, permanently delete them, or empty the bin
- Batch selection, copying, and deletion of history records
- Persistent settings, automatic frequent-item rules, and configurable history retention
- Editable shortcuts for the main window and the frequent-items window, with format and conflict validation
- Standalone always-on-top Quick Window for frequent items, accessible from the tray menu
- Monitoring toggle that persists across restarts
- Local SQLite storage
- System tray, global shortcuts, and launch at startup
- Single-instance behavior: launching the app again does not start a second process; it shows and focuses the existing main window
- Localization: Simplified Chinese, English, and Arabic (choose the language on first launch; change it later in Settings)

This is a new release. It is not compatible with data from the legacy .NET/WPF version and does not offer data import or export.

## Development

Prerequisites: Node.js and a stable Rust toolchain. CI builds with Node.js 22.

Frontend development:

```bash
npm install
npm run dev
```

Rust tests:

```bash
cd src-tauri
cargo test
```

Frontend tests and production build:

```bash
npm test
npm run build
```

Desktop development:

```bash
npm run tauri dev
```

If `npm run tauri dev` fails in an integrated IDE terminal or an automated session with an error saying it could not run `npm run dev`, start it in two steps instead: run `npm run dev` in one terminal, then run `npm run dev:app` in another. `dev:app` uses `tauri.dev.conf.json` to skip `beforeDevCommand`. In a regular Windows terminal, `npm run tauri dev` normally works as-is.

Windows packaging:

```bash
npm run tauri build
```

The repository includes a Windows GitHub Actions workflow that runs the frontend tests and uploads MSI and NSIS installers. Code signing and auto-update are not configured yet; they require a certificate, a signing password, and an update service URL in the release environment.

## App Icons

All app icons are generated from a single square PNG source image (1024×1024 or larger recommended). To regenerate every platform asset (Windows `.ico`, macOS `.icns`, all PNG resolutions, and the tray icon):

```bash
npx tauri icon "path\to\icon.png"
```

Replace the path with the local source image. Two caveats:

- **The NSIS installer icon is not automatic.** The MSI (WiX) installer uses `icons/icon.ico` from `bundle.icon` automatically, but NSIS requires an explicit `bundle.windows.nsis.installerIcon` (and `uninstallerIcon`) in `src-tauri/tauri.conf.json`. Without that configuration, NSIS falls back to its default icon.
- **Icons are embedded in the executable at compile time.** Cargo's incremental build may not notice a content-only icon change. If the executable still shows the old icon after replacing the source, touch `src-tauri/src/lib.rs`, `src-tauri/build.rs`, or `src-tauri/tauri.conf.json` and rebuild. If Windows Explorer still shows a stale icon, refresh the icon cache (`ie4uinit.exe -show` or restart `explorer`).

See `AGENTS.md` for more project details, including the icon workflow, compile-time embedding, and the Windows icon cache.

## Data Location

On first launch, the app creates `clipdog.db` in Tauri's per-user application data directory, which is determined by the `identifier` in `src-tauri/tauri.conf.json` (currently `com.clipdog.app`). Rust initializes the database at startup; the frontend never accesses SQLite directly.

## Project Structure

- `src/`: TypeScript pages, state, Tauri client, and styles
- `src-tauri/src/domain/`: domain models, hashing, and rule primitives
- `src-tauri/src/storage/`: SQLite schema and repositories
- `src-tauri/src/services/`: clipboard and rule services
- `src-tauri/src/platform/`: shared Windows/macOS system adapters
- `docs/superpowers/specs/`: design documents
- `docs/superpowers/plans/`: implementation plans

## License

[MIT](LICENSE)

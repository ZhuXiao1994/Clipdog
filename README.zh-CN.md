<p align="center">
  <img src="src-tauri/icons/128x128@2x.png" width="112" alt="Clipdog 应用图标">
</p>

<h1 align="center">小狗剪切板（Clipdog）</h1>

<p align="center">
  <a href="README.md">English</a> · <strong>简体中文</strong> · <a href="README.ar.md">العربية</a>
</p>

<p align="center">
  <a href="https://www.tiredwork.icu/">官网</a> · <a href="https://github.com/ZhuXiao1994/Clipdog">GitHub</a> · <a href="https://gitee.com/the368day/happy-clipboard">Gitee</a>
</p>

小狗剪切板（Clipdog）是一个基于 Tauri 2、Rust 和 TypeScript 的跨平台剪切板管理工具，首发面向 Windows 与 macOS。

## 功能

- 后台监听剪切板并记录复制历史
- 按日期筛选、搜索和复制
- 常用区：新增、复制、删除、编辑、拖拽排序，以及从历史记录移入
- 回收站：恢复、彻底删除和清空
- 批量选择、复制和删除历史记录
- 持久化设置、自动常用规则和历史保留天数
- 可编辑主窗口与常用区快捷键，并校验格式和冲突
- 常用区独立置顶快窗，可从托盘菜单直接打开
- 监听开关在重启后保持状态
- SQLite 本地存储
- 系统托盘、全局快捷键、开机启动
- 单实例运行：重复启动时不会创建第二个实例，而是唤出已运行实例的主窗口
- 界面语言：简体中文、English、العربية（首次启动时选择，之后可在设置中修改）

这是一个全新版本，不兼容旧版 .NET/WPF 数据，也不提供数据导入和导出。

## 开发

前置依赖：Node.js 和稳定版 Rust 工具链。CI 使用 Node.js 22 构建。

前端开发：

```bash
npm install
npm run dev
```

Rust 测试：

```bash
cd src-tauri
cargo test
```

前端测试与生产构建：

```bash
npm test
npm run build
```

桌面开发：

```bash
npm run tauri dev
```

如果在 IDE 集成终端或自动化会话中运行 `npm run tauri dev` 失败，并提示无法运行 `npm run dev`，请改为两步启动：先在一个终端运行 `npm run dev`，再在另一个终端运行 `npm run dev:app`。`dev:app` 使用 `tauri.dev.conf.json` 跳过 `beforeDevCommand`。在普通 Windows 终端中直接运行 `npm run tauri dev` 通常正常。

Windows 打包：

```bash
npm run tauri build
```

项目包含 Windows GitHub Actions 构建流程，会运行前端测试并上传 MSI 与 NSIS 安装包。代码签名和自动更新暂未配置，需要在发布环境提供证书、签名密码和更新服务地址后再接入。

## 应用图标

所有应用图标均由一张方形 PNG 源图（建议不小于 1024×1024）统一生成。重新生成全部平台资源（Windows `.ico`、macOS `.icns`、各分辨率 PNG 和托盘图标）：

```bash
npx tauri icon "path\to\icon.png"
```

将路径替换为本地源图。注意两点：

- **NSIS 安装包图标不会自动生效。** MSI（WiX）会自动使用 `bundle.icon` 中的 `icons/icon.ico`，但 NSIS 需要在 `src-tauri/tauri.conf.json` 中显式配置 `bundle.windows.nsis.installerIcon`（以及 `uninstallerIcon`）。未配置时 NSIS 会退回默认图标。
- **图标在编译期嵌入 exe。** 只替换源图内容时，Cargo 的增量构建未必能识别变化。若替换后 exe 仍显示旧图标，请触摸 `src-tauri/src/lib.rs`、`src-tauri/build.rs` 或 `src-tauri/tauri.conf.json` 后重新构建。Windows 资源管理器仍显示旧图标时，可刷新图标缓存（`ie4uinit.exe -show` 或重启 `explorer`）。

更多项目细节见 `AGENTS.md`，包括图标工作流、编译期嵌入和 Windows 图标缓存。

## 数据位置

应用首次启动时会在 Tauri 的用户级应用数据目录中创建 `clipdog.db`，该目录由 `src-tauri/tauri.conf.json` 的 `identifier` 决定（当前为 `com.clipdog.app`）。数据库由 Rust 在启动时初始化，前端不直接访问 SQLite。

## 项目结构

- `src/`：TypeScript 页面、状态、Tauri client 和样式
- `src-tauri/src/domain/`：领域模型、hash 和规则基础类型
- `src-tauri/src/storage/`：SQLite schema 与 repository
- `src-tauri/src/services/`：剪切板与规则服务
- `src-tauri/src/platform/`：Windows/macOS 共享的系统适配入口
- `docs/superpowers/specs/`：设计文档
- `docs/superpowers/plans/`：实施计划

## 许可证

本项目采用 [MIT](LICENSE) 许可证。

# 小狗剪切板

一个基于 Tauri 2、Rust 和 TypeScript 的跨平台剪切板管理工具，首期面向 Windows 与 macOS。

## 当前能力

- 文本剪切板后台监听与历史记录
- 日期筛选、搜索、复制
- 常用区新增、复制、删除
- 常用区编辑、拖拽排序、从历史移入
- 回收站恢复
- 回收站彻底删除与清空
- 批量选择、复制和删除历史记录
- 设置持久化、自动固定规则、历史保留天数
- 可编辑主窗口和常用区快捷键，并检测格式与冲突
- 常用区独立置顶快窗，托盘菜单可直接打开
- 监听开关持久化
- SQLite 本地存储
- 系统托盘、全局快捷键、开机启动
- 单实例运行：重复启动时不会创建第二个实例，而是唤出已运行实例的主窗口
- 国际化：简体中文、English、العربية（首次启动选择语言，可在设置中修改）

这是一个全新版本，不兼容旧版 .NET/WPF 数据，也不提供旧数据导入和数据导出。

## 开发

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

前端测试与构建：

```bash
npm test
npm run build
```

桌面开发：

```bash
npm run tauri dev
```

如果在 IDE 集成终端或自动化会话中运行时报 `failed to run \`npm run dev\``（tauri-cli 在 Windows 上启动 beforeDevCommand 失败，且错误被 CLI 丢弃，看不到具体原因），可改为两步启动：先在一个终端运行 `npm run dev`，再在另一个终端运行 `npm run dev:app`（后者通过 `tauri.dev.conf.json` 跳过 beforeDevCommand）。在普通 Windows 终端中直接 `npm run tauri dev` 通常正常。

Windows 打包：

```bash
npm run tauri build
```

项目包含 Windows GitHub Actions 构建流程，会运行前端测试并上传 MSI 与 NSIS 安装包。代码签名和自动更新暂未配置，需要在发布环境提供证书、签名密码和更新服务地址后再接入。

## 应用图标

应用图标统一由一张方形源图（PNG，建议 >= 1024x1024）生成，当前源图位于 `C:\Users\94438\Pictures\软件图标\小狗剪切板.png`。

重新生成全部平台图标（Windows `.ico`、macOS `.icns`、各分辨率 PNG、托盘图标）：

```bash
npx tauri icon "C:\Users\94438\Pictures\软件图标\小狗剪切板.png"
```

注意两点：

- **NSIS 安装包图标不会自动生效**。MSI（WiX）会自动使用 `bundle.icon` 中的 `icons/icon.ico`，但 NSIS 需要显式配置 `src-tauri\tauri.conf.json` 的 `bundle.windows.nsis.installerIcon`（以及 `uninstallerIcon`）。未配置时 NSIS 使用默认图标。
- **图标在编译期嵌入 exe**。替换源图后 Cargo 的增量构建未必能识别图标内容变化，若 exe 图标显示旧的，触摸 `src-tauri/src/lib.rs`、`build.rs` 或 `tauri.conf.json` 后重新构建。Windows 资源管理器仍显示旧图时，可刷新图标缓存（`ie4uinit.exe -show` 或重启 `explorer`）。

更多细节见根目录 `AGENTS.md`（面向 agentic worker 的项目知识，含图标工作流、编译期嵌入、图标缓存等）。

## 数据位置

应用首次启动时在 Tauri 的平台应用数据目录（由 `src-tauri\tauri.conf.json` 的 `identifier` 决定，当前为 `com.clipdog.app`）创建 `clipdog.db`。数据库由 Rust 在启动时初始化，前端不直接访问 SQLite。

## 项目结构

- `src/`：TypeScript 页面、状态、Tauri client 和样式
- `src-tauri/src/domain/`：领域模型、hash 和规则基础类型
- `src-tauri/src/storage/`：全新 SQLite schema 与 repository
- `src-tauri/src/services/`：剪切板与规则服务
- `src-tauri/src/platform/`：Windows/macOS 共享的系统适配入口
- `docs/superpowers/specs/`：设计文档
- `docs/superpowers/plans/`：实施计划

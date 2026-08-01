# Happy Clipboard

一个基于 Tauri 2、Rust 和 TypeScript 的跨平台剪切板管理工具，首期面向 Windows 与 macOS。

## 当前能力

- 文本剪切板后台监听与历史记录
- 日期筛选、搜索、复制
- 固定区新增、复制、删除
- 固定区编辑、拖拽排序、从历史移入
- 回收站恢复
- 设置持久化、自动固定规则
- 固定区快窗
- SQLite 本地存储
- 系统托盘、全局快捷键、开机启动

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

## 数据位置

应用首次启动时在 Tauri 的平台应用数据目录创建 `HappyClipboard/happyclipboard.db`。数据库由 Rust 在启动时初始化，前端不直接访问 SQLite。

## 项目结构

- `src/`：TypeScript 页面、状态、Tauri client 和样式
- `src-tauri/src/domain/`：领域模型、hash 和规则基础类型
- `src-tauri/src/storage/`：全新 SQLite schema 与 repository
- `src-tauri/src/services/`：剪切板与规则服务
- `src-tauri/src/platform/`：Windows/macOS 共享的系统适配入口
- `docs/superpowers/specs/`：设计文档
- `docs/superpowers/plans/`：实施计划

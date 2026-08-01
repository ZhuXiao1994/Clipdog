# Happy Clipboard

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

Windows 打包：

```bash
npm run tauri build
```

项目包含 Windows GitHub Actions 构建流程，会运行前端测试并上传 MSI 与 NSIS 安装包。代码签名和自动更新暂未配置，需要在发布环境提供证书、签名密码和更新服务地址后再接入。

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

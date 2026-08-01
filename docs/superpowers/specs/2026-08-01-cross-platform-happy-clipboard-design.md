# Happy Clipboard 跨平台重构设计

## 目标

将当前 Tauri 2 空骨架重建为一个全新的剪切板管理桌面应用，首期支持 Windows 和 macOS。应用不兼容、不导入旧版 .NET/WPF 数据，围绕跨平台核心能力重新组织 Rust 后端与 TypeScript 前端。

## 范围

首期包含：

- 剪切板文本历史：后台监听、去重展示、日期筛选、搜索、复制、编辑、删除
- 固定区：新增、编辑、复制、删除、从历史移入、拖动排序、多选操作
- 自动固定规则：按日/周/月的阈值或 Top N 规则
- 回收站：查看、搜索、详情、复制、恢复、彻底删除、清空
- 设置：监听开关、选择模式、历史保留天数、自动规则、快捷键
- 系统集成：系统托盘、开机启动、全局快捷键、固定区快速窗口

首期不包含：

- 旧版数据库兼容或迁移
- 数据导入
- 数据导出
- 图片、文件等非文本剪切板格式
- Linux 支持

## 方案选择

采用 Tauri 2 + Rust + TypeScript。

- Rust 负责数据库、剪切板监听、规则引擎、系统集成和跨线程状态。
- TypeScript 负责页面渲染、交互状态、筛选和窗口内操作。
- Tauri command 用于请求/响应式操作，Tauri event 用于后台状态推送。
- Windows/macOS 差异只出现在 `platform` 适配模块，不让页面直接依赖系统 API。

相比 Electron，该方案保留当前项目骨架、体积更小；相比纯 Web，能够可靠实现后台监听、托盘和全局快捷键。

## 架构

```text
TypeScript UI
  ├─ pages/components/state
  └─ tauri command/event client
          │
Tauri command boundary
          │
Rust application services
  ├─ clipboard listener -> history service -> rule engine
  ├─ pinned/recycle-bin/settings services
  ├─ window/tray/hotkey orchestration
  └─ platform adapters
          │
SQLite repository + platform clipboard/tray/hotkey/autostart APIs
```

Rust 后端启动时创建应用数据目录和全新的数据库，执行当前版本 schema 初始化。数据库连接由 repository 管理，写操作使用事务；上层 service 不直接拼接 SQL。

剪切板监听器运行在后台，不阻塞 UI。新文本经过空值过滤和 SHA-256 hash 后写入历史，随后调用规则引擎。处理完成后发出 `clipboard-updated`；固定区变化额外发出 `pinned-updated`。前端只根据事件刷新当前视图。

所有 command 返回可序列化的结果或统一错误对象。用户可见错误由前端转成通知；监听失败、快捷键冲突和开机启动不可用等系统能力错误需要保留具体原因，但不应导致应用退出。

## 数据模型

数据库文件放在 Tauri 的跨平台 app data 目录下，应用专属目录名为 `HappyClipboard`。首期数据库表如下：

### `clipboard_entries`

- `id INTEGER PRIMARY KEY`
- `content TEXT NOT NULL`
- `content_hash TEXT NOT NULL`
- `created_at TEXT NOT NULL`
- `updated_at TEXT NOT NULL`

索引：`created_at`、`content_hash`。每次捕获一条复制记录；相同文本仍保留每次复制事件，便于统计频次。

### `pinned_entries`

- `id INTEGER PRIMARY KEY`
- `content TEXT NOT NULL`
- `content_hash TEXT NOT NULL`
- `created_at TEXT NOT NULL`
- `updated_at TEXT NOT NULL`
- `source TEXT NOT NULL`
- `sort_order INTEGER NOT NULL`

`source` 使用 `manual`、`auto_daily`、`auto_weekly`、`auto_monthly`。

### `removed_entries`

- `id INTEGER PRIMARY KEY`
- `content TEXT NOT NULL`
- `content_hash TEXT NOT NULL`
- `pinned_at TEXT NOT NULL`
- `removed_at TEXT NOT NULL`
- `source TEXT NOT NULL`
- `reason TEXT NOT NULL`

### `auto_rules`

- `id INTEGER PRIMARY KEY`
- `enabled INTEGER NOT NULL`
- `period TEXT NOT NULL`
- `method TEXT NOT NULL`
- `threshold INTEGER NULL`
- `top_n INTEGER NULL`

### `settings`

- `key TEXT PRIMARY KEY`
- `value TEXT NOT NULL`

默认设置包含历史保留天数、选择模式、监听状态、主窗口快捷键、固定区快捷键和快窗尺寸/置顶状态。

## Rust 模块边界

- `src-tauri/src/domain/`：模型、枚举、hash、规则计算和输入校验；无 Tauri 依赖。
- `src-tauri/src/storage/`：SQLite schema、repository、事务、查询映射。
- `src-tauri/src/services/`：历史、固定区、回收站、设置和规则服务。
- `src-tauri/src/platform/`：剪切板、托盘、全局快捷键、开机启动、窗口控制的系统适配。
- `src-tauri/src/commands.rs`：面向前端的窄 command 接口，不包含 SQL 或复杂业务逻辑。
- `src-tauri/src/events.rs`：事件名和 payload 定义。
- `src/`：页面、组件、状态管理、Tauri client、样式和通用 UI。

服务 API 以业务操作为单位，例如 `list_history(date, query)`、`create_pinned(content)`、`restore_removed(id)`、`save_rules(rules)`，不向前端暴露数据库表操作。

## 页面与交互

- 主窗口采用左右双栏：左侧历史，右侧固定区；顶部提供监听、快窗、回收站、设置和刷新入口，底部显示监听状态。
- 设置、回收站、固定区快窗使用独立 Tauri 窗口，沿用统一的视觉 token、按钮状态、列表卡片和错误通知。
- 选择模式支持 checkbox 和单击复制两种模式；模式逻辑由前端呈现，复制动作统一调用后端 command。
- 固定区排序在前端产生有序 id 列表，后端以事务一次性保存 `sort_order`。
- 快窗使用独立窗口状态保存宽高和置顶状态；窗口拖动、关闭和快捷键行为交由平台窗口 API 处理。

## 系统集成策略

- 剪切板：平台 adapter 提供 `read_text`、`write_text` 和监听循环；macOS/Windows 的实现可替换，但向 service 暴露相同接口。
- 托盘：应用启动时创建图标和菜单，菜单至少包含显示主窗口、显示固定区、暂停监听和退出。
- 全局快捷键：启动时读取 settings 注册两个快捷键；注册失败返回冲突信息并允许应用继续运行。
- 开机启动：通过平台 adapter 查询和设置；Windows 使用用户级启动机制，macOS 使用用户级 LaunchAgent 或对应 Tauri 能力，禁止把平台路径写入前端。
- 静默启动：从托盘启动参数进入后台，不强制打开主窗口；用户通过托盘或快捷键唤起。

## 错误处理

- 数据库初始化失败：显示阻断性错误并退出，避免在未知状态下运行。
- 单次读写失败：返回结构化错误，前端显示可重试提示。
- 剪切板暂时不可读：记录调试日志并继续监听，不新增空记录。
- 快捷键注册失败：显示具体快捷键和冲突状态，保留其他功能。
- 自动规则异常：跳过当前规则并记录错误，不影响历史写入。
- 导致事务失败的操作全部回滚，前端只在 command 成功后刷新列表。

## 测试与验收

Rust 单元测试覆盖：hash 稳定性、空内容过滤、日期窗口、阈值规则、Top N 规则、规则优先级和排序校验。

Rust 集成测试使用临时 SQLite 数据库覆盖：初始化、历史增删改查、固定区操作、回收站恢复/清空、规则保存和保留天数清理。

前端测试覆盖：搜索和日期筛选、选择模式、事件触发后的刷新、command 参数组装和错误提示。构建验收至少执行 `npm run build` 与 `cargo test`。

功能验收标准：Windows 和 macOS 均可启动；新数据库自动创建；文本复制可被记录并显示；固定、规则、回收站、设置、托盘、快捷键和快窗主流程可用；单个平台能力失败不会破坏数据库和主窗口功能。

## 实施顺序

1. 清理 Tauri 示例并建立 Rust domain/storage/services 骨架。
2. 完成全新 SQLite schema、repository 和领域测试。
3. 完成历史/固定区/回收站/规则 command 与前端主窗口。
4. 完成设置、快窗和窗口状态。
5. 接入剪切板监听、复制、托盘、快捷键和开机启动。
6. 运行 Rust/前端验证，补齐 Windows/macOS 打包配置和文档。

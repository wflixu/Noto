# 技术架构与数据模型

> 状态：拟定方案，尚未实机验证。MoUI / MoMark 的版本与集成方式必须在 Phase 0 验证并锁定。
> 本文保留上一轮技术方案中仍然成立的部分，并补充 Agent CLI 与更明确的数据安全约束。

## 1. 技术选型（拟定）

| 决策项 | 方案 | 状态 |
| --- | --- | --- |
| 编程语言 | MoonBit | 方向已定 |
| UI 框架 | MoUI | 方向已定 |
| Native Renderer | Skia（MoUI 原生主线） | 首选，Phase 0 验证 |
| 编辑器 | `wzzc-dev/moui_richtext` 0.11.5（`MarkdownDocumentSession` + controlled editor），经 Noto Editor Adapter 接入；MoMark 作参考实现 | 已加依赖，Phase 0 验证往返 |
| 状态管理 | MoUI 的 TEA：Model / Msg / update / Effect / Subscription | 方向已定 |
| Agent 自动化 | 独立 CLI（暂定名 `noto`），与 App 共用 Core | 方向已定 |
| 正文存储 | Markdown 文件 | 确定 |
| 图片与附件 | Vault 内 `assets/` 集中目录 | 确定 |
| 模板 | 隐藏的应用数据目录中的 Markdown 文件 | 确定 |
| 索引 | SQLite（可重建缓存） | 建议 |
| 全文搜索 | SQLite FTS5（含中文分词方案待验证） | 建议 |
| 文件监听 | 平台原生文件监听适配层 | 待验证 |
| 图谱布局 | 简单力导向布局 | 后续 |
| Git | 不引入 | 确定 |
| 云同步 | 暂不做 | 确定 |

约束：

- 优先使用 MoUI 官方公开 API，不随意修改框架源码。
- 不跟随 MoUI / MoMark 的 main 分支滚动升级；固定到经过验证的版本或 commit，升级单独评审。
- `core` 不依赖 MoUI，以便独立测试与未来迁移。
- 不为抽象而抽象，先保证模块边界清晰。

## 2. 分层

```text
Application（UI、导航、命令）
        │
        ▼
Editor Adapter（Noto 自己的编辑器适配层）
        │
        ▼
MoMark / moui_richtext

Application
        │
        ▼
Knowledge Core（链接、反链、搜索、日记、标签、模板）
        │
        ▼
Storage（Markdown 文件、SQLite 索引缓存、配置）
        │
        ▼
Platform（macOS 文件系统、文件监听）
```

外部 Agent 的路径是：`Agent → noto CLI → Knowledge Core`，与 App 使用同一套 Core；
模型与网络请求都在 Noto 之外，不由 Noto 发起。详见 [Agent CLI 与 AI 接入](./03-agent-cli.md)。

## 3. 项目结构（目标）

仓库使用单一 MoonBit 模块 `wflixu/noto`，包路径即目录路径。完整的分层规则、
构建命令与 CI 约定见 [仓库结构、构建与 CI](./08-engineering.md)。

```text
Noto/
├── app/                         # MoUI TEA 应用：Model/Msg/update/view（当前为最小编辑器 MVP）
├── editor/                      # Noto Editor Adapter：唯一导入 moui_richtext 的层（当前已接入 MVP）
├── core/                        # 纯领域逻辑，不依赖 MoUI 与平台 IO
│   ├── vault/                   # 工作空间、路径、忽略规则
│   ├── document/                # 笔记身份、路径/标题、内容哈希与冲突判定
│   ├── markdown/                # 标题、标签、Wiki Link、Frontmatter 扫描与原始位置
│   ├── links/                   # 链接解析、别名、锚点、歧义与反向链接
│   ├── tags/                    # 标签规范化与聚合
│   ├── outline/                 # 大纲结构
│   ├── daily/                   # 日期规则、日期格式、一天一篇路径计算
│   ├── search/                  # 查询语义、排序与过滤（不依赖 SQLite）
│   ├── templates/               # 模板变量
│   ├── collections/             # 集合定义与筛选（P2）
│   └── graph/                   # 图谱节点与边（后续）
├── infrastructure/              # 平台与 IO 适配器
│   ├── fs/                      # 原子写、哈希、目录扫描
│   ├── sqlite/                  # SQLite + FTS5 索引缓存（Phase 0 验证）
│   ├── watcher/                 # 文件监听
│   ├── appdata/                 # 应用支持目录、窗口状态、最近打开
│   └── ipc/                     # CLI 与运行中 App 的打开 / 定位
├── cmd/noto/                    # `noto` CLI：参数解析、JSON 输出、退出码
├── macos_skia/                  # macOS 原生入口，只装配 app
├── tests/                       # 跨包测试与回归资产：Markdown 语料、测试 Vault、CLI 端到端
├── scripts/                     # 本地与 CI 脚本（目录边界检查、统一校验）
├── design/                      # HTML 交互原型与预览图（仅设计参考，不参与构建）
├── docs/noto-2.0/               # 产品与技术设计文档
├── .github/workflows/ci.yml     # CI
└── moon.mod / moon.work / moui.project.json
```

依赖方向：

```text
macos_skia ──▶ app ──┬──▶ core
                     ├──▶ editor ──▶ core
                     └──▶ infrastructure ──▶ core

cmd/noto ─────────────────┬──▶ core
                          └──▶ infrastructure
```

- `core` 不得导入 MoUI、平台入口、`app`、`editor`、`infrastructure` 或 `cmd`。
- `infrastructure` 实现 `core` 定义的端口，不承载业务规则，不导入 UI。
- `editor` 封装 MoMark / `moui_richtext`；只有这一层导入编辑器库。
- `app` 是 MoUI TEA 组合根，可导入 `core`、`editor`、`infrastructure`。
- `cmd/noto` 只依赖 `core` 与 `infrastructure`，无头运行，不导入 App 或 MoUI。
- `macos_skia` 保持薄，只装配 `app`。
- 上述内部依赖规则由 `scripts/check-architecture.py` 校验，`./scripts/verify.sh` 与 CI 都会执行。

> 当前包为 `app/`、`editor/`、`cmd/noto/`、`macos_skia/`，其中 `editor/` 已是最小适配器、
> `app/` 已是最小编辑器 MVP。`core/`、`infrastructure/`、`tests/` 目录已预留，具体子包在首次有
> 实际逻辑时创建，不在仓库里预建空包；其他子包按需创建。

## 4. 应用状态与消息

> 当前 `app/` 是编辑器 MVP + 三栏主界面框架（session、selection、文档路径、保存基线、图片 base_dir、
> 源码模式、磁盘冲突、撤销历史、状态提示，以及左右栏可见性与右侧「文档 / 图谱」标签状态）；
> 完整界面结构与状态拆分
> 以 [界面设计](./07-ui-design.md) 为准，下面给出 TEA 状态的目标划分，随功能实现逐步落位。

采用显式 TEA：

```text
AppModel
├── WorkspaceState      # root_path、file_tree、active_workspace
├── NavigationState     # current_page、selected_note
├── EditorState         # open_tabs、active_tab、documents
├── SidebarState        # visible、width
├── InspectorState      # visible、active_panel
├── SearchState
└── SettingsState
```

```text
AppMsg
├── WorkspaceMsg
├── NavigationMsg
├── EditorMsg
├── FileMsg
├── SearchMsg
├── DailyNotesMsg
├── GraphMsg
└── SettingsMsg
```

业务状态集中在 Model；`update` 处理 Msg；文件读写、IPC、文件监听等副作用通过 Effect 和 Subscription 执行。
编辑器模块要有清晰的边界，避免 MoMark 的应用级状态侵入 Noto 的应用状态。

Agent CLI 不属于 TEA 应用状态：它是独立的命令行入口，调用同一个 Core，不依赖 App 是否运行，
也不读取 App 的私有内存状态。

## 5. 编辑器边界

### 5.1 分工

| 层 | 负责 |
| --- | --- |
| Noto App | 文档路径、工作空间、文件加载保存、标签页、快捷键与命令注册、冲突检查、自动保存 |
| Noto Editor Adapter | 桥接 Noto 的文档会话与 MoMark / moui_richtext |
| MoMark / moui_richtext | 富文本编辑、光标选区、输入事务、Markdown 语法映射、源码位置映射 |

Noto 自己的快捷命令和补全逻辑（`[[`、`![[`、图片粘贴）必须由 Noto 的命令系统统一管理，
避免与 MoMark 原有命令冲突。

### 5.2 文档同步

```text
Markdown File
     │ 读取
     ▼
Markdown Parser
     │
     ▼
MarkdownDocumentSession
     ├── RichText Document
     ├── Selection / Cursor
     ├── Undo / Redo
     └── 源码位置映射
     │ 序列化
     ▼
Markdown File
```

不能另外建立一套富文本数据库作为正文存储。SQLite 只存索引缓存。

### 5.3 往返要求（硬性验收）

必须验证：`Markdown → Parse → Edit → Serialize → Markdown`。

重点覆盖：

- 嵌套列表、任务列表
- 表格
- 代码块（含语言标记与末尾换行）
- 图片、附件、Wiki Link
- 数学公式、Mermaid
- HTML 块
- YAML Frontmatter

特别重要：**用户没有编辑的区域不能被重写或格式化。**
这要求编辑器能提供稳定的源码位置映射；如果 MoMark / moui_richtext 当前做不到，
要在 Phase 0 决定：缩小首版编辑范围、引入源码块保留策略，或调整编辑器选型。
这是整个技术方案最大的验证点之一。

### 5.4 编辑器还必须验证

- 中文输入法组合输入（正在输入时不破坏选区与光标）。
- 撤销 / 重做跨富文本与 Markdown 场景正确。
- 代码块、表格中的输入与退出。
- 图片粘贴 / 拖拽后的光标位置。
- 大文档滚动与编辑性能。

## 6. 数据存储

### 6.1 工作空间（Vault）

```text
MyKnowledge/
├── Daily/
│   └── 2026-12-30.md
├── Development/
│   └── MoonBit.md
├── assets/
│   ├── images/
│   └── files/
└── .noto/
    ├── templates/
    │   └── daily.md
    └── data/
        ├── index.db
        └── collections/         # 若启用集合：定义与视图配置
```

| 位置 | 内容 | 文件树显示 |
| --- | --- | --- |
| 普通目录 / `.md` | 用户笔记，唯一正文来源 | 显示 |
| `assets/` | 图片和附件 | 默认隐藏 |
| `.noto/` | 当前 Vault 的配置、模板、集合定义与索引缓存 | 隐藏 |

应用级数据（窗口状态、最近打开的 Vault、全局设置）放在
`~/Library/Application Support/noto/`。Noto 不保存模型 API Key。

> 待确认：模板是放在 Vault 的 `.noto/templates/`（随库迁移）还是应用支持目录（全局共享）。
> 当前推荐前者；详细讨论见 [待确认问题](./06-open-questions.md)。

集合若保留，其定义和视图配置属于 Vault 配置而不是索引缓存，默认放在
`.noto/data/collections/`；是否启用及范围见 [待确认问题](./06-open-questions.md)。

### 6.2 SQLite 是缓存，不是数据源

```sql
CREATE TABLE notes (
    id TEXT PRIMARY KEY,
    path TEXT UNIQUE NOT NULL,
    title TEXT,
    content_hash TEXT,
    modified_at INTEGER
);

CREATE TABLE links (
    source_id TEXT NOT NULL,
    target_id TEXT,
    target_path TEXT,
    target_title TEXT
);

CREATE TABLE tags (
    note_id TEXT NOT NULL,
    tag TEXT NOT NULL
);

CREATE TABLE headings (
    note_id TEXT NOT NULL,
    heading TEXT NOT NULL,
    level INTEGER,
    position INTEGER
);

CREATE VIRTUAL TABLE notes_fts USING fts5(title, content, path);
```

- 所有表都可以从 Markdown 重新生成；数据库损坏时重新扫描即可恢复。
- 不允许把 SQLite 当作正文的唯一来源。
- `notes.id` 是索引内部标识，不写入 Markdown；文件重命名时由文件监听和路径解析更新。
- 链接解析（`[[标题]]`、别名、锚点）在 Core 中实现，结果写入缓存；
  同名歧义要记录或交给用户选择，不能随意猜测。

### 6.3 中文全文搜索需要专门验证

SQLite FTS5 默认分词对中文支持有限。Phase 0 需要验证至少一种方案：

- FTS5 trigram tokenizer（适合较长子串匹配，但短词表现需测试）。
- 预先分词（例如用户态的分词器）后写入索引。
- 若 MoonBit 的 SQLite 绑定/编译不支持所需能力，退回自建内存 / 磁盘索引。

验收用例应包含中文单字、双字词、混合英文、代码片段和标点。

## 7. 文件变更与保存安全

### 7.1 统一变更流程

```text
File System Events
       │
       ▼
Change Debounce
       │
       ▼
Change Classifier（Created / Modified / Deleted / Renamed）
       │
       ▼
Reindex
       │
       ▼
Update SQLite
       │
       ▼
Notify UI
```

应用自身的保存事件要和外部文件监听协调，避免保存后重复索引或把外部修改误判为冲突。

### 7.2 外部修改保护

1. 打开文件时记录内容哈希。
2. 保存前重新检查磁盘文件哈希。
3. 哈希变化说明磁盘文件被外部修改：不直接覆盖，提示用户重新加载或比较后处理。
4. 文件被删除或重命名时，更新 UI 与索引，不静默重建旧文件。
5. 重命名 / 移动后，链接是否批量更新必须明确、可预览、可撤销；无法确认对应关系时保留原链接并标记失效。

CLI 与 App 共用同一套 Core 和哈希检查：CLI 的 `--if-match` 语义与 App 保存时的冲突检测一致。
Agent 也可能绕过 CLI 直接编辑 Markdown，这种情况同样按外部修改处理。CLI 与 App 同时访问
SQLite 索引时的锁 / 重试策略在 Phase 0 验证并在 [Agent CLI 文档](./03-agent-cli.md) 中约束。

### 7.3 自动保存

- 编辑后防抖保存，保存失败要有可见状态和重试策略。
- 应用异常退出后，尽量从临时文件恢复未保存内容；不覆盖磁盘上的外部新版本。

## 8. 索引与搜索流程

1. 扫描 Vault 内 Markdown，排除 `.noto/`、`.obsidian/`、`.trash/` 及约定忽略项。
2. 解析标题、Frontmatter、正文、标签、Wiki Link、标题锚点。
3. 写入 SQLite 结构与 FTS 索引。
4. 文件变更后增量更新；必要时提供"重建索引"命令。
5. 搜索支持标题和正文，结果能定位到文档（后续到位置）。
6. CLI 与 App 共用索引和搜索逻辑；CLI 的搜索 / 反链结果与 App 一致。

## 9. 风险与 Phase 0 验证清单

| 风险 | 验证 |
| --- | --- |
| MoUI / MoMark 版本兼容 | 用当前最新版实际集成，锁定可工作的版本 / commit |
| 编辑器源码映射与往返 | 复杂 Markdown 语料往返；未编辑区域零改动 |
| 中文输入法 | 微软拼音等输入法组合输入、光标、候选词切换 |
| 中文全文搜索 | FTS5 方案可行性；MoonBit 下 SQLite 可用性 |
| 文件监听与冲突 | 外部编辑器修改、重命名、删除、并发保存 |
| 无头 CLI 与索引并发 | 不启动 App 时读写 / 搜索；与运行中 App 同时访问 SQLite 的锁与重试 |
| CLI 与运行中 App 通信 | `noto open` 的 IPC / URL scheme 可行性；App 未启动时的行为 |
| 外部 Agent 端到端 | 用 Claude Code / Codex 按使用说明完成搜索 → 读取 → 创建 / 修改 |
| macOS 打包 | 应用签名、公证、图标、安装包 |
| Skia 体积与启动 | 包体、内存、启动时间基线 |
| YAML Frontmatter | 解析与保留原始格式，不无谓重写 |

若其中任何一项无法满足，需要在进入正式开发前调整选型或收窄范围，而不是边做边赌。

## 10. 测试策略

- `core` 每个模块独立单元测试：链接解析、反链查询、标签、日记日期、模板变量、搜索、冲突判断。
- 往返测试语料库成为长期回归资产；任何编辑器或序列化改动都要跑。
- 文件系统测试使用临时 Vault 目录，覆盖创建、修改、删除、重命名、外部修改与冲突。
- CLI 契约测试：参数、JSON 输出、退出码、路径边界、`--if-match` 冲突、无头运行与原子写入。
- 用真实外部 Agent 跑一遍端到端流程，确认仅凭 CLI 使用说明即可工作。
- 性能测试关注大 Vault 扫描、搜索、文件树更新与大文档滚动。

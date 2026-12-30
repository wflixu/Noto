# Agent CLI 与 AI 接入

> 状态：方向草案（2026-12-30 修订）。此前"应用内置大模型 / Provider / 聊天面板"的
> 理解已废弃，以本文为准。

## 1. 边界

Noto 的"AI 接入"不是把模型装进应用，而是：

**Noto 提供一个 Agent 可调用的命令行工具（CLI），让外部 Agent（如 Claude Code、Codex）
能够查询和操作这个知识库里的 Markdown 文档。**

分工：

| 角色 | 负责 |
| --- | --- |
| 外部 Agent | 选择模型、组织提示与上下文、推理、决定调用哪个命令、向用户请求授权 |
| Noto CLI | 解析参数、定位 Vault、执行文档操作、输出结构化结果、保证路径与写入安全 |
| Noto App | 正常打开和编辑同一个 Vault；通过文件监听感知 CLI 造成的变更 |
| Noto Core | 应用和 CLI 共用的一套业务逻辑（文件、链接、搜索、日记、模板等） |

Noto 自身：

- **不内置大模型运行时**。
- **不提供聊天面板或 AI 侧边栏**。
- **不管理 Provider、API Key、模型参数或 Prompt**。
- **不做 embedding、向量数据库或语义检索**。
- **不发起任何模型网络请求**。
- **不自动在后台修改笔记**。

模型、上下文和成本都由用户选择的 Agent 负责。Noto 提供的是可靠、可脚本化、可被机器
理解的文档操作接口。

## 2. 设计原则

1. **CLI 是正式的一等入口**：和 GUI 使用同一套 Core，不另写一套笔记逻辑。
2. **默认无头**：读写、搜索等命令不需要启动 GUI；不需要守护进程。
3. **机器可读**：支持 `--json`，结构稳定、可版本化；退出码有明确含义。
4. **默认安全**：操作限定在当前 Vault 内；不隐式覆盖、不隐式创建、不隐式改写链接。
5. **Markdown 保真**：读取返回原始正文；写入只在用户/Agent 明确给出的内容上生效，
   不自动格式化、不规范化、不改写未涉及区域。
6. **并发保护**：写入需要基于读取时的内容版本，检测到外部修改时返回冲突而不是覆盖。
7. **不抢应用的工作**：CLI 写文件后由 App 的文件监听自然更新；CLI 不依赖 App 的私有状态。
8. **版本公开**：CLI 命令和 JSON 协议有版本号；升级不悄悄改变语义。
9. **不是插件 API**：CLI 是自动化接口，不是第三方插件、脚本或主题的扩展机制。

## 3. 架构位置

```text
外部 Agent（Claude Code / Codex / 其他）
                │
                ▼
           noto CLI
                │
                ▼
        Noto Core（共享）
      ├── Vault / 文件读写 / 路径解析
      ├── 搜索、链接、反链、标签
      ├── 日记、模板、附件
      └── 冲突检查、索引
                │
                ▼
   Markdown 文件（唯一正文数据源）
   SQLite 索引（可重建缓存）

Noto App ──同一套 Core──▶ 同一个 Vault
```

- CLI 是薄层：负责参数解析、JSON 输出、退出码、错误映射；业务规则在 Core 中。
- CLI 与 App 必须使用同样的路径解析、链接解析、日记日期、模板变量、冲突检查逻辑。
- CLI 不应读取或修改 App 的私有内存状态。与运行中 App 的交互只用于"打开 / 定位"这类 UI 请求。

## 4. 命令面（草案）

可执行文件暂定名 `noto`。命令名和细节在 Phase 0/Phase 3 开始前定稿，但下面的能力边界是方向。

### 4.1 Vault 与状态

```text
noto vault current --json
noto vault list --json
noto index status --json
noto index rebuild --json
```

- Vault 选择顺序：`--vault <path>` > 环境变量 `NOTO_VAULT` > App 记录的最后活动 Vault。
  无法确定时返回错误，不猜测。
- 所有路径参数使用 Vault 相对路径；输出也使用 Vault 相对路径。

### 4.2 笔记查找与读取

```text
noto notes list [--folder <dir>] [--tag <tag>] --json
noto notes search <query> --json
noto notes read <path> --json
```

- `list`：列出笔记及路径、标题、修改时间等元数据。
- `search`：使用与 App 相同的全文搜索；返回路径、命中片段与位置（位置精度后续增强）。
- `read`：返回完整 Markdown 正文、内容哈希、修改时间等。
  `--json` 时正文作为字段返回，避免转义歧义；不修饰正文。

### 4.3 创建与修改

```text
noto notes create <path> [--template <name>] [--content-from <file|->] --json
noto notes update <path> --content-from <file|-> --if-match <hash> --json
```

- `create`：目标已存在时必须失败，不隐式覆盖。
- `update`：必须携带 `read` 返回的 `--if-match <hash>`；哈希不匹配时返回冲突（非零退出码），
  不写入。
- 正文从文件或标准输入传入；写入是原子的（临时文件 + 替换），避免半截文件。
- 首版不提供"无条件强制覆盖"命令；需要确认的特殊情况另行设计显式参数，不设为默认。
- 不做自动格式化；不重排换行、不补空行、不改写未修改内容。

### 4.4 移动与删除（建议后置）

```text
noto notes move <from> <to> [--if-match <hash>] --json
noto notes delete <path> [--if-match <hash>] --json
```

- 默认不自动修改其他笔记中的链接；返回受影响的链接列表，由调用方决定后续操作。
- 是否支持 `--update-links` 及其预览语义，后续单独确认。
- 删除前是否进废纸篓由桌面端规范决定；CLI 至少要避免路径越界与误删，并在文档中写清楚。

### 4.5 知识结构查询

```text
noto links backlinks <path> --json
noto links outgoing <path> --json
noto tags list --json
noto daily path [--date YYYY-MM-DD] --json
noto daily open [--date YYYY-MM-DD] --json
noto templates list --json
```

- 反向链接应返回来源路径、上下文片段、链接目标 / 别名。
- `daily open` 只在不存在时创建，日期默认使用本地时区；与 App 的每日笔记逻辑一致。
- 模板变量仅供模板渲染，不执行脚本。

### 4.6 打开与定位（可选）

```text
noto open <path> [--line <n>] [--column <n>]
```

- 若 App 正在运行，请求其打开并聚焦对应笔记（优先通过 IPC / URL scheme 实现）。
- 若 App 未运行，可以启动 App 后再打开；也可明确支持"无头环境下直接报错"。
- 具体通信方式在 Phase 0 验证；不要求 CLI 的读写命令依赖此入口。

### 4.7 全局参数

| 参数 | 作用 |
| --- | --- |
| `--json` | 输出结构化 JSON；Agent 调用时建议始终使用 |
| `--vault <path>` | 指定 Vault，覆盖默认解析 |
| `--quiet` | 不输出非必要提示 |
| `--dry-run` | 展示将执行的操作与影响，不写磁盘（对写命令适用） |

是否所有命令都支持 `--dry-run` 需按命令定义；写入命令至少应支持。

## 5. 输出与退出码

### 5.1 JSON 包装

`--json` 模式下，成功和失败都输出一个 JSON 对象，便于 Agent 解析：

```json
{
  "protocol": 1,
  "ok": true,
  "data": {
    "path": "Development/MoonBit.md",
    "hash": "sha256:...",
    "title": "MoonBit",
    "content": "..."
  }
}
```

```json
{
  "protocol": 1,
  "ok": false,
  "error": {
    "code": "conflict",
    "message": "The file changed since it was read.",
    "details": { "path": "Development/MoonBit.md" }
  }
}
```

- 字段只增不删是兼容方向；协议版本在必要时提升。
- `error.code` 使用稳定枚举：如 `not_found`、`conflict`、`invalid_path`、
  `outside_vault`、`already_exists`、`usage`、`io_error`、`index_error`。
- 非 `--json` 模式默认输出适合人阅读的文本。

### 5.2 退出码（草案）

| 退出码 | 含义 |
| --- | --- |
| `0` | 成功 |
| `1` | 未分类错误 |
| `2` | 参数或用法错误 |
| `3` | 笔记 / 资源不存在 |
| `4` | 前置条件冲突（包括哈希不匹配） |
| `5` | Vault 或路径越界 / 无效 |
| `6` | I/O 或索引错误 |

Agent 应依据退出码和 `error.code` 判断，而不是解析人类可读文本。

## 6. 路径与写入安全

### 6.1 Vault 边界

- 只允许操作当前 Vault 内的路径；拒绝绝对路径、`..` 越界、指向 Vault 外部的符号链接。
- 每次操作解析真实路径后再检查是否仍在 Vault 内。
- 不操作 `.obsidian/`、`.trash/` 等只读 / 忽略目录；`.noto/` 中的正文以外数据不得被当作笔记暴露。
- 不执行 shell、不加载脚本、不提供任意命令执行入口。

### 6.2 写入规则

- 所有写入是显式命令；不提供隐式的"保存时顺手修正"。
- 使用内容哈希做乐观并发控制；冲突时不自动合并、不覆盖。
- 使用临时文件 + 原子替换；保留原文件的用户权限。
- 如果 App 与 CLI 同时操作，两者共用同一套冲突检查；第三方编辑器直接改文件时，
  由文件哈希与文件监听发现变化。
- 当外部修改发生在"哈希检查"与"最终替换"之间时，仍需尽量缩小竞态窗口；
  文件锁策略在实现阶段确定并测试。

### 6.3 谁负责确认

是否允许 Agent 修改笔记，由外部 Agent 的授权机制和用户决定；Noto 不替 Agent 做
对话级确认。Noto 的职责是：

- 每个写操作都是显式命令，不偷偷写入。
- 读、写、移动、删除均可从调用记录和文件变更中看出来。
- 不发生越界访问、不静默覆盖、不隐式格式化。

## 7. CLI 与运行中 App

- **读写不依赖 App**：Agent 在没有打开 Noto 的情况下也能完成查询、创建、修改。
- **App 打开时**：CLI 写入是外部文件变更；App 通过文件监听刷新内容、索引和界面。
  两边不各自维护一份正文副本。
- **SQLite 并发**：CLI 与 App 可能同时访问索引缓存。需要共享锁、重试或让其中一方独占；
  Phase 0 验证并固定策略；缓存不可用时 CLI 仍应能直接基于文件完成读写。
- **`noto open`** 只影响 UI：找不到运行中的 App 时是否自动启动，作为 UX 决策单独确认。
- **避免回声**：App 保存、CLI 写入、监听器回调之间要有来源标识 / 去抖，避免重复索引和循环触发。

## 8. 安装与集成

- CLI 随 Noto.app 一起分发（放在应用包内），并提供把 `noto` 加入 PATH 的安装方式；
  也可以提供独立构建的二进制。
- 安装 / 卸载 CLI 的方式、是否需要管理员权限，在实现阶段确认。
- `noto --version --json` 返回 CLI 版本、协议版本与 Vault 无关的信息。
- 官方集成方式就是让 Agent 调用 `noto ... --json`。不要求 Noto 内置 MCP Server；
  如需 MCP 适配，由外部工具基于 CLI 包装。
- 给 Agent 的使用说明应包含：如何发现 Vault、常用命令、读写冲突语义、路径约束。
  示例（给 Claude Code / Codex 的指令）：

```text
Use the `noto` CLI to work with this knowledge base.
Always pass `--json`; read a note before updating it and use its hash with `--if-match`.
Do not edit files outside the vault. Ask before deleting or moving notes.
```

## 9. 典型工作流

1. 用户在 Claude Code 中提出："找出所有提到 MoonBit 的笔记，把今天的开发记录链接到 [[MoonBit]]。"
2. Agent 调用 `noto notes search "MoonBit" --json` 找相关笔记。
3. `noto notes read Daily/2026-12-30.md --json` 获取正文和哈希。
4. Agent 生成修改后的 Markdown，调用 `noto notes update ... --if-match <hash>`。
5. 若期间文件被改动，CLI 返回 `conflict`，Agent 重新读取后再决定，不盲目重试覆盖。
6. `noto open Daily/2026-12-30.md` 让 Noto 界面显示结果。
7. 如果 Noto 正打开该笔记，文件监听让界面刷新到新内容。

## 10. 分期

### P0（MVP）

- `vault current`、`notes list / search / read / create / update`、`links backlinks`。
- `--json`、稳定退出码、内容哈希与 `--if-match`、Vault 路径边界。
- 无头运行；CLI 写入后 App 打开时能感知变更。
- `--version`、安装说明，以及一份给 Agent 的使用说明。
- 用真实外部 Agent（Claude Code 或 Codex）完成一次"搜索 → 读取 → 创建 / 修改"的端到端验证。

### P1

- `tags`、`daily`、`templates`、`attachments import` 等知识管理命令。
- `noto open` 与运行中 App 的 IPC。
- `notes move / delete`、链接影响报告。
- `--dry-run` 覆盖所有写命令；索引并发策略完善。

### P2 / 后续

- 更丰富的查询过滤、批量操作（必须可预览，默认不执行隐式链接改写）。
- MCP 等适配层（由外部实现，不在 Noto 内内置）。
- 移动端场景下的 CLI / 远程调用方式（随移动端另行设计）。

## 11. 验收标准

- 不启动 Noto 也能通过 CLI 完成搜索、读取、创建和修改。
- `--json` 输出可稳定解析；失败时返回错误码与退出码，不会混入人类提示文本。
- `update` 没有正确的 `--if-match` 时一定失败，且原文件保持不变。
- 任何路径越界尝试被拒绝。
- CLI 写入后不改变未指定的字节；不自动格式化 Markdown。
- Noto App 打开时，CLI 的变更能在界面中反映；App 与 CLI 并发时不丢失任何一方写入。
- 一个真实 Agent 可以仅依据使用说明完成典型工作流，无需读取 Noto 内部实现。
- Noto 自身不包含模型请求、API Key 或内置聊天界面。

## 12. 明确不做（Noto 内）

| 能力 | 决策 |
| --- | --- |
| 内置 LLM / 聊天面板 / Provider 配置 | 不做，由外部 Agent 负责 |
| API Key 存储、模型参数与 Prompt 管理 | 不做 |
| embedding、向量库、语义搜索 | 不做 |
| 自主 Agent / 后台自动改写 | 不做 |
| MCP Server（第一版） | 不做；可由外部基于 CLI 适配 |
| 插件 / 脚本运行环境 | 不做 |

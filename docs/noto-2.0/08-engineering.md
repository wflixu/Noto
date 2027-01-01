# 仓库结构、构建与 CI

> 状态：工程前置（2027-01-01）。本文记录目录分层、包依赖规则、本地构建与 CI 约定，
> 不涉及业务功能实现。
>
> macOS 窗口采用自绘单行标题栏：`macos_skia/main.mbt` 通过 `transparent_titlebar=true` 隐藏原生
> 标题文字并保留原生交通灯，`app.window_drag_source()` 接入 MoUI 的 `WindowDragRegionSource`，
> 由 `app/` 把顶栏中段声明为可拖动区域（实测可拖动窗口）；不要直接删除原生标题栏或关闭交通灯。
>
> 当前 `app/` 是最小 Markdown 编辑器 MVP（可新建 / 打开 / 保存 / 另存为本地 Markdown，
> 支持源码模式、维基链接、撤销重做与磁盘冲突检测，也内置示例文档），并已搭起三栏主界面框架
> （左侧文件 / 资料库栏、中间标签栏与编辑区、右侧文档 / 图谱笔记信息；左右栏可折叠，
> 文件树已接入真实目录列表与递归展开/打开 Markdown，知识库路径通过 `SettingsServices` 持久化；
> 多标签页保留每页独立的正文、光标、模式与撤销历史；文件树右键菜单支持复制路径与确认后删除笔记）；属性与资料库数据暂为占位。`editor/` 是其 `moui_richtext` 适配层；CLI 仍只有
> `--version` / `--help`。`core/`、`infrastructure/`、`tests/` 目录已预留，具体包在首次有实际逻辑时创建。

## 1. 基线版本

| 项 | 版本 / 位置 |
| --- | --- |
| MoonBit `moonc` | `1.0.0-rc1+3c0520448`（固定于 `.moonbit-version`，CI 安装并校验同一版本） |
| MoonBit CLI（`moon`） | `0.1.20261126`（对应上述 `moonc`，本地验证基线） |
| MoUI / `moui_skia_renderer` | `0.11.5`（固定在 `moon.mod`，`moui.project.json` 保持一致） |
| `moui_richtext` | `0.11.5`（Markdown 所见即所得编辑器的编辑引擎，`moon.mod` 固定） |
| `moonbitlang/x` | `0.5.6`（固定在 `moon.mod`） |
| 构建目标 | native / macOS |
| CI | [`.github/workflows/ci.yml`](../../.github/workflows/ci.yml) |

依赖版本以 `moon.mod` 为准，升级依赖必须单独提交并跑完校验；不在 CI 中追随最新版。

## 2. 目录结构（目标）

仓库使用单一 MoonBit 模块 `wflixu/noto`，包路径即目录路径
（例如 `core/links` → `wflixu/noto/core/links`）。

```text
Noto/
├── app/                         # MoUI TEA 应用：组合根（当前为最小编辑器 MVP）
├── editor/                      # Noto Editor Adapter（当前封装 moui_richtext）
├── core/                        # 纯领域逻辑，不依赖 MoUI（预留）
├── infrastructure/              # 平台与 IO 适配器（预留）
├── cmd/
│   └── noto/                    # `noto` CLI 可执行入口
├── macos_skia/                  # macOS 原生入口
├── tests/                       # 跨包测试与回归资产（预留）
├── scripts/
│   ├── check-architecture.py    # 包依赖边界校验
│   └── verify.sh                # 本地与 CI 共用的校验入口
├── design/                      # HTML 交互原型与预览图（仅设计参考，不参与构建）
├── docs/noto-2.0/               # 产品、界面与技术文档
├── assets/                      # 应用图标等资源
├── .github/workflows/ci.yml     # CI
├── .moonbit-version             # MoonBit 工具链（moonc）固定版本
├── moon.mod / moon.work / moui.project.json
└── AGENTS.md / README.md
```

各层职责与目标子包（子包在首次有真实代码时创建，不预建空包）：

> 当前实现焦点是 Markdown 所见即所得编辑器：第一阶段只落 `editor/` 适配层和最小编辑器垂直切片；
> 下表其他子包是按需目标，不是开工清单。编辑器验证通过后再展开外壳、CLI 与其他功能。

| 目录 | 职责 | 计划中的子包 |
| --- | --- | --- |
| `app/` | MoUI TEA 组合根：`Model` / `Msg` / `update` / `view` / Effect / Subscription，界面与交互 | 先保持单一根包，按文件拆分；只有不反向依赖根包的独立组件才提升为子包 |
| `core/` | 纯领域：App 与 CLI 共用的业务语义 | `vault/`、`document/`、`markdown/`、`links/`、`tags/`、`outline/`、`daily/`、`search/`、`templates/`、`collections/`、`graph/` |
| `editor/` | Noto Editor Adapter：隔离 `moui_richtext`（MoMark 仅作参考） | 当前已封装会话、选区、命令与编辑器视图；后续补文件会话与往返验证 |
| `infrastructure/` | 平台与 IO 适配器，实现 `core` 定义的端口 | `fs/`、`sqlite/`、`watcher/`、`appdata/`、`ipc/` |
| `cmd/noto/` | 无头 CLI：参数解析、JSON 输出、退出码 | 命令实现按功能分文件；测试与实现同包 |
| `macos_skia/` | macOS 入口：只装配 `app` 与 MoUI 宿主/渲染器 | 保持薄 |
| `tests/` | 跨包回归资产 | `fixtures/markdown/`、`fixtures/vaults/`、`cli/` |

`design/` 是界面方向的参考输入，不参与任何构建；`docs/` 用于设计文档。

## 3. 分层与依赖规则

依赖只能沿箭头方向：

```text
macos_skia ──▶ app ──┬──▶ core
                     ├──▶ editor ──▶ core
                     └──▶ infrastructure ──▶ core

cmd/noto ─────────────────┬──▶ core
                          └──▶ infrastructure
```

| 层 | 目录 | 可以导入的模块内层 | 关键约束 |
| --- | --- | --- | --- |
| `core` | `core/` | `core` | 不依赖 MoUI、窗口、平台入口或 IO；禁止 `wzzc-dev/moui*`、`wzzc-dev/window*` |
| `editor` | `editor/` | `core`、`editor` | 唯一允许导入 MoMark / `moui_richtext` 的一层 |
| `infra` | `infrastructure/` | `core`、`infrastructure` | 只做适配与装配，不承载业务规则；不导入 UI |
| `app` | `app/` | `app`、`core`、`infra`、`editor` | UI 与 TEA 状态只在这一层；编辑器库只能经 `editor` 间接使用 |
| `cli` | `cmd/noto/` | `core`、`infrastructure`、`cmd` | 无头运行，禁止依赖 App、编辑器或 MoUI；不读取 App 私有状态 |
| `entry` | `macos_skia/` | `app` | 只装配，不放业务逻辑 |

补充约定：

- `core` 需要文件系统、SQLite、文件监听、时钟等能力时，在 `core` 的使用方定义
  MoonBit trait 作为端口；`infrastructure` 提供实现；`app` 与 `cmd/noto` 负责装配。
- `app` 与 `cmd/noto` 共用 `core`，但互不导入；CLI 不依赖 App 是否运行。
- 纯逻辑留在 `core`，CLI 专用的格式化 / 协议代码留在 `cmd/noto`；
  不要为了复用把 UI 或平台依赖带进 `core`。
- 单一模块的理由：App 与 CLI 天然共享 `core`，MoonBit 编译器负责包级导入检查与
  循环依赖检测；先在包边界上约束清楚，不急着拆多个 `moon.mod`。

### 3.1 自动校验

[`scripts/check-architecture.py`](../../scripts/check-architecture.py)
读取每个 `moon.pkg` 的 `import` 与 `test-import`，把模块内包路径映射到上表的层：

- 违反允许导入矩阵（例如 `core` 导入 `app`、`cmd/noto` 导入 `app`）→ 失败；
- `core` 或 `cmd/noto` 导入 MoUI / 窗口包 → 失败；
- 出现未登记层的顶层包目录（或无法归类的模块内导入）→ 失败，提醒同步更新本文与脚本。

`./scripts/verify.sh` 和 CI 都会执行它。尚未自动校验的约定是“只有 `editor/` 导入编辑器库”：
MoMark / `moui_richtext` 的包名在 Phase 0 接入时确定，届时把它加入脚本的禁止列表。

### 3.2 MoonBit 约定

- 一个目录一个包；包路径 = 模块名 + 相对路径。
- 单元测试与代码同包（`*_test.mbt`），`test-import` 同样受层规则约束。
- 默认保持私有，只把跨包需要的内容标为 `pub`；变更公共接口后运行 `moon info`。
- `pkg.generated.mbti` 随代码入库；`./scripts/verify.sh` 会检查重新生成后的接口文件是否有漂移。
- 构建产物（`_build/`）、依赖缓存（`.mooncakes/`）、`dist/` 等不入库，见 `.gitignore`。

## 4. 构建与本地校验

### 4.1 一键校验

```sh
./scripts/verify.sh
```

需要本机已有 MoonBit 工具链、已运行过 `moon update`（或允许其自动同步依赖），
以及 macOS 的 Xcode / 命令行工具。脚本依次执行：

1. 校验本机 `moonc` 与 `.moonbit-version` 一致；
2. `python3 scripts/check-architecture.py`：包依赖边界；
3. `moon fmt --check`：格式；
4. `moon info`：生成公共接口并检查 `pkg.generated.mbti` 是否漂移；
5. `moon check --deny-warn`：类型检查，告警视为失败；
6. `moon test --target native`：全部 MoonBit 测试；
7. `moon build macos_skia --target native`：构建 macOS 应用；
8. CLI 冒烟：运行 `moon run cmd/noto --target native -- --version --json`，
   校验输出是 JSON 且满足 `protocol == 1`、`ok == true`、`data.name == "noto"`。

任一步失败即返回非零退出码；本地与 CI 跑的是同一个脚本，避免两套命令漂移。

首次构建会下载 / 编译 Skia provider，耗时会明显长于后续增量构建。

### 4.2 原始命令

| 目的 | 命令 |
| --- | --- |
| 格式化 | `moon fmt` |
| 只检查格式 | `moon fmt --check` |
| 类型检查 | `moon check --deny-warn` |
| 运行测试 | `moon test --target native` |
| 运行某个包的测试 | `moon test app --target native` |
| 生成公共接口 | `moon info` |
| 构建 macOS 入口 | `moon build macos_skia --target native` |
| 运行 CLI | `moon run cmd/noto --target native -- --version --json` |
| 依赖边界检查 | `python3 scripts/check-architecture.py` |

`moon build macos_skia --target native` 的调试产物位于
`_build/native/debug/build/macos_skia/macos_skia.exe`。

## 5. CI

配置文件：[`.github/workflows/ci.yml`](../../.github/workflows/ci.yml)。

- **触发**：推送到 `main` / `dev`，所有 Pull Request，以及手动 `workflow_dispatch`。
- **权限**：`contents: read`，CI 不写仓库。
- **并发**：同一分支只保留一个运行；PR 的新运行会取消旧运行，`main` / `dev` 的推送运行不取消。
- **Job**：单个 `Verify (macOS)`，`macos-latest`，超时 45 分钟。

步骤：

1. `actions/checkout@v5` 检出代码；
2. 读取 `.moonbit-version`（`1.0.0-rc1+3c0520448`），用官方安装脚本安装对应的 `moonc`，
   并在同一步校验 `moonc -v` 与文件一致；
3. `moon version --all`、`moon update` 同步依赖；
4. 缓存 `.mooncakes/wzzc-dev/moui_skia/.skia-cache/release`，key 包含
   `runner.os`、`runner.arch` 与 `moon.mod` 的哈希；
5. 运行 `./scripts/verify.sh`。

说明：

- 选择 macOS 运行器是因为当前唯一目标是 macOS 原生 Skia 构建。等到 `core/` 出现实际包后，
  可再加一个廉价的 Ubuntu job 只跑 `moon check core --deny-warn` 与 `moon test core --target native`，
  把纯逻辑验证从 macOS 构建中拆出来；现在没有 `core` 包，不预加空 job。
- CI 不安装 `moui` CLI、不启动 GUI。离屏界面检查（`moui agent`）、打包与签名要等 Phase 0
  验证完对应命令后另行加入，不在这一版里承诺。
- 缓存只影响耗时，不影响正确性；缓存未命中时照常冷构建。
- 工作流首次成功运行后，建议在 GitHub 分支保护 / ruleset 中把 `Verify (macOS)`
  设为 `main`、`dev` 的必需状态检查（这是 GitHub 仓库设置，不在本仓库文件内）。

## 6. 构建与发布

- 当前验证调试构建、CLI 冒烟与本地未签名打包；没有发布工作流。
- 本地可以打包：`./scripts/package-app.sh` 调用
  `moui package macos . --name Noto --bundle-id cn.wflixu.noto --icon assets/AppIcon.icns`，
  产物为 `dist/macos/Noto.app`（未签名、未公证，仅本机验证用）。应用图标的唯一源是
  `assets/icon.svg`；`scripts/make-icon.py` 用 macOS `sips` 把 SVG 转成 `assets/app-icon.png`，
  再用 `iconutil` 生成 `assets/AppIcon.icns`，并生成 40px 的 `assets/app-icon-40.png` 供顶栏按 2x 清晰显示。
  打包脚本同时把 `icon.svg`、`app-icon.png` 与 `app-icon-40.png` 放进 `Contents/Resources/assets/`；
  顶栏品牌图标使用 40px PNG（MoUI `@views.image` 实际可渲染 PNG）。界面小图标统一使用 MoUI 的
  `@views.lucide_icon` 矢量图标（1.8 描边），不再使用内置细线图标集。`moui package` 已验证可用
  （`moui-package.json` 校验通过）。
- 版本号默认 `0.1.0`，可用环境变量 `NOTO_VERSION` 覆盖；产物目录用 `NOTO_OUTPUT` 覆盖。
- 签名、公证、安装包与升级由 Phase 5 负责；在此之前不建立 release workflow，
  避免发布未经验证的包。

## 7. 测试布局

| 层次 | 位置 | 说明 |
| --- | --- | --- |
| 单元测试 | 与实现同包（`*_test.mbt`） | 每个 `core` 纯逻辑模块独立测试；不依赖 GUI |
| App 测试 | `app/*_test.mbt` | 当前 60 项：状态迁移、多标签页（独立状态、切换、关闭保护、重复打开与异步保存归属）、文件树右键菜单（复制路径、删除确认/取消/失败、未保存标签保护、删除后清理标签与目录项）、文件新建 / 打开 / 保存 / 另存为、磁盘冲突、撤销重做、快捷键、交互、外壳状态、知识库文件树、文件夹选中与路径持久化回归 |
| Editor 往返测试 | `editor/roundtrip_test.mbt` | 当前 3 项：CRLF、Frontmatter、公式、Mermaid、HTML、任务列表未编辑区域逐字节保持 |
| CLI 契约测试 | `tests/cli/`（后续） | 参数、JSON、退出码、路径边界、`--if-match`、无头运行 |
| Markdown 往返语料 | `editor/roundtrip_test.mbt`（最小语料）；`tests/fixtures/markdown/`（后续扩展） | 长期回归资产，覆盖 04-architecture 第 5.3 节列出的语法 |
| 测试 Vault | `tests/fixtures/vaults/obsidian-mini/` | Obsidian 风格本地知识库夹具：Frontmatter、Wiki 链接、Callout、任务、嵌套目录与本地图片 |
| 表格样式 | `editor/adapter.mbt` | 编辑器使用 Noto 调色板（暖色表头、细分隔线、纸色背景），通过 `MarkdownRichTextPalette` 覆盖 |
| 测试 Vault | `tests/fixtures/vaults/`（后续） | 临时目录复制后使用，覆盖外部修改、冲突、重命名 |

当前 CI 的自动化入口是 `./scripts/verify.sh`；新增测试资产时优先扩充它而不是另起一套命令。

## 8. 变更约定

- **提交前**运行 `./scripts/verify.sh`；PR 需通过 CI 的 `Verify (macOS)`。
- **新增依赖**：在 `moon.mod` 固定版本，更新本文第 1 节基线，并跑完校验；不追滚动版本。
- **新增顶层包目录**：同步更新本文第 2、3 节与 `scripts/check-architecture.py` 的层映射；
  脚本会对未登记的目录报错。
- **变更公共接口**：运行 `moon info` 并提交 `pkg.generated.mbti`；不要手改生成文件。
- **修改 CI 或脚本**：本地执行 `./scripts/verify.sh` 验证同一逻辑，并在提交信息里说明。
- **升级 MoonBit 工具链**：更新 `.moonbit-version` 与本文第 1 节基线，重新验证后单独提交。
- **工程规则**：不对个人笔记运行格式化或重写；目录、测试资产与 CI 产物不包含个人数据。

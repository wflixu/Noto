# Noto

Noto 2.0 是一个轻量、原生、以本地 Markdown 为唯一正文数据源的个人知识库：
迷你版、定制版 Obsidian，常用 Obsidian 能力直接内置，不做插件系统；
通过 Agent CLI 让外部 AI Agent 操作笔记，不在应用内接模型。

> **当前阶段：框架骨架。** 旧的 Winc / Rust 实现已从 `dev` 移除，保留在 git 历史和
> `cpui` 分支。产品定位、功能地图、Agent CLI 约定与路线图见
> [Noto 2.0 设计文档](./docs/noto-2.0/README.md)。

## 技术栈

- **MoonBit**：共享的 TEA 应用逻辑与后续 `core` 业务模块。
- **MoUI 0.11.4 + Skia**：macOS 原生 UI；不使用 WebView。
- **Markdown 文件**：正文唯一数据源。
- **Agent CLI**：`cmd/noto`，外部 Agent 的正式操作入口（当前为骨架）。
- **编辑器**：计划接入 `moui_richtext` / MoMark，尚未接入。

## 当前进度

- [x] 清理旧 Winc / Rust 应用代码与构建配置
- [x] 搭建 MoonBit + MoUI 项目骨架
- [x] macOS 应用入口与基础三栏外壳
- [x] 界面方向与交互原型（`design/noto-ui-preview.html`，尚未映射到 MoUI）
- [x] Agent CLI 骨架（`--version` / `--help`）
- [ ] Phase 0：MoUI / MoMark / `moui_richtext` 集成与验证
- [ ] 工作空间、文件树、编辑器、索引、双链、搜索、日记

## 目录

| 路径 | 作用 |
| --- | --- |
| `app/` | 共享应用逻辑：Model / Msg / update / view |
| `macos_skia/` | macOS 原生入口 |
| `cmd/noto/` | Agent CLI 可执行入口 |
| `assets/icon.svg` | Noto 应用图标 |
| `design/` | 界面交互原型与预览图 |
| `docs/noto-2.0/` | 当前产品与技术设计文档 |
| `.moui/dev.mjs` | `moui dev` 生成的开发辅助脚本 |

## 本地开发

环境：macOS，MoonBit 工具链（已验证 `0.1.20261126`），MoUI CLI `0.11.4`。

```sh
# 可选：安装 MoUI CLI（用于脚手架、打包、Agent 检查）
moon install wzzc-dev/moui_cli/cmd/moui
moui --version --json
moui doctor

# 更新依赖
moon update

# 运行 macOS 应用
moon run macos_skia --target native

# 构建 / 检查
moon build macos_skia --target native
moon test app --target native

# Agent CLI 骨架
moon run cmd/noto --target native -- --version --json
```

依赖版本固定在 `moon.mod`（MoUI 0.11.4）与 `moui.project.json`，不要在功能开发中随意升级。

## 设计文档

- [Noto 2.0 设计文档总览](./docs/noto-2.0/README.md)
- [产品定位与边界](./docs/noto-2.0/01-positioning.md)
- [功能地图与产品需求](./docs/noto-2.0/02-feature-map.md)
- [Agent CLI 与 AI 接入](./docs/noto-2.0/03-agent-cli.md)
- [技术架构与数据模型](./docs/noto-2.0/04-architecture.md)
- [开发阶段与验收](./docs/noto-2.0/05-roadmap.md)
- [已确认决策与待确认问题](./docs/noto-2.0/06-open-questions.md)
- [界面设计（交互原型）](./docs/noto-2.0/07-ui-design.md)

## 许可

GPL-3.0-or-later。见 [LICENSE](./LICENSE)。

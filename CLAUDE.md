# CLAUDE.md

## Noto 2.0

本仓库是重新搭建的 Noto 2.0。开始工作前先读
[docs/noto-2.0/README.md](./docs/noto-2.0/README.md) 和
[docs/noto-2.0/04-architecture.md](./docs/noto-2.0/04-architecture.md)。

旧的 Winc / Rust 实现已从当前分支移除，仅保留在 git 历史与 `cpui` 分支中，
不要把旧 Rust 代码或构建方式带回新项目。

## 技术底座

- 语言：MoonBit。当前验证工具链为 `0.1.20261126`。
- UI：MoUI 0.11.4，Skia 原生渲染；macOS 是当前唯一平台目标。
- 共享应用逻辑在 `app/`，遵循 MoUI 的 TEA（Model / Msg / update / view）。
- `macos_skia/` 只是薄的 macOS 入口。
- Agent CLI 入口在 `cmd/noto/`，与应用共用将来的 Core；当前只实现了版本和帮助。
- 编辑器计划使用 `moui_richtext` / MoMark，但**尚未接入**，不要假设已有编辑器 API。

## 开发规则

- **Markdown 是唯一正文数据源**：不把笔记正文写入 SQLite 或私有数据库。
- **不改写用户原文**：编辑器、保存、排序逻辑不得对用户未编辑区域做规范化或重排。
- **未来 Core 不依赖 MoUI**：知识管理逻辑放在独立包中，便于测试与复用。
- **不做插件系统**；Obsidian 的常用插件能力作为内置功能实现。
- **AI 在 Noto 之外**：应用不接模型、不做聊天面板、不管理 API Key；
  外部 Agent 通过 CLI 操作文档，CLI 是正式自动化接口。
- **不随意修改 MoUI 源码**：优先使用公开 API；不跟随 main 滚动升级。
- 依赖版本固定在 `moon.mod` 和 `moui.project.json`，升级必须单独验证。
- 不引入 Git、云同步、Notion 数据库或 Canvas 等明确排除的功能。
- 每个纯逻辑模块要有独立单元测试；GUI 变更至少保证 `moon check` 与冒烟运行通过。

## 命令

```sh
moon update
moon check
moon build macos_skia --target native
moon run macos_skia --target native
moon test app --target native

moon run cmd/noto --target native -- --version --json

moui --version --json
moui doctor
```

格式化用 `moon fmt`。改完代码后至少运行相关包的测试。

## 进度与提交

按阶段推进：实现 → 用户实机验证 → 提交 → 下一阶段。不要跳过验证环节合并多个阶段。
当前处于框架阶段，功能从 Phase 0 技术验证开始；路线图见
[docs/noto-2.0/05-roadmap.md](./docs/noto-2.0/05-roadmap.md)。

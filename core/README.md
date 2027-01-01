# core

Noto 的纯领域逻辑，是 App 与 Agent CLI 共用的唯一业务语义来源。

- **不依赖 MoUI**、窗口、平台入口或文件系统副作用。
- 只导入 `core/` 内部包与纯工具库；禁止 `wzzc-dev/moui*`、`wzzc-dev/window*`、
  `app/`、`editor/`、`infrastructure/`、`cmd/`、`macos_skia/`。
- 需要文件、SQLite、文件监听等能力时，在本层定义端口（MoonBit trait），
  由 `infrastructure/` 实现；App 与 CLI 负责装配。
- 本目录当前只预留分层说明，具体包（`vault/`、`document/`、`markdown/`、
  `links/`、`tags/`、`outline/`、`daily/`、`search/` 等）在首次有实际逻辑时创建。

规则与目录全貌见 [仓库结构、构建与 CI](../docs/noto-2.0/08-engineering.md)。
依赖边界由 `scripts/check-architecture.py` 校验。

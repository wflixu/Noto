# infrastructure

平台与 IO 适配器：把文件系统、SQLite、文件监听、应用数据与 IPC 接到 `core/` 定义的端口上。

- 可导入 `core/` 与 `infrastructure/` 内部包；不得导入 `app/`、`editor/`、
  `cmd/`、`macos_skia/`，也不承载业务规则。
- **Markdown 是唯一正文数据源**；SQLite 只是可重建的索引缓存。
- 本目录当前只预留分层说明，具体包（`fs/`、`sqlite/`、`watcher/`、
  `appdata/`、`ipc/` 等）在 Phase 0 验证或首次有实际实现时创建。

规则与目录全貌见 [仓库结构、构建与 CI](../docs/noto-2.0/08-engineering.md)。

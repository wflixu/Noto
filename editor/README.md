# editor

Noto Editor Adapter：隔离编辑器库（`moui_richtext`，当前已接入最小 MVP）与应用其余部分。

- **只有这一层可以导入编辑器库**；`app/` 只通过 Noto 自己的会话接口使用编辑器。
- 可导入 `core/` 与 `editor/` 内部包；不得导入 `app/`、`infrastructure/`、
  `cmd/`、`macos_skia/`。
- 负责 Markdown 文档会话、光标选区、输入事务、源码位置映射与往返序列化等适配；
  具体职责以 [技术架构](../docs/noto-2.0/04-architecture.md) 第 5 节为准。
- 当前最小适配器（`adapter.mbt`）已封装：会话创建与源码读取、选区、事务应用、Markdown 命令
  （标题、粗体/斜体/行内代码/删除线、链接/图片、无序/有序/待办列表、引用、表格、代码块、
  当前任务切换）、编辑器视图与本地图片尺寸读取钩子；文件打开 / 保存不属于这一层。

规则与目录全貌见 [仓库结构、构建与 CI](../docs/noto-2.0/08-engineering.md)。

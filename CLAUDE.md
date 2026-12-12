# CLAUDE.md

本仓库是以 **Winc** 为底座重建的 Noto：Rust + CPUI 原生渲染的 Markdown 笔记应用。
旧的原型（Vue + Tauri + Tiptap）已移除，代码在 git 历史里，产品需求见 `docs/spec/prd.md`。

## 技术底座

- 渲染：`cpui-render`（2D 绘制 + 字形），UI 全部自绘，没有 WebView。
- 编辑器：`winc-editor`（rope、选区、命令）+ `winc-preview`（Markdown → 块树）+ `winc-typeset`（块树 → 显示列表）。
- 应用层：`winc-app`（窗口、侧栏、输入、键位、命令面板、设置）。
- 搜索与遍历：`winc-search`（排除规则、全局搜索、目录监视）。

## 开发规则

- **源码即真相**：`.md` 文件是唯一数据源，预览从源码派生，不做 Markdown 规范化/重写。任何会改写用户原始语法的解析或序列化都算 bug。
- **不写用户的库配置**：`.obsidian/` 只读（目前只用到排除），应用自己的数据放 `.winc/` 或用户目录。
- **笔记业务放在 `crates/winc-notes`**：纯逻辑、不依赖 UI 框架，便于单测和复用。
- **不改 Winc 内核**：编辑、排版、文件树的行为保持原样；需要改动时先确认没有更外层的挂载点。
- 测试：纯逻辑改动必须有单元测试；`cargo test -p winc-notes` 与相关 crate 的测试要过。

## 命令

```bash
cargo build -p noto
cargo run -p noto -- <vault>
cargo test -p winc-notes
```

`rust-toolchain.toml` pin 了 1.99.1；本机只有别的小版本时用 `RUSTUP_TOOLCHAIN=1.98.1` 覆盖。

## 进度与提交

按阶段推进：实现 → 用户实机验证 → 提交 → 下一阶段。不要跳过验证环节合并多个阶段。
图谱阶段暂缓，先做链接、反链、标签、每日笔记、漫游与快捷键。

# Noto

一个本地优先的 Markdown 笔记应用：笔记就是文件夹里的 `.md` 文件，可以直接打开已有的 Obsidian 库。

界面和编辑器基于 [Winc](https://github.com/DEEIX-AI/Winc)（Rust + CPUI 原生渲染，无 WebView），
笔记业务（双链、反链、标签、每日笔记、漫游、图谱）在这个底座上自己实现。

## 为什么是这个底座

编辑体验是硬指标：Winc 的 Markdown 预览是**可编辑的排版结果**——段落里只露出光标接触到的标记，
表格只把当前单元格换成原文，代码块渲染结果与源码并列。这是解析树 + 排版 + 源码映射三层做出来的，
不是"给纯文本贴样式"能追上的。

笔记业务按 Obsidian 的语义自己补，并把它们的逻辑沉淀成独立的纯逻辑 crate。

## 当前进度

| 阶段 | 内容 | 状态 |
|---|---|---|
| 0 | 基线：跑通 Winc、确认 Obsidian 库的现状 | ✅ |
| 1 | 文件树 / 快速打开 / 搜索隐藏 `.obsidian`、`.trash`、`.winc` | ✅ |
| 2a | 双向链接索引（`crates/noto-notes`）：别名、标题、嵌入、路径匹配 | ✅ |
| 2b | 反链列表（浮窗，点条目跳转）+ 菜单入口 | ✅ |
| 3a | 笔记漫游：按修改时间加权的随机打开 + 菜单入口 | ✅ |
| 3b | 每日笔记：菜单/⌃⌘D 打开或创建 `Daily/YYYY-MM-DD.md` | ✅ |
| 3c | 日历视图、`⌘⌥0–9` 块类型快捷键、标签面板 | 待做 |
| 4 | 关系图谱 | 暂缓 |

## 构建与运行

```bash
cargo build -p noto            # 构建应用
cargo run -p noto -- <笔记库>  # 用某个库启动
cargo test -p noto-notes       # 链接索引的单元测试
```

仓库的 `rust-toolchain.toml` pin 了 Rust 1.99.1；本机若只装了别的小版本，可用
`RUSTUP_TOOLCHAIN=1.98.1 cargo build -p noto` 覆盖。

## 打包成 .app

```bash
./scripts/make-app.sh            # 调试版，快
./scripts/make-app.sh --release  # 发布版，体积小
```

生成 `target/Noto.app`（图标由 assets/icon.svg 渲染，Info.plist 里的显示名是 Noto）。

## 目录

| 路径 | 作用 |
|---|---|
| `crates/noto-notes` | 笔记业务（目前是双向链接索引，纯逻辑、无 UI 依赖） |
| `crates/noto-preview` | Markdown 解析（块树、行内样式、源码映射） |
| `crates/noto-typeset` | 预览的排版，产出可绘制的显示列表 |
| `crates/noto-app` | 应用层：窗口、侧栏、输入、命令、键位 |
| `crates/noto-search` | 文件遍历、排除规则、全局搜索 |
| `docs/spec/prd.md` | 早期产品需求（Vue 原型时期的，仍可作为功能清单参考） |
| `docs/legacy-CLAUDE.md` | 旧原型的开发说明，仅作历史参考 |

## 许可

GPL-3.0-or-later，继承自 Winc。见 `LICENSE` 与 `NOTICE`。

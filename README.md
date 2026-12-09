![Noto](./public/imgs/noto-icon.png)

# Noto

> 一个专注、可定制的本地笔记应用：保留 Obsidian 中真正好用的部分，去掉臃肿。

Noto 是一款基于 **Tauri 2.0 + Vue 3 + Rust** 的桌面笔记应用。它以 Markdown 作为原生格式，所有笔记都保存在你选择的本地文件夹里，不绑定账号，也不依赖云服务。

项目最初是 Typst 可视化编辑器 **Typster**。在使用过程中，方向逐渐转向更日常的笔记场景：与其做一个大而全的编辑器，不如做一个像 Obsidian 那样、但更轻、更顺手的定制版笔记工具。因此 Noto 会保留高频且顺手的能力，并把低频、臃肿的部分挡在门外。

---

## 设计原则

- **本地优先**：笔记就是文件夹里的 Markdown 文件，随时可以用任何编辑器打开。
- **专注写作**：编辑、预览、搜索、链接是核心，不为“大而全”牺牲启动速度和界面简洁。
- **按需定制**：保留真正改善工作流的能力，而不是堆砌配置项。
- **轻量**：基于 Tauri，安装包和内存占用都远小于 Electron 应用。

## 计划中的能力

> 以下是方向性清单，具体范围会在开发过程中持续收敛。

- Markdown 所见即所得编辑，兼顾源码模式
- 双向链接与反向链接
- 标签、全文搜索与快速跳转
- 本地附件、图片与文件树管理
- 主题、快捷键与布局定制
- 可选的功能模块，而不是庞大的第三方插件市场

**明确不做**：账号体系、强制云同步、社交/协作、复杂的插件运行时。数据始终属于用户自己的文件夹。

## 当前状态

✅ **Typst 已移除**：当前仓库是一个可运行的 Markdown 骨架，保留了项目管理、文件树、Tiptap/ProseMirror 编辑器、自动保存和状态栏。Typst 编译、预览、PDF 和字体资源已删除。

✅ **编辑器基础能力**：大纲侧栏（随编辑自动更新、点击跳转、折叠层级）、图片粘贴（写入 `<vault>/assets/images/`，Markdown 使用相对路径，编辑器内可直接预览）、文件切换前自动保存，避免覆盖新选中的文件。

Noto 的笔记能力（双链、标签、日历、图谱等）仍在规划中。

## 技术栈

| 层 | 技术 |
|---|---|
| 桌面框架 | Tauri 2.0 |
| 后端 | Rust |
| 前端 | Vue 3 + TypeScript |
| 编辑器 | Tiptap / ProseMirror |
| 状态管理 | Pinia |
| 构建 | Vite + pnpm |

## 快速开始

### 环境要求

- Node.js >= 18
- pnpm >= 8
- Rust >= 1.70
- macOS / Windows / Linux（当前主要在 macOS 上开发）

### 安装与开发

```bash
pnpm install      # 安装前端依赖
pnpm start        # 启动完整开发环境（前端 + Tauri）
```

也可以分步启动：

```bash
pnpm dev          # 仅前端开发服务器
pnpm tauri dev    # 仅 Tauri 应用
```

### 构建

```bash
pnpm pack         # 等同于 pnpm tauri build
```

## 项目结构

```text
Noto/
├── src/
│   ├── components/editor/        # Markdown 编辑器（Tiptap）
│   ├── pages/home/               # 主界面、文件树、标题栏、状态栏
│   ├── pages/project/            # Vault 管理
│   ├── store/store.ts            # Pinia 状态
│   └── shared/                   # 共享类型与工具
├── src-tauri/
│   └── src/cmds/fs.rs            # 文件系统 IPC 命令
├── public/                       # 静态资源
├── spec/prd.md                   # 产品需求文档
├── CLAUDE.md                     # 项目开发说明
└── README.md
```

## 路线图

- [x] 收敛现有代码，移除 Typst 相关模块
- [ ] Markdown 笔记核心：文件树、编辑、预览、搜索
- [ ] 双向链接、标签与反向链接
- [ ] 主题与个性化配置
- [ ] 打包与首次发布

## 参与贡献

欢迎提交 Issue 或 PR。开始之前请先阅读 `CLAUDE.md`，并确保改动聚焦、可验证。

- 仓库：<https://github.com/wflixu/Noto>
- 问题反馈：<https://github.com/wflixu/Noto/issues>

## 许可证

MIT License，详见 [LICENSE](./LICENSE)。

## 致谢

- 项目起源于 [Typster](https://github.com/wflixu/typster)（Typst 可视化编辑器）。
- 产品方向受 [Obsidian](https://obsidian.md) 启发；Noto 与 Obsidian 官方无关联。

---

*最后更新：2026-11-01*

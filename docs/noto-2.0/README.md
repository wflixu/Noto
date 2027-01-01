# Noto 2.0 设计文档

> 状态：框架骨架已搭建（2026-12-30），功能开发尚未开始。
> 当前 `dev` 分支是 MoonBit + MoUI 0.11.5 的项目骨架；旧的 Winc / Rust 实现
> 保留在 git 历史与 `cpui` 分支。
> 本目录描述下一版 Noto 的产品、AI / Agent 与架构方案。
> 早期 PRD 的功能需求已并入 [功能地图与产品需求](./02-feature-map.md)；
> 旧技术选型不再适用。
>
> 界面方向已通过四轮反馈确认（2027-01-01），见
> [界面设计（交互原型）](./07-ui-design.md) 与
> [HTML 原型](../../design/noto-ui-preview.html)；原型尚未映射到 MoUI 实现。

## 一句话

Noto 是一个以本地 Markdown 为唯一正文数据源、内置常用 Obsidian 能力、并提供 Agent CLI 的轻量原生个人知识库。

它是**迷你版、定制版 Obsidian**：保留 Obsidian 的写作与知识连接体验，把真正常用的插件能力做成内置功能；不是插件平台，也不是 Obsidian 的完整复刻。

## 已确认的产品方向

| 项目 | 结论 |
| --- | --- |
| 产品形态 | macOS 优先的原生桌面应用 |
| 定位 | 精简、定制的迷你 Obsidian |
| 扩展方式 | 不做插件系统；喜欢的 Obsidian 插件能力内置为第一方功能 |
| 编辑器体验 | 所见即所得的 Markdown 写作 |
| 正文存储 | 普通 Markdown 文件是唯一权威数据源 |
| AI 接入 | 不内置模型；提供 Agent 可调用的 CLI，由外部 Agent 查询和操作文档 |
| 移动端 | 未来再做；届时语音录入是重要功能 |
| 其他平台 | Windows / Linux / Web 暂不承诺 |
| 不做或暂不做 | 第三方插件、Git、云同步、Notion 数据库 |

## 文档导航

1. [产品定位与边界](./01-positioning.md)
2. [功能地图与产品需求](./02-feature-map.md)
3. [Agent CLI 与 AI 接入](./03-agent-cli.md)
4. [技术架构与数据模型](./04-architecture.md)
5. [开发阶段与验收](./05-roadmap.md)
6. [已确认决策与待确认问题](./06-open-questions.md)
7. [界面设计（交互原型）](./07-ui-design.md)
8. [仓库结构、构建与 CI](./08-engineering.md)
9. [编辑器技术分析：MoMark 与 Winc](./09-editor-research.md)

## 当前最需要确认

1. **你喜欢的 Obsidian 插件清单**：按重要程度排序，这是"内置哪些功能"的直接依据。
2. **Agent CLI 的范围**：首批开放哪些命令、是否允许 Agent 直接创建 / 修改 / 移动 / 删除笔记。
3. **移动端时间表与语音录入的边界**：只要求录音转文字，还是还要整理成笔记或日记。

## 技术方案现状

已搭建 **MoonBit + MoUI 0.11.5（Skia）** 的项目骨架与最小 Markdown 编辑器 MVP：
`app/` 经 `editor/` 适配层使用 `moui_richtext@0.11.5`，覆盖常用 Markdown 语法、本地图片
与常用格式 / 段落快捷键；支持 `⌘N` 新建、`⌘O` 打开、`⌘S` 保存、`⇧⌘S` 另存为本地 Markdown，
未保存修改时阻止打开 / 新建；已接入源码模式切换、维基链接、撤销重做与磁盘冲突检测。
仓库工程前置已完成：目标目录分层、依赖边界校验脚本、
统一校验入口 `./scripts/verify.sh` 与 GitHub Actions CI（格式、检查、测试、macOS 构建、
CLI 冒烟），见 [仓库结构、构建与 CI](./08-engineering.md)。
当前实现焦点是 Markdown 所见即所得编辑器：MVP 垂直切片、文件打开 / 保存 / 新建 / 另存为与
字节级往返回归测试已完成；主界面三栏框架（文件 / 资料库栏、标签栏与编辑区、文档 / 图谱笔记信息、
底部知识库与日历入口）也已搭起，侧栏文件树已接入真实目录列表与一级展开/打开 Markdown，属性、标签/集合/附件与反向链接数据仍为占位。下一步接入这些真实数据，
同时补中文输入法实测、真实窗口完整往返验证与 Mermaid 支持（见 [开发阶段](./05-roadmap.md) Phase 0）。
业务 Core、SQLite 索引等尚未接入，Phase 0 技术验证仍需完成。
依赖版本固定在 `moon.mod` 与 `moui.project.json`；详见 [技术架构](./04-architecture.md)
与 [开发阶段](./05-roadmap.md)。

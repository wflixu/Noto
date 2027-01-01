# Markdown 所见即所得：MoMark / moui_richtext 与 Winc 技术分析

> 目的：为 Noto 2.0（MoonBit + MoUI）的编辑器垂直切片提供依据。本文只做分析，不构成实现承诺。
>
> 分析对象（截至 2027-01-01）：
>
> - `wzzc-dev/moui_richtext@0.11.5`（源码已在本项目 `.mooncakes/` 中）与参考应用
>   [MoMark](https://github.com/wzzc-dev/MoMark)（`21dfeaa`，其 `moon.mod` 仍 pin 较旧的 0.6.2）。
> - [Winc](https://github.com/DEEIX-AI/Winc) `0.4.408`（`7344c3e`，2027-01-01），Rust + CPUI 的
>   开源桌面编辑器；本仓库 `cpui` 分支即以 Winc 为底座的旧 Noto（Rust），仅作对照参考。
> - MoUI 0.11.5 另提供 `wzzc-dev/moui_markdown@0.11.5`，把 MoMark 应用层的通用界面件
>   （大纲、查找替换、格式面板、文档信息、HTML 导出）抽成了可复用包。

## 1. 结论摘要

1. **两边都把 Markdown 源码当作唯一事实，富文本/排版结果只是派生的显示模型。** MoMark 的
   `MarkdownDocumentSession` 和 Winc 的通用文本缓冲都只对源文本做范围替换；视图、光标、
   选区、查找、复制、序列化都从同一份源码推导。这是“未编辑区域不被改写”的结构性保证。
2. **两边都有关键的源码位置映射。** MoMark 用 `RichTextRun.source_range` 等把显示片段映射回
   源码偏移；Winc 用解析阶段的 `SourceMap` 加排版阶段的 `Span` 做字符级双向映射，并能处理
   软换行空格、emoji、脚注编号这类“生成文字”。Noto 必须坚持“源码偏移是唯一主键”，不能
   用显示文本的下标充当文档位置。
3. **核心体验都是“光标接触处才露出 Markdown 标记”。** MoMark 在已解析块/行内 run 上做
   reveal（活动块前缀、活动行内构造、代码围栏、HTML 块）；Winc 则对光标所在的段落/标题用
   当前源码重新解析，只显示光标接触的标记，其他块保持排版。表格、代码块、HTML 是特殊叶子。
4. **两边都采用带保护的增量解析与分层缓存。** 普通单行/块内编辑走快路径或局部重解析，
   涉及围栏、HTML、表格、脚注、引用式链接定义、YAML 头等结构时回退全文解析；显示层按内容
   身份缓存，未变化的块直接复用。
5. **主要区别在“谁是编辑面”。**
   - MoMark：`moui_richtext` 自带真正的富文本编辑面（光标命中、选区、输入法几何、软换行、
     滚动窗口、事务应用），Markdown 模型与编辑器在同一个包内。
   - Winc：`winc-editor` 是通用文本编辑器（rope、选区、撤销、输入法）；Markdown 预览是
     另一套解析/排版视图，按键和鼠标在预览里被映射到源文本编辑。即“通用编辑器 + 预览”。
6. **对 Noto：采用 MoUI 的 `moui_richtext` 路线，而不是复刻 Winc 的通用编辑器 + 独立排版器。**
   Winc 值得借用的是架构原则、交互边界、增量与缓存策略、测试思路；它的 Rust/CPUI 代码、
   整棵类型树和图片/公式/图表渲染管线不适合也不能直接搬进 MoonBit + MoUI。
7. **需要提前知道的差距：** `moui_richtext@0.11.5` 对公式（`MathBlock`）目前就近降级为代码块，
   没有独立公式排版；Mermaid/数学/LaTeX/PDF 等富预览不是它的第一方能力；而 Winc 对数学公式、
   Mermaid、脚注、提示块、HTML 等有专门支持。Noto 第一版应先集中做常用 Markdown 的所见即
   所得编辑与字节级保留，公式/图表是否成为第一版能力需要单独列验收。

## 2. MoMark 与 `moui_richtext` 的 Markdown 渲染

### 2.1 分层

```text
Markdown 源码
  │  parse（自研块级扫描 + mizchi/markdown 内联 AST）
  ▼
MarkdownDocumentSession
  ├─ MarkdownEditorBlock / MarkdownBlock / MarkdownInline（带源码范围）
  ├─ 增量 apply(MarkdownEditTransaction)
  └─ 行索引、高度索引、布局缓存
  │  markdown_block_to_rich_text / rich_text_window
  ▼
RichTextDocument / RichTextBlock / RichTextRun
  │  controlled_markdown_session_editor → rich_text_document_view
  ▼
绘制、光标命中、选区、IME 几何、软换行与滚动
  │
  ├─ MoUI 宿主/渲染器（Skia）
  └─ MoMark 应用层（文档打开/保存、工具栏、查找、大纲、导出）
```

关键点：`moui_richtext` 不只是“Markdown 渲染器”，它同时包含通用富文本编辑器
（`rich_text_editor*.mbt`、`rich_text_document_view.mbt`、`rich_text_wrap.mbt`、
`rich_text_table_layout.mbt`、`code_highlight.mbt` 等）和 Markdown 专用层。

### 2.2 数据模型：源码、块、行内、富文本

`MarkdownDocumentSession`（见 `editor_session_types.mbt`）持有：

- `text_store` 与 `source()`：当前 Markdown 原文；
- `blocks` / `editor_blocks`：按块缓存的内容、类型、稳定 block id、revision、源码/内容范围；
- `outline`、`metadata_title`、`metadata_tags`、行数/字数/阅读时间；
- `revision`、`dirty_range`、`height_index`、`layout_cache`、主题调色板、Wiki Link 选项。

块类型（`MarkdownBlockKind`）：`Heading`、`Paragraph`、`UnorderedListItem`、`TaskListItem`、
`OrderedListItem`、`Blockquote`、`CodeBlock`、`HorizontalRule`、`Table`、
`FootnoteDefinition`、`HtmlBlock`、`FrontMatter`。行内类型（`MarkdownInlineKind`）：`Plain`、
`Bold`、`Italic`、`Code`、`Strikethrough`、`Highlight`、`Link`、`Autolink`、`Image`、
`FootnoteReference`、`HtmlInline`。

`MarkdownEditTransaction` 是编辑的唯一入口：`previous_source`、`source`、`edit_range`、
`replacement`、`deleted`、`caret`、`selection`、`reason`。源码变化通过 `session.apply(tx)`
落到 session；视图层只消费 session，不自行改写显示模型。

**解析实现是混合的**：`markdown_model.mbt` 首先用逐行扫描识别 YAML Frontmatter、围栏/缩进
代码块、HTML 块、表格、Setext 标题、软换行段落等；行内与部分块交给 `mizchi/markdown`
（`@md.parse` / `@md.parse_inlines`），再转成自己的扁平块与行内模型。有注释说明若干边界
（例如反引号 code span 不跨源码行）是为了大文档/异常输入的性能与稳定性。这意味它的
CommonMark 覆盖与边界行为不能直接等同于 pulldown-cmark，需要用往返语料实测。

### 2.3 显示模型：每个 run 都带源码范围

`RichTextRun` 的字段包含 `text`、`visual_text`、`image_source`、`image_size`、字体、颜色、
背景、背景圆角、装饰、`source_range` 等；`RichTextBlock` 带 runs、表格、prefix、marker
（如任务复选框）、inset、行高、边框、`source_range`、`content_range` 等。

转换函数 `markdown_block_to_rich_text` 举例：

- 标题按级别放大字号、加粗并给出上下间距；
- 列表项用 `prefix` 显示 `• ` / 序号，任务项用 `marker=TaskCheckbox` 绘制矢量勾选框；
- 引用块有独立文字色、底色与左边框；
- 代码块有底色、圆角、内边距，代码内容由 `markdown_code_block_runs` 产出；
- 表格的 `RichTextTableCell` 同时保存 `text`（含标记的原始单元格文本）与 `runs`
  （隐藏标记后的样式化投影）以及源码范围；
- `RichTextRun` 的 `image_source`/`image_size` 让图片在排版时按内容替换占位。

`MarkdownRichTextPalette`（`markdown_rich_text_palette.mbt`）把颜色集中为调色板，排版不直接
写死主题色；Noto 的暖纸/墨/琥珀视觉可映射到这一层。

### 2.4 “只露出光标接触的标记”

`editor_source_mapping.mbt` 中的两个核心函数：

- `markdown_editor_reveal_active_block_marker`：当光标/选区进入块内容时，把块前缀（标题
  `##`、列表记号、序号、引用 `>`、任务项原文等）从源码切出来替换显示 prefix；任务项会去掉
  矢量 marker，改显示源码。
- `markdown_editor_reveal_active_inline_run`：如果光标/选区落在某个行内构造的完整范围内
  （例如 `**…**`、`` `…` ``、`~~…~~`、`==…==`、`*…*`、`_…_`、`[[…]]`、链接/图片的
  `[…](…)`），该 run 改为显示其完整原始 Markdown 并去掉图片绑定；否则保持排版后的显示。
  注释明确：锚点是整个构造（含链接目标），光标在开闭标记之外时不算进入。

其他类型：

- 代码块活动时显示围栏原文（`markdown_editor_reveal_active_code_block`），非活动时隐藏围栏
  并预留活动态高度，避免高度跳动；
- HTML 块在选区进入时整体显示原始标记，离开后回到渲染视图；
- 表格单元格同时保留原文与样式化 runs，便于按源码定位与编辑。

因此这里已经是“Typora 式”的按构造 reveal，而不是简单的纯文本加样式或整篇源码切换。

### 2.5 视口与性能

MoMark 文档明确说明主路径不能每帧把整篇解析成完整 snapshot/RichTextDocument。实际做法：

- `MarkdownDocumentSession::new` 打开时先做 shell parse（只扫块边界、类型、统计），块内容按需
  materialize；`snapshot()` 仅用于测试/导出/兼容路径。
- `rich_text_window` 只对可见块及 overscan 构建 rich text；`estimated_content_height` 读高度
  索引；`source_offset_y` 把源码位置映射到近似滚动位置。
- `controlled_markdown_session_editor` 直接接收 session、selection、视口高度、滚动状态，
  自行处理滚轮；**不要把编辑器包在内容高度等于整篇文档的通用 scroll_view 里**，否则破坏块
  虚拟化。
- 高度索引在绘制后写入实测高度；滚动几何、行内 wrap、光标几何、命中测试、复制文本共享
  同一套 wrap 布局与缓存；缓存 key 用内容身份而不是绝对位置，块上移时只做 range rebase。
- 编辑应用（`editor_session_edit.mbt`）：完整在单段落一行内的编辑可走“纯拼接 + 偏移平移”；
  否则只重解析改动所在的空行分隔块簇并平移后续块；涉及围栏、HTML、表格、脚注、链接引用
  定义、Frontmatter、跨空行列表等则回退全文解析。围栏内且不触碰围栏行的编辑有专门快路径。
- **实现注意**：`MarkdownDocumentSession` 内部带共享可变缓存；实测中让两条独立测试路径
  复用同一个旧 Model 会出现串联结果。它应作为当前状态的单一持有者使用，不要当作可分支
  复用的不可变快照；需要撤销/历史时保存源码或走引擎的历史 API。

### 2.6 编辑入口与测试资产

- `controlled_markdown_session_editor(...)` 是主入口，参数包括 session、selection、
  `on_transaction`、`on_selection_change`、`size`、字体/颜色/背景、`source_mode`、
  `focus_mode`、`base_dir`、滚轮/滚动请求/视口高度等；`controlled_markdown_editor` 是直接的
  formatter 式兼容路径。
- 输入命令与变换集中在 `editor_commands.mbt`、`commands_*.mbt`、`editor_input_transforms.mbt`
  （标题/列表/任务/引用/表格/代码块/行内格式等）；撤销历史有 `markdown_edit_history.mbt`。
- 源码内已有大量 `*_wbtest.mbt`（含输入法、命中、按键、表格、中文场景等）与 MoMark 应用层
  的整套运行时白盒测试；这些测试文件是可借鉴的行为语料来源。

### 2.7 MoMark 应用层与可复用件

- MoMark `app/` 的 `MarkdownEditorApp` 持有 `document_session`、selection、link/image/HTML
  目标、source mode、focus/typewriter/zen、toast、命令目录等；打开/保存/剪贴板导入导出通过
  宿主服务，平台入口保持薄。
- MoUI 0.11.5 把通用 chrome 抽成了 `wzzc-dev/moui_markdown@0.11.5`：查找替换（正则、整词、
  选区感知）、大纲折叠、格式面板、文档统计、HTML 导出、Msg 泛型面板视图。Noto 可以直接选用
  其中适合自绘界面的部分，而不必把 MoMark 整个应用拷进来。
- `moui_richtext` 还提供 `MarkdownBlockView` 注册机制（`markdown_block_views` 与
  `markdown_html_image_gallery_view`），说明 HTML 图片画廊等属于可扩展的块视图；公式/
  Mermaid 的专用渲染目前不在此引擎内（`MathBlock` 降级为代码块）。

## 3. Winc 的 Markdown 编辑器

### 3.1 技术栈与模块边界

Winc 是 Rust 2024 + CPUI（自研界面库/渲染器）的桌面编辑器，无 WebView；`README` 中给出
冷启动 ~95 ms、100 MB 文件约 35 MB 内存等性能数字。与本问题相关的 crate：

| crate | 职责 |
| --- | --- |
| `winc-editor` | 无界面编辑器核心：rope 文本、文档、选区、命令、撤销、输入法、查找、折叠、多光标、Vim；不绘制 |
| `winc-preview` | 预览解析：Markdown（`pulldown-cmark`）转成自己的 `Block`/`Inline` 模型与 `SourceMap`；还含图片、SVG、PDF、DOCX/EPUB、表格等 |
| `winc-typeset` | 把解析后的块排成可绘制项 `Item`，产出 `LaidBlock` 与字符→源码的 `Span`；不依赖应用层，配色/图片状态由调用方传入 |
| `winc-app` | 窗口、视图、侧栏、命令；Markdown 实时编辑逻辑在 `app/preview/markdown/`（live、live_caret、table、toolbar、writing…） |
| `cpui-render` | 2D 绘制、字形等底层渲染 |

### 3.2 解析层（`winc-preview`）

- 使用 `pulldown-cmark 0.13`（关闭默认 HTML 输出），覆盖 CommonMark + GFM 表格、任务列表、
  删除线、脚注，`> [!NOTE]` 提示块等；再由 `winc_preview::markdown` 转成自己的块树：段落、
  标题、代码块、引用/提示块、列表/任务项、表格、数学块、分隔线、脚注、`<details>` 等。
- `Inline` 保存显示文字、样式 runs、链接表、图片、对齐、ID 和 `SourceMap`。`SourceMap` 由
  若干 `Anchor` 组成：一段文字与原文逐字节相同的区间，或一个“生成文字”的对应点；软换行
  空格、emoji、脚注编号等没有 1:1 源字符的内容因此仍能定位。`Markdown` 另有顶层块的
  `hashes`、`lines`、`ranges`、叶子块 `leaves`（段落/标题/代码/公式/表格/HTML）；叶子块是
  可编辑预览的“显示原文”单位。
- 局部重解析在 `markdown/incremental.rs`：只在改动附近、向两侧扩到空行边界的窗口重解析，
  其他块平移范围与行号；出现 YAML 头、脚注、链接引用定义、围栏/HTML、跨块 HTML 对齐或
  样式、目录占位、跨空行延续的列表等情况时回退全文解析。App 侧的
  `parse_markdown_inline` 在绘制前对刚改的块做局部重解析，并在上次解析成本允许时限制到
  4 ms 内；超时则让后台解析跑全文，期间显示上一版结构。

### 3.3 排版层（`winc-typeset`）

- `LaidBlock` 表示一块排好的内容：`items`（`Item::Text`、`Fill`、`Image`、`Link`、`Check`、
  `Code`、`Table`、`Path` 等）、块高度、锚点、可选中文字 `text`、可见项索引；坐标是相对块
  左上角的逻辑像素。
- `Span` 保存一段文字在 `LaidBlock::text` 中的起点、每字宽度、第一个字在原文中的字节偏移
  `source`，以及源码不连续处的 `jumps`；`source_of` / `char_at_source` 提供字符↔源码的双向
  查询。段落/标题、代码行、表格单元格等都在排版时建立这种映射。
- `Memo` 按内容与排版条件的哈希缓存段落 flow、代码行、宽度测量结果，有 32 MB 总预算与
  逐项淘汰；跨次排版、跨块移动可复用。`Cx` 负责在当前排版上下文里按块排版，颜色/图片状态由
  UI 传入。`LaidBlock` 的 `text` 供选择、复制、查找，折行处不加换行，保证复制得到规范文本。

### 3.4 可编辑预览与 reveal（`winc-app`）

Winc 的“所见即所得”是在通用编辑器之上叠加的实时预览层：

- 光标所在的叶子块由 `LiveLeaf` 表示（顶层块序号、叶子源码范围、所在行、是否正文/表格/空行、
  是否在代码/公式的首尾行、`reveal` 锚点等）。在 `live.rs` / `live_caret.rs` 中，方向键、Tab、
  回车、退格、空格、围栏符号等会先进入 Markdown 专用路径，将操作转成对源 rope 的编辑；
  其他输入仍由通用编辑器处理。撤销/重做、多光标、输入法是编辑器核心的能力，预览不另造一套。
- 普通段落/标题活动时，`winc-typeset` 调用 `winc_preview::markdown::reveal::reveal_with_defs`：
  对光标所在段落按当前原文即时重新解析（不等后台），**只把光标接触到的行内标记以次要颜色
  显示出来**；未接触的粗体、链接、图片等保持排版样式。`reveal.rs` 的模块说明直接描述了这
  一体验：光标进入粗体后才看到 `**`，单击/移动光标时段落外观保持稳定。
- 代码块/公式在活动时显示围栏行（首/尾围栏由 `LiveLeaf` 判定；非活动时隐藏围栏并保留高度）；
  表格按单元格定位，活动单元格的原文范围由 `LiveCell` 映射；HTML 块在选区进入时显示原始
  标记；任务复选框等通过修改源文本 `[ ]`/`[x]` 完成；拖选时用按下前光标决定 reveal 目标，
  避免鼠标下方文字移位。
- 交互上，Winc 把预览视为“同一文档源的另一个渲染/输入视图”：鼠标命中、光标与选区都通过
  `Span`/`SourceMap`/`Layout` 映射回源码；`winc-typeset` 不保存文档状态，`winc-app` 负责
  命令与显示决策。

### 3.5 Winc 值得注意的工程化做法

- 纯解析库 `winc-preview` 明确“只认字节和文本，不知道文档、标签和界面”；排版库
  `winc-typeset` 也不依赖应用层。它们与编辑器/窗口的耦合被压到 `winc-app` 的映射代码里。
- 顶层块按内容哈希复用解析/排版；可视区域前后保留窗口并原地刷新；绘制后记录实测高度，
  滚动/几何优先使用实测值；宽表/代码块可横向滚动并在块内裁剪。
- 光标/选区映射、输入法 preedit、软换行、复制文本、查找高亮都走同一套“显示文字 ↔ 源码”的
  映射与 wrap 结果。
- 大规模的单元/交互测试覆盖围栏、表格、引用嵌套、Setext、任务、输入法与粘贴等行为。

### 3.6 Winc 的代价与边界

- 它是完整的多语言桌面编辑器，Markdown 预览只是其中一种预览模式；`winc-editor` 的通用
  编辑能力（多光标、Vim、LSP 等）与 Noto 目前的范围不匹配，直接照搬会带来很大体量。
- 数学公式、Mermaid、PDF、DOCX/EPUB 等预览涉及专用排版与平台渲染，均与 CPUI/Rust 强绑定，
  不能直接映射到 MoUI/Skia 的现有能力。
- 其可编辑预览依赖“源文本编辑器 + 视口排版”的紧密配合；在 MoUI 中我们没有等价的通用
  代码编辑器内核，强行复刻等于重写一个 `winc-editor`，而 `moui_richtext` 已经提供 Markdown
  富文本编辑面，重复建设不划算。

## 4. 对照表

| 维度 | MoMark / `moui_richtext` | Winc |
| --- | --- | --- |
| 源码真相 | `MarkdownDocumentSession` 持有常量源字符串与事务历史 | `winc-editor` 的 rope 文档，所有视图共享 |
| 编辑面 | `controlled_markdown_session_editor` 自绘富文本编辑面 | 通用文本编辑器 + 可编辑预览叠加层 |
| 解析 | 自研块级扫描 + `mizchi/markdown` 内联 AST | `pulldown-cmark` + 自己的块树/内联/扩展模型 |
| 显示模型 | `MarkdownBlock` → `RichTextBlock/Run`，块/行内带源码范围 | `Block/Inline`（带 SourceMap）→ `LaidBlock/Item`（带 Span） |
| 源码映射 | run/block 的 `source_range`、编辑器既有命中逻辑 | 解析 `SourceMap` + 排版 `Span`，含生成文字与跳点；双向查询 |
| 活动标记 | 块前缀 reveal、行内构造 reveal、代码围栏、HTML 块 | 活动段落/标题即时重解析 `reveal`；代码/表格/HTML 特殊处理 |
| 大文档 | session 级 shell parse、窗口化 rich text、高度索引、内容身份缓存、局部重解析 | 后台解析 + 4 ms 局部预算、块哈希复用、视口保活与实测高度、排版 Memo |
| 扩展语法 | 表格、任务、删除线、高亮、Wiki Link、FrontMatter、HTML 块、脚注引用等；公式/Mermaid 无专用排版 | 公式、Mermaid、脚注、提示块、`<details>`、HTML、图片/SVG/PDF 等预览 |
| 生态 | 与 MoUI 同版本、可直接作为依赖；`moui_markdown` 提供通用 chrome | Rust/CPUI；可借鉴设计，不可直接依赖 |
| 许可 | MoUI/MoMark 的许可见各自仓库 | GPL-3.0-or-later（Noto 同为 GPL，但实际不共享代码） |

## 5. 对 Noto（MoonBit + MoUI）的借鉴与建议

### 5.1 直接采用的部分

1. **以 `moui_richtext@0.11.5` 作为编辑器引擎，经 `editor/` 适配层接入。** App 的 Model 持有
   `MarkdownDocumentSession` 与 `MarkdownEditorSelection`；输入事件产生
   `MarkdownEditTransaction`，update 里 `session.apply(tx)`；源码字符串是保存到磁盘的唯一
   内容。不要从 `RichTextDocument` 反序列化回 Markdown。
2. **保持“源码 → 投影 → 排版/绘制”的单向数据流。** `app/` 不直接拼 RichText run；Markdown
   解析、reveal、表格/代码投影、窗口化都交给 `editor/` 适配层包装的引擎 API。文件 IO 留在
   Noto 自己的宿主/基础设施层，引擎不直接读写用户文件。
3. **Noto 的专属界面用 `moui_markdown@0.11.5` 与 MoUI 视图自建。** 大纲、查找替换、文档
   信息、HTML 导出优先复用通用件；MoMark 应用层只作为用法与测试案例参考，不作为依赖。
4. **第一版只承诺常用结构**：段落、标题、强调/删除线/高亮/行内代码、链接/图片、列表/任务、
   引用、围栏代码、表格、Frontmatter、Wiki Link（需验证）。公式不作为第一版重点，保证源码
   不被破坏即可；Mermaid 图表是用户确认的当前或后续版本重要优化项，见 §5.4。

### 5.2 从 Winc 借用的设计原则

1. **显示文字与源码的双向映射要做成显式模型，而不是散落调用。** 每次新增一种显示能力
   （图片、任务勾选、折叠、查找高亮、脚注标记、生成文字）都要问：这段显示文字对应哪个
   源码范围？删除/选区/光标落点如何换算？Winc 的 `SourceMap.Anchor`＋`Span.jumps` 是处理
   “生成文字”的清晰方案；MoUI 引擎已有 run 级映射，我们应把边界测试补齐，尤其覆盖中文、
   emoji、软换行、隐藏标记两端、表格单元格边界。
2. **reveal 的粒度是“光标接触的构造”，不是整块或整篇。** MoUI 引擎已有此行为；验收时应
   按 Winc 的场景检查：单击/移动光标不应让段落外观大范围跳动；退出构造后立即恢复排版；
   链接/图片目标编辑时整段构造保持原文可见；代码围栏只在首尾行显示；拖选时锚点固定。
3. **编辑走事务，结构操作走源码范围操作。** 回车/退格/列表续项/任务勾选/表格增删行列等
   都应表现为对 Markdown 源的确定性范围修改，再交给增量解析。Winc 的 `cells::change`、
   列表/围栏/任务源码操作是很好的行为对照；不要直接改显示 run。
4. **增量解析要有明确的“不可局部化”清单。** 借用 Winc 的清单：围栏/HTML 块、脚注、链接
   引用定义、YAML 头、跨空行的列表、跨块 HTML 样式/对齐、目录占位等必须回退全文解析。
   Noto 若增加自有解析/索引，也应照此设边界并用字节级往返测试锁定。
5. **内容身份缓存 + 前缀和高度索引 + 视口化渲染。** 对 Noto 的编辑器/索引实现，保持
   “未改块复用、只测可见窗口、滚动不触发重解析”的原则；不要把整篇 `RichTextDocument` 塞进
   通用滚动容器。Winc 的绘制后实测高度回写、块哈希复用、局部重排保活视口值得作为性能
   基准的参照。
6. **解析/排版/交互分层长期保留。** 即使现在用 `moui_richtext` 包内有多个文件，Noto 的
   `editor/` 适配层也应只暴露稳定边界：会话/事务、选区、显示窗口/主题、命令；将来若需要替换
   或扩展 Markdown 解析器，不污染 `app/` 与 `core/`。当 CLI/搜索等纯逻辑需要解析时，再把
   共享语义放进 `core/` 的纯 Markdown 模块，并用同一份语料对照编辑器行为（`moui_richtext`
   依赖 MoUI，不能直接成为 `core/` 依赖）。
7. **测试资产直接借鉴场景清单。** 用 Winc/MoMark 的行为点编写往返与交互语料：嵌套列表/
   引用、Setext、任务、代码围栏、表格单元格、HTML 块、Frontmatter、链接引用、脚注、
   中文输入法组合输入、拖选、撤销重做、复制纯文本、查找替换、软换行与生成文字后的光标。

### 5.3 不要照搬的部分

- 不要把 Winc 的 Rust/CPUI 排版器（`typeset`）、图片/公式/Mermaid/PDF 管线移植到 MoonBit；
  工作量远大于收益，且 MoUI 已有自己的富文本排版与 Skia 绘制。
- 不要实现一个独立的“通用代码编辑器 + Markdown 预览”双内核来绕开 `moui_richtext`；
  这会把输入法、撤销、选区、光标、IME 等最难的部分变成两份并长期漂移。
- 不要为了“所见即所得”另建一份富文本数据库或 Markdown AST 作为正文真源；所有持久化仍
  只写 Markdown 源。

## 6. 下一步验证清单（对应 Phase 0 的编辑器垂直切片）

1. 用 `moui_richtext@0.11.5` 在 Noto 的 `editor/` / `app/` 里做最小窗口：打开真实 Markdown、
   编辑、切换源码模式、保存、重新打开；逐字节比较未编辑区域。
2. 用含以下内容的语料验证行为与保留：嵌套列表/引用、任务、表格、代码块、图片、链接、
   Wiki Link、Frontmatter、软换行、中文与 emoji、HTML 块、脚注、公式/Mermaid（至少保源码）。
3. 验证输入法、光标/选区/拖选、撤销重做、查找替换、复制纯文本/源文本、软换行命中；
   记录引擎缺口与上游问题（不修改 MoUI 源码）。
4. 在大文档（单块大段、长代码块、长表格）上测输入到显示的延迟与滚动；确认使用
   `controlled_markdown_session_editor` 的窗口化路径而不是整篇 snapshot。
5. 根据结果决定：直接采用引擎即可满足的，进入最小编辑器；需要公式/Mermaid 等专用块视图的，
   先评估 `MarkdownBlockView` 扩展点或与 MoUI 上游协作，不先承诺。

### 5.4 Mermaid 图表的优先级与实现路径（2027-01-01 用户确认）

- **用户优先级**：数学公式没有迫切需求，可只保证源码保留；Mermaid 图表的显示作为当前版本
  或后续版本的重要优化重点。第一版 MVP 的标题 / 代码块 / checklist 目标不变。
- **引擎现状**：`moui_richtext@0.11.5` 没有 Mermaid 渲染，```` ```mermaid ```` 围栏目前只按
  普通代码块显示（可带代码高亮），不会画出图表。`moui_richtext` 的块视图扩展点是包内固定的
  `markdown_block_views` 注册表，当前只有 HTML 图片画廊；`MarkdownBlockView` 也没有可在包外
  构造的公开构造器。因此 Noto 不能只靠开关启用 Mermaid，需要上游扩展块视图 API，或在
  `editor/` 适配层/独立渲染路径中自行接管 Mermaid 块的显示。
- **可选实现路线（待 spike 比较）**：
  1. **外部渲染为图片**：用 Mermaid CLI（`mmdc`，本地 Node/Chromium）或等价本地工具把源码
     渲染为 SVG/PNG，再由 MoUI 显示图片。覆盖语法广、实现快；代价是外部依赖与体积，需要
     验证 MoUI `@views.image` 对 SVG 的支持（目前仅见 `icon_svg` 用于图标），以及异步渲染、
     缓存和离线可用性。
  2. **原生子集渲染**：在 MoonBit/MoUI 中实现常用图表（先 flowchart / sequence）的解析与
     绘制，复用引擎的富文本/图片 run 或自定义绘制；体验和离线最可控，但工作量大，不能一上来
     追 Mermaid 全语法。Winc 的 Rust `winc-typeset/src/diagram*` 只能作为布局与交互参考。
  3. **上游协作**：向 MoUI/MoMark 提议可注入的块视图/图表渲染接口，再在 Noto 中实现或接入；
     不修改 `.mooncakes` 里的 MoUI 源码，也不做私有 fork 依赖。
- **建议的 UX 与验收**：光标不在 Mermaid 块内时显示渲染图，光标进入块后显示原始代码以便编辑；
  源码是唯一事实，渲染/主题/宽度只作为缓存派生；解析失败时保留源码并显示错误提示；渲染按
  源码哈希与主题缓存、防抖并在后台执行，不阻塞输入。首个 spike 应选定 1–2 个真实使用频率最高
  的图表类型，给出与 Winc 的渲染/编辑效果对比后再决定是否扩展语法覆盖。
- **排期建议**：先完成 MVP 尚缺的真实文件打开 / 保存与中文输入法验证，使编辑器自身可靠；
  之后把 Mermaid 作为第一项编辑器扩展功能启动 spike，优先于公式排版与其他外围能力。

## 7. 主要来源

- MoUI / `moui_richtext` 0.11.5：`moui_richtext/editor_session*.mbt`、
  `markdown_model*.mbt`、`markdown_model_rich_text.mbt`、`editor_source_mapping.mbt`、
  `rich_text_markdown_session_editor.mbt`、`rich_text_document.mbt`；
  来源仓库 <https://github.com/wzzc-dev/MoUI>。
- MoMark 文档与源码：<https://github.com/wzzc-dev/MoMark>，
  `docs/markdown-editor.md`、`app/app.mbt`、`docs/layout-overview.md`。
- `moui_markdown` 包说明：<https://mooncakes.io/docs/wzzc-dev/moui_markdown/0.11.5>。
- Winc `0.4.408`：<https://github.com/DEEIX-AI/Winc>；
  `crates/winc-preview/src/markdown.rs`、`markdown/incremental.rs`、`markdown/reveal.rs`；
  `crates/winc-typeset/src/lib.rs`、`src/memo.rs`；
  `crates/winc-app/src/app/preview/markdown/live.rs`、`live_caret.rs`、
  `crates/winc-app/src/view/preview/markdown.rs`、`layout.rs`；
  `crates/winc-editor/src/lib.rs`、`README.zh-CN.md`、`crates/winc-typeset/Cargo.toml`。
- 本仓库 `cpui` 分支：以 Winc 为底座的旧 Noto（Rust），其 `README.md`、`CLAUDE.md` 和
  `crates/noto-preview`、`crates/noto-typeset`、`crates/noto-app` 可作对照。

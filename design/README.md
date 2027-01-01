# Noto 界面原型

当前界面方向的交互原型与预览图，对应设计文档
[docs/noto-2.0/07-ui-design.md](../docs/noto-2.0/07-ui-design.md)。

## 打开

用浏览器打开 [`noto-ui-preview.html`](./noto-ui-preview.html) 即可，建议使用
1440px 左右窗口。页面为自包含单文件，不加载外部字体、图片或网络资源。
支持浅色 / 深色主题与 URL 参数直达特定状态，参数说明见设计文档第 10 节。

> 原型是浏览器前端的状态模拟：复制路径写入的是浏览器剪贴板，
> “在 Finder 中显示”、新建笔记、导入附件等只给出提示或界面状态，
> 不会读写磁盘上的真实 Vault。

## 预览图

预览图由无头 Chrome 对当前原型截图生成（1440×900）：

| 文件 | 内容 |
| --- | --- |
| [`preview-light.png`](./preview-light.png) | 主界面（浅色）：文件树侧栏、悬浮大纲、可编辑属性 |
| [`preview-dark.png`](./preview-dark.png) | 主界面（深色主题） |
| [`preview-outline-hover.png`](./preview-outline-hover.png) | 悬浮大纲展开的标题面板 |
| [`preview-calendar.png`](./preview-calendar.png) | 右下角「我的日历」弹层与一天一篇说明 |
| [`preview-tab-context-menu.png`](./preview-tab-context-menu.png) | 文档页签右键菜单 |
| [`preview-source.png`](./preview-source.png) | 源码模式与 Frontmatter |
| [`preview-graph.png`](./preview-graph.png) | 右侧栏图谱标签 |
| [`preview-quick-switcher.png`](./preview-quick-switcher.png) | 快速切换 |
| [`preview-tags.png`](./preview-tags.png) | 资料库 · 标签视图 |
| [`preview-collections.png`](./preview-collections.png) | 资料库 · 集合视图 |
| [`preview-attachments.png`](./preview-attachments.png) | 资料库 · 附件管理 |
| [`preview-settings-daily.png`](./preview-settings-daily.png) | 设置 · 日历笔记 |
| [`preview-settings-agent.png`](./preview-settings-agent.png) | 设置 · Agent 访问 |
| [`preview-settings-attachments.png`](./preview-settings-attachments.png) | 设置 · 附件目录 |

## 约定

- 修改原型后请同步更新受影响的预览图与设计文档。
- 原型只是界面与交互方案，不替代 MoonBit + MoUI 实现；产品边界以
  [设计文档](../docs/noto-2.0/README.md) 为准。

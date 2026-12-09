# Today-UI 组件需求（Noto）

> 背景：Noto 当前使用 PrimeVue + ant-design-vue，计划全部替换为 today-ui（Fluent Design）。
> 版本基线：today-ui **0.4.0**（Noto 当前安装的是 0.2.0，迁移前需升级或 link 本地仓库）。
>
> 优先级：
> - **P0**：移除 PrimeVue 所必需，缺少则无法迁移。
> - **P1**：设置页/主题功能需要。
> - **P2**：编辑器工具栏和后续笔记功能需要。

---

## P0：移除 PrimeVue 所需

### 1. `TCard`

**用途**：Project 空状态（`<Card>没有项目</Card>`）、未来设置卡片。

**API**

```ts
interface CardProps {
  appearance?: 'filled' | 'outline' | 'subtle'
  size?: 'small' | 'medium' | 'large'
  padding?: string | number
}
```

**Slots**：`header`、`default`、`footer`

**要求**

- Fluent 视觉，背景/边框/圆角全部使用 token。
- 透传 `class`、`style`、`aria-*`。
- 无内部业务逻辑。

---

### 2. `TSpinner`

**用途**：`PageLoading.vue` 的全屏遮罩加载。

**API**

```ts
interface SpinnerProps {
  size?: 'tiny' | 'small' | 'medium' | 'large' // 默认 medium
  label?: string                               // 默认 "Loading"
  delay?: number                               // 毫秒，默认 0
}
```

**要求**

- 纯 CSS 动画，不依赖图片。
- 深浅主题自适应。
- `role="status"` + `aria-live="polite"`；`label` 作为可访问文本。
- 尊重 `prefers-reduced-motion`。

---

### 3. `TToast` / `useToast`

**用途**：替换 `ant-design-vue` 的 `message.warn("请填写完整")`；未来保存失败、导入结果等。

**API**

```ts
interface ToastOptions {
  title?: string
  body?: string
  intent?: 'success' | 'error' | 'warning' | 'info'
  duration?: number // 默认 3000ms；0 表示常驻
  closable?: boolean // 默认 true
  position?: 'top-start' | 'top-center' | 'top-end' | 'bottom-start' | 'bottom-center' | 'bottom-end'
}

interface ToastApi {
  show(options: ToastOptions): string
  success(options: Omit<ToastOptions, 'intent'>): string
  error(options: Omit<ToastOptions, 'intent'>): string
  warning(options: Omit<ToastOptions, 'intent'>): string
  info(options: Omit<ToastOptions, 'intent'>): string
  dismiss(id: string): void
  dismissAll(): void
}
```

**要求**

- 命令式 `useToast()`，同时提供 `<TToaster />` 挂载点。
- 支持堆叠、自动消失、hover 暂停、Escape 关闭。
- `role="status"` / `role="alert"`，不阻塞交互。
- 当前 today-ui 的 Toast 是空壳，需要补齐。

---

### 4. `TSelect`（或在 `TDropdown` 上增加选择模式）

**用途**：Sidebar 的 Vault 切换（当前 PrimeVue `Select`）。

> `TDropdown` 目前是菜单，不是选择器；直接用它替代 `Select` 会缺少“当前值展示 / 受控值 / change”语义。

**API**

```ts
interface SelectOption {
  label: string
  value: string | number
  disabled?: boolean
}

interface SelectProps {
  modelValue: string | number | null
  options: SelectOption[]
  optionLabel?: string // 支持直接传对象数组
  optionValue?: string
  placeholder?: string
  disabled?: boolean
  size?: 'small' | 'medium' | 'large'
  clearable?: boolean
}
```

**Emits**：`update:modelValue`、`change`

**要求**

- 触发器显示当前选中项的 label。
- 下拉支持键盘上下、回车、Escape；点击外部关闭。
- 单选；空值显示 placeholder。
- 若不想新增组件，可在 `TDropdown` 增加 `mode="select"`，但必须支持受控值。

---

### 5. `TContextMenu`（或给 `TMenu` 增加 `showAt`）

**用途**：Sidebar 文件树右键菜单（当前 PrimeVue `ContextMenu` + `menuRef.show(event)`）。

**API**

```ts
interface ContextMenuItem {
  key: string
  label: string
  icon?: string
  disabled?: boolean
  separator?: boolean
  command?: () => void
}

interface ContextMenuApi {
  showAt(event: MouseEvent | { x: number; y: number }, items: ContextMenuItem[]): void
  hide(): void
}
```

**Emits**：`select(key, item)`、`update:visible`

**要求**

- 键盘导航、Escape/外部点击关闭。
- 视口边界翻转/偏移，避免被裁切。
- 支持图标、禁用项、分隔线。
- 如果新增 `TContextMenu`，`TMenu` 可以保持静态菜单，不需要强行合并。

---

### 6. 现有组件的 API 补齐

#### `TButton`

已有：`appearance`、`size`、`shape`、`disabled`、`loading`、`loadingText`、`iconPosition`、`icon` slot。

需要补：

- `block?: boolean`：占满父容器宽度（Project 的 “Add Project” 按钮）。
- 文档化 icon-only 用法：

```vue
<TButton shape="circular" size="small" aria-label="新建文件">
  <template #icon><TIcon name="Add" /></template>
</TButton>
```

Noto 不使用 PrimeVue 的 `severity`；`severity="success"` 用 `appearance="primary"` 替代即可。

#### `TInput`

需要确认已支持：`v-model`、`type`、`placeholder`、`disabled`、`size`。若缺少 `type`/`placeholder` 透传，请补齐。

#### `TDialog`

当前是 `show` + `update:show`。Noto 现在用 `v-model:visible`，迁移时改成 `v-model:show` 即可。

需要确认：

- `footer` slot（AddProject 有 `#footer`）。
- focus trap、Escape/遮罩关闭、`lockScroll`。
- 可选：提供 `v-model:visible` 别名，降低迁移成本。

#### `TFileTree`

当前导出但按路线图“缺测试”。Noto 需要的受控与事件 API：

```ts
interface TreeNodeData {
  id: string
  label: string
  children?: TreeNodeData[]
  isLeaf?: boolean
  icon?: string
  expanded?: boolean
  selected?: boolean
}

interface FileTreeProps {
  data: TreeNodeData[]
  selectedKeys?: string[]
  expandedKeys?: string[]
  selectionMode?: 'single'
  lazyLoad?: (node: TreeNodeData) => Promise<TreeNodeData[]>
}

// events
'update:selectedKeys' (keys: string[])
'update:expandedKeys' (keys: string[])
'node-select' (node: TreeNodeData)
'node-expand' (node: TreeNodeData, expanded: boolean)
'node-contextmenu' (event: MouseEvent, node: TreeNodeData)
'node-dblclick' (node: TreeNodeData)
'node-drop' (dragNode: TreeNodeData, dropNode: TreeNodeData, position: 'before' | 'inside' | 'after')
```

**要求**

- 右键菜单优先 emit `node-contextmenu`，由外部 `TContextMenu` 渲染；或保留节点级 `contextMenu` 配置。
- 键盘导航、ARIA tree 语义。
- 文件/文件夹图标可通过节点 `icon` 或默认按扩展名映射。
- 支持隐藏指定目录（Noto 的 `assets/`、`.noto/`）。

#### `TIcon`

Noto 当前 `pi pi-*` 用法与需要的 Fluent 图标名：

| PrimeVue | 用途 | Fluent 图标 |
| --- | --- | --- |
| `pi-trash` | 删除 | `Delete` |
| `pi-folder` | 文件夹 | `Folder` |
| `pi-file-edit` | 重命名/编辑 | `Edit` |
| `pi-cog` | 设置 | `Settings` |
| `pi-plus` | 新建 | `Add` |
| `pi-image` | 图片文件 | `Image` |
| `pi-file-pdf` | PDF 文件 | `DocumentPdf` |
| `pi-file` | 普通文件 | `Document` |
| `pi-angle-double-left` | 展开侧边栏 | `ChevronDoubleLeft` |
| `pi-angle-double-right` | 收起侧边栏 | `ChevronDoubleRight` |

要求：`TIcon` 的 `name` 使用稳定的 Fluent 图标名，缺失的补进 `icons.tsx`，并在文档中给出映射表。

---

## P1：设置页所需

### `TSwitch`

```ts
interface SwitchProps {
  modelValue: boolean
  label?: string
  disabled?: boolean
  size?: 'small' | 'medium' | 'large'
}
```

- `update:modelValue`
- `role="switch"`、`aria-checked`、Space/Enter。

### `TSpinButton`

```ts
interface SpinButtonProps {
  modelValue: number
  min?: number
  max?: number
  step?: number
  precision?: number
  disabled?: boolean
  size?: 'small' | 'medium' | 'large'
}
```

- `update:modelValue`、`change`
- 支持键盘上下、按住加速。

### `TSegmentedControl`

```ts
interface SegmentedControlProps {
  modelValue: string | number
  options: Array<{ label: string; value: string | number; icon?: string }>
  disabled?: boolean
  size?: 'small' | 'medium' | 'large'
}
```

- `update:modelValue`
- 用于主题模式（light/dark/auto）等。

### `TDivider`

```ts
interface DividerProps {
  orientation?: 'horizontal' | 'vertical'
  appearance?: 'default' | 'strong' | 'subtle'
  inset?: boolean
}
```

### 主题辅助 API（非组件）

当前只有 `data-theme` 属性，且选择器限定 `:root`。Noto 需要：

```ts
setTheme(theme: 'light' | 'dark' | 'teams-light' | 'teams-dark', el?: HTMLElement): void
getTheme(el?: HTMLElement): string
```

并支持子树主题（选择器不要只限定 `:root`），用于未来的局部主题切换。

---

## P2：编辑器工具栏与后续功能

- `TToolbar` / `TToolbarButton` / `TToolbarDivider`
- `TCheckbox`（任务列表、设置）
- `TCombobox`（快速打开、标签选择；设计结论见下）
- `TTag`（标签）
- `TSlider`（编辑器宽度、缩放）
- `TColorPicker`（标签颜色、主题色）
- `TPopover` / `TTooltip`：已有，补充定位、键盘、ARIA 文档。

### `TCombobox` 设计结论

- **单选**。V1 的所有场景都是单值：快速打开是打开一个文件、标签是插入一个标签、命令面板是执行一条命令。不做 `multiple`；将来出现批量场景（批量移动、批量打标签）再新增 `TMultiCombobox`，不要把单值的 `modelValue: string` 改成数组——那是破坏性变更。
- **自由输入默认关闭**。`allowCustom` 默认 `false`；标签选择器开启，回车把原始输入作为新值提交并 emit `create`，由 App 登记/落盘。快速打开保持关闭，避免误建文件；以后要 Obsidian 的“回车即创建”，开这个开关并配 `customLabel` 即可。
- **过滤规则：包含匹配（大小写不敏感），前缀匹配优先排序**。不提供 `filterMode` 开关。理由：文件名的可识别部分常在中后段（`2026-11-11-meeting.md` 输入 `meeting`），纯前缀会漏；纯包含又会把前缀命中的最佳候选淹没，所以用排序补偿。模糊子序列匹配暂不做。
- **不需要 `TSearchBox`**。TCombobox 覆盖快速打开和标签选择；全文搜索是“侧栏面板 + 结果列表”，用 `TInput` 即可，结果由 App 渲染，不需要下拉壳。等有 3 处以上“搜索图标 + 清除 + 防抖”的输入，再抽 `TSearchInput`。
- `TSelect` 保持“只能选、不能输入”的表单控件定位，不与 TCombobox 合并；合并会让两边都变复杂。

**API**

```ts
interface ComboboxOption {
  label: string
  value: string
  description?: string
  disabled?: boolean
  [key: string]: unknown // 业务字段透传到 #option
}

interface ComboboxProps {
  modelValue: string | null
  options: ComboboxOption[]
  placeholder?: string
  disabled?: boolean
  size?: 'small' | 'medium' | 'large'
  allowCustom?: boolean                   // 默认 false
  customLabel?: (query: string) => string // 默认 `创建「${query}」`
  emptyText?: string                      // 默认 "无匹配项"
  filterable?: boolean                    // 默认 true；false 时由 App 异步过滤
  debounce?: number                       // 默认 0，仅作用于 search 事件
  loading?: boolean                       // 远程搜索时显示加载行
  maxHeight?: number
}
```

**Emits**：`update:modelValue`、`select(option)`、`create(query)`、`search(query)`

**Slots**：`#option="{ option, query }"`、`#empty="{ query }"`、`#footer`

**要求**

- 键盘：↑/↓/Home/End 移动，Enter 选中，Escape 关闭并还原，Tab 关闭。
- 中文输入法：`compositionstart` / `compositionend` 期间不触发过滤和 `search`，避免拼音阶段列表闪烁。
- 输入即打开下拉；无输入时展示全部 options，超出 `maxHeight` 滚动。
- 选中项自动滚进可视区；使用 `role="combobox" / "listbox" / "option"` 与 `aria-activedescendant`。
- 输入框复用 `TInput` 的视觉与尺寸，不另起一套样式。
- `filterable=false` 时不得对 App 传入的 `options` 二次过滤。

---

## 验收标准

- 每个 P0 组件在 Histoire 中有 story 和交互示例。
- 受控/非受控两种模式都有文档和测试。
- 键盘可达，ARIA 正确，深浅主题下视觉一致。
- 不破坏现有 today-ui 导出。
- `TFileTree`、`TDropdown`、`TMenu` 当前“已导出但缺测试”，Noto 依赖前需要补测试。

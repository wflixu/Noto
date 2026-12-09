<template>
  <div class="sidebar">
    <div class="move">
      <MoveBar />
    </div>
    <div class="content">
      <div class="title">
        <template v-if="isToc">
          <svg viewBox="0 0 24 24" xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink"
            width="24" height="24" fill="none" @click="onToggle" class="cursor-pointer">
            <rect id="toc" width="24" height="24" x="0.000000" y="0.000000" fill="rgba(120, 118, 118, 1)"
              fill-opacity="0" />
            <path id="矢量 1"
              d="M18.984 13.9713L18.984 11.0272L21 11.0272L21 13.9713L18.984 13.9713ZM18.984 5L21 5L21 8.01435L18.984 8.01435L18.984 5ZM18.984 20L18.984 16.9856L21 16.9856L21 20L18.984 20ZM3 20L3 16.9856L17.016 16.9856L17.016 20L3 20ZM3 13.9713L3 11.0272L17.016 11.0272L17.016 13.9713L3 13.9713ZM3 8.01435L3 5L17.016 5L17.016 8.01435L3 8.01435Z"
              fill="rgba(120, 118, 118, 1)" fill-rule="nonzero" />
          </svg>
          <span>
            Table of Contents
          </span>
        </template>

        <template v-else>
          <svg viewBox="0 0 24 24" xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink"
            width="24" height="24" fill="none" class="cursor-pointer" @click="onToggle">
            <rect id="file-tree" width="24" height="24" x="0.000000" y="0.000000" fill="rgba(120, 118, 118, 1)"
              fill-opacity="0" />
            <path id="矢量 2"
              d="M3 3L9 3L9 7L3 7L3 3ZM15 10L21 10L21 14L15 14L15 10M15 17L21 17L21 21L15 21L15 17ZM13 13L7 13L7 18L13 18L13 20L5 20L5 9L7 9L7 11L13 11L13 13L13 13Z"
              fill="rgba(120, 118, 118, 1)" fill-rule="nonzero" />
          </svg>
          <span>
            Files
          </span>
        </template>
        <span></span>
      </div>
      <div v-if="isToc" class="toc">
        <div v-if="outline.length === 0" class="toc-empty">当前笔记没有标题</div>
        <ul v-else>
          <li v-for="item in visibleOutline" :key="item.id" class="toc-item"
            :style="{ paddingLeft: `${8 + (item.level - 1) * 14}px` }" @click="onOutlineClick(item)">
            <span class="toc-caret" :class="{ invisible: !hasChildren(item) }"
              @click.stop="hasChildren(item) && toggleCollapse(item.id)">
              {{ isCollapsed(item.id) ? '▸' : '▾' }}
            </span>
            <span class="toc-text" :title="item.text">{{ item.text }}</span>
          </li>
        </ul>
      </div>
      <template v-else>
        <ContextMenu ref="menuRef" :model="items" />
        <Tree class="dir" v-model:selectionKeys="selectedKeys" v-model:expandedKeys="expandedKeys"
          selectionMode="single" :value="treeData" @nodeSelect="onSelect">
          <template #default="{ node }">
            <div @contextmenu="onRightClick($event, node)">
              <span>{{ node.label }}</span>
            </div>
          </template>
        </Tree>
      </template>
    </div>
    <div class="footer">
      <Button icon="pi pi-plus" aria-label="Save" size="small" @click="onCreateFile" />
      <Select :value="systemStore.editingProject?.path" size="small" :options="projects" optionLabel="title"
        option-value="path" class="w-full md:w-56" @change="onSelectProject" />
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted, computed, watch } from 'vue';
import { readDir, writeTextFile, remove, rename, exists } from '@tauri-apps/plugin-fs';
import { save } from '@tauri-apps/plugin-dialog';
import { join } from '@tauri-apps/api/path';
import type { DirEntry } from '@tauri-apps/plugin-fs';
import type { TreeNode } from 'primevue/treenode';
import Button from 'primevue/button';
import ContextMenu from 'primevue/contextmenu';
import MoveBar from '../../components/MoveBar.vue';
import { useSystemStoreHook } from '../../store/store';
import { flushPendingChanges, revealPosition } from '../../components/editor/editor-session';
import type { IOutlineItem } from '../../shared/interface';

// 定义文件系统条目的类型，用于处理 Tauri fs API 返回的数据
type FileSystemEntry = {
  name: string;
  path: string;
  isDirectory: boolean;
  children?: FileSystemEntry[];
}

// Vault 根目录下对用户隐藏的应用目录
const HIDDEN_ROOT_DIRS = new Set(['assets', '.noto']);


// 使用全局状态
const isToc = computed(() => {
  return systemStore.sidebarType === 'toc';
})
const onToggle = () => {
  if (systemStore.sidebarType === 'file') {
    systemStore.setSidebarType('toc');
  } else {
    systemStore.setSidebarType('file');
  }
}


const systemStore = useSystemStoreHook();

const expandedKeys = ref<string[]>([]);
const selectedKeys = ref<string[]>([]);
const treeData: any[] = reactive([]);

// ---- 大纲（TOC）----
const outline = computed(() => systemStore.outline);
const collapsed = ref<Set<string>>(new Set());

const isCollapsed = (id: string) => collapsed.value.has(id);

const hasChildren = (item: IOutlineItem) => {
  const list = systemStore.outline;
  const index = list.findIndex(i => i.id === item.id);
  return index >= 0 && !!list[index + 1] && list[index + 1].level > item.level;
};

// 折叠某个标题后，隐藏它下面层级更深的标题，直到遇到同级或更高级标题
const visibleOutline = computed(() => {
  const result: IOutlineItem[] = [];
  let hideLevel = Infinity;
  for (const item of systemStore.outline) {
    if (item.level > hideLevel) continue;
    hideLevel = Infinity;
    result.push(item);
    if (collapsed.value.has(item.id) && hasChildren(item)) {
      hideLevel = item.level;
    }
  }
  return result;
});

const toggleCollapse = (id: string) => {
  const next = new Set(collapsed.value);
  if (next.has(id)) {
    next.delete(id);
  } else {
    next.add(id);
  }
  collapsed.value = next;
};

const onOutlineClick = (item: IOutlineItem) => {
  revealPosition(item.pos);
};

// 切换笔记时重置折叠状态，并让文件树选中项与真实打开的文件保持一致
watch(() => systemStore.editingFilePath, (path) => {
  selectedKeys.value = path ? [path] : [];
  if (collapsed.value.size > 0) {
    collapsed.value = new Set();
  }
});

const projects = computed(() => {
  return systemStore.projects;
})

const menuRef = ref();
const selectedNode = ref<TreeNode | null>(null);

// 动态菜单项
const items = computed(() => {
  if (!selectedNode.value) return [];

  const node = selectedNode.value;
  const baseItems = [
    {
      label: '重命名',
      icon: 'pi pi-file-edit',
      command: () => handleRename(node)
    }
  ];

  // 只有文件才显示删除选项
  if (!node.isDirectory) {
    baseItems.push({
      label: '删除',
      icon: 'pi pi-trash',
      command: () => handleDelete(node)
    });
  }

  return baseItems;
});

const onRightClick = (event: MouseEvent, node: TreeNode) => {
  event.preventDefault();
  selectedNode.value = node;
  menuRef.value?.show(event);
}

const projectItems = projects.value.map(item => {
  return {
    name: item.title,
    code: item.path
  }
})

const initFiles = async () => {
  try {
    // 清空现有数据
    if (treeData.length > 0) {
      treeData.splice(0, treeData.length);
    }

    const curProject = systemStore.editingProject
    if (!curProject || !curProject.path) {
      console.warn('No current project or path available');
      return
    }

    const projectPath = curProject.path;

    const root = {
      label: projectPath.split('/').pop() || 'Untitled Project',
      data: projectPath,
      key: projectPath,
      selectable: false,
      icon: 'pi pi-folder',
      children: []
    } as TreeNode;

    try {
      // 读取目录内容
      const entries = await readDir(projectPath);

      type DataNode = TreeNode & {
        leaf?: boolean;
        isDirectory?: boolean;
      };

      // 递归处理目录条目
      async function processEntries(entries: DirEntry[], parent: DataNode): Promise<void> {
        for (const entry of entries) {
          try {
            // 将 DirEntry 转换为我们可用的格式
            const fileEntry = entry as unknown as FileSystemEntry;

            // 跳过隐藏文件和系统文件
            if (fileEntry.name?.startsWith('.') || fileEntry.name?.endsWith('.DS_Store')) {
              continue;
            }

            // PRD 3.1.4 / 3.9.4：约定目录只在 Vault 根目录隐藏
            if (
              parent.key === projectPath &&
              fileEntry.isDirectory &&
              HIDDEN_ROOT_DIRS.has(fileEntry.name)
            ) {
              continue;
            }

            const fullPath = await join(parent.key as string, fileEntry.name);

            const node: DataNode = {
              label: fileEntry.name,
              icon: fileEntry.isDirectory ? 'pi pi-folder' : getFileIcon(fileEntry.name),
              key: fullPath,
              children: [],
              selectable: !fileEntry.isDirectory,
              isDirectory: fileEntry.isDirectory,
              leaf: !fileEntry.isDirectory
            };

            // 如果是目录，递归处理子内容
            if (fileEntry.isDirectory) {
              node.selectable = false;
              node.leaf = false;
              try {
                const subEntries = await readDir(fullPath);
                await processEntries(subEntries, node);
              } catch (subError) {
                console.warn(`Failed to read subdirectory ${fullPath}:`, subError);
                // 即使子目录读取失败，仍保留目录节点
              }
            }

            parent.children?.push(node);
          } catch (error) {
            const fileEntry = entry as unknown as FileSystemEntry;
            console.warn(`Failed to process entry ${fileEntry?.name || 'unknown'}:`, error);
            // 继续处理其他条目，不中断整个过程
          }
        }
      }

      await processEntries(entries, root);
      treeData.push(root);

      // 恢复选中状态
      if (systemStore.editingFilePath) {
        selectedKeys.value = [systemStore.editingFilePath];

        // 展开到文件的路径
        const pathParts = systemStore.editingFilePath.split('/');
        for (let i = 1; i < pathParts.length - 1; i++) {
          const parentPath = pathParts.slice(0, i + 1).join('/');
          expandedKeys.value.push(parentPath);
        }
        expandedKeys.value.push(projectPath);
      }

    } catch (readError) {
      console.error(`Failed to read directory ${projectPath}:`, readError);
      // 即使目录读取失败，仍显示根节点
      treeData.push(root);
    }

  } catch (error) {
    console.error('Error in initFiles:', error);
  }
}

// 根据文件扩展名返回对应图标
const getFileIcon = (fileName: string): string => {
  const ext = fileName.split('.').pop()?.toLowerCase();
  switch (ext) {
    case 'md':
    case 'markdown':
      return 'pi pi-file-edit';
    case 'yml':
    case 'yaml':
      return 'pi pi-cog';
    case 'pdf':
      return 'pi pi-file-pdf';
    case 'png':
    case 'jpg':
    case 'jpeg':
    case 'gif':
      return 'pi pi-image';
    default:
      return 'pi pi-file';
  }
}

// 处理重命名
const handleRename = async (node: TreeNode) => {
  if (!node?.key) return;

  try {
    // 重命名当前文件前，先把未保存内容写回它自己
    if (systemStore.editingFilePath === node.key) {
      const saved = await flushPendingChanges();
      if (!saved) return;
    }

    const filePath = await save({
      title: "重命名文件",
      filters: [{
        name: '文件',
        extensions: ['md', 'markdown']
      }],
      defaultPath: node.key as string
    });

    if (filePath && filePath !== node.key) {
      if (await exists(filePath)) {
        const overwrite = confirm(`"${filePath}" 已存在，是否覆盖？`);
        if (!overwrite) return;
      }

      await rename(node.key as string, filePath);

      // 如果重命名的文件是当前编辑的文件，更新编辑路径
      if (systemStore.editingFilePath === node.key) {
        systemStore.setEditingFilePath(filePath);
      }

      await initFiles();
    }
  } catch (error) {
    console.error('重命名失败:', error);
  }
};

// 处理删除
const handleDelete = async (node: TreeNode) => {
  if (!node?.key || node.isDirectory) return;

  // 确认删除
  const confirmDelete = confirm(`确定要删除文件 "${node.label}" 吗？`);
  if (!confirmDelete) return;

  try {
    // 删除当前文件前先落盘，避免自动保存把已删除的文件又写回来
    if (systemStore.editingFilePath === node.key) {
      const saved = await flushPendingChanges();
      if (!saved) return;
    }

    await remove(node.key as string);

    // 如果删除的是当前编辑的文件，清空编辑器
    if (systemStore.editingFilePath === node.key) {
      systemStore.setEditingFilePath('');
    }

    await initFiles();
  } catch (error) {
    console.error('删除失败:', error);
  }
};

const onSelect = (event: { node?: TreeNode } | TreeNode) => {
  // PrimeVue 4 的 nodeSelect 事件是 { originalEvent, node }，
  // 兼容直接传 node 的旧写法。
  const node = (event as { node?: TreeNode })?.node ?? (event as TreeNode);
  if (!node?.key) return;
  if ((node as { isDirectory?: boolean }).isDirectory) return;
  systemStore.setEditingFilePath(node.key as string);
}

const onCreateFile = async () => {
  const filePath = await save({
    title: "新建文件",
    filters: [{
      name: 'untitled',
      extensions: ['md', 'markdown']
    }],
    defaultPath: systemStore.editingProject?.path

  });
  if (!filePath) return;

  try {
    // 用户可能在对话框里选了已有文件，不能清空它
    if (!(await exists(filePath))) {
      await writeTextFile(filePath, '');
    }
    systemStore.setEditingFilePath(filePath);
    await initFiles();
  } catch (error) {
    console.error('新建文件失败:', error);
  }
}

const onSelectProject = async (event: { value?: string }) => {
  // PrimeVue 4 的 Select change 事件是 { originalEvent, value }
  const path = event?.value;
  const selectedProject = systemStore.projects.find(item => item.path === path);
  if (!selectedProject) return;
  if (selectedProject.path === systemStore.editingProject?.path) return;

  const saved = await flushPendingChanges();
  if (!saved) return;

  systemStore.selectProject(selectedProject)
  window.location.reload();
}

onMounted(() => {
  console.info('------')
  initFiles().then(() => {
    // console.log(JSON.stringify(treeData))
  });
})


</script>

<style scoped>
.sidebar {
  width: 300px;
  height: 100%;
  display: grid;
  grid-template-columns: 1fr;
  grid-template-rows: 32px 1fr 36px;
  border-right: 1px solid #ddd;
  position: relative;

  .move {
    height: 32px;
    padding-left: 80px;
  }

  .title {
    height: 40px;
    padding: 8px 16px 0 16px;
    display: flex;
    justify-content: space-between;
    align-items: center;
    border-bottom: 1px solid #ddd;
  }

  & :deep(.dir) {
    height: calc(100% - 40px);
    padding: 8px 0;
    overflow-y: auto;
  }

  .toc {
    height: calc(100% - 40px);
    padding: 8px 0;
    overflow-y: auto;

    .toc-empty {
      padding: 12px 16px;
      color: #999;
      font-size: 12px;
    }

    ul {
      list-style: none;
      margin: 0;
      padding: 0 8px;
    }

    .toc-item {
      display: flex;
      align-items: center;
      gap: 4px;
      padding: 4px 8px;
      border-radius: 4px;
      cursor: pointer;
      font-size: 13px;
      color: #2c3e50;
      overflow: hidden;

      &:hover {
        background: #e9ecef;
      }
    }

    .toc-caret {
      width: 12px;
      flex-shrink: 0;
      color: #888;
      font-size: 10px;
      line-height: 1;
      user-select: none;

      &.invisible {
        visibility: hidden;
      }
    }

    .toc-text {
      overflow: hidden;
      text-overflow: ellipsis;
      white-space: nowrap;
    }
  }

  .footer {
    height: 36px;
    padding: 0 16px;
    gap: 8px;
    border-top: 1px solid #ddd;
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
}
</style>
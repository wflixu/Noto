<template>
    <div class="markdown-editor">
        <editor-content :editor="editor" class="tiptap-editor" />
    </div>
</template>

<script setup lang="ts">
import { onMounted, onUnmounted, ref, watch } from 'vue'
import { useEditor, EditorContent } from '@tiptap/vue-3'
import StarterKit from '@tiptap/starter-kit'
import { TaskItem, TaskList } from '@tiptap/extension-list'
import CodeBlock from '@tiptap/extension-code-block'
import { Markdown } from '@tiptap/markdown';
import { useSystemStoreHook } from '../../store/store';
import { readTextFile, writeTextFile, writeFile, mkdir } from '@tauri-apps/plugin-fs';
import { join } from '@tauri-apps/api/path';
import { convertFileSrc } from '@tauri-apps/api/core';
import { confirmSaveChanges, showFileError } from '../../utils/dialog-utils';
import { registerFlushHandler, registerRevealHandler } from './editor-session';
import { Image } from './extensions/Image';
import {
    createImageFileName,
    resolveImageAbsPath,
    toRelativeImageSrc,
} from './image-assets';
import type { IOutlineItem } from '../../shared/interface';

const systemStore = useSystemStoreHook();

const AUTOSAVE_DELAY = 2000;

// 当前编辑器里装的是哪个文件的内容。所有保存都以它为准，
// 而不是 systemStore.editingFilePath——后者在切换文件时已经指向新文件了。
const loadedPath = ref('');
const isSaving = ref(false);
const hasUnsavedChanges = ref(false);

// 内容版本号：保存期间用户继续输入时，不会把 dirty 状态错误地清掉。
let revision = 0;
// 同一时间只允许一个保存请求；切换文件时必须等它写完再加载新文件。
let activeSave: Promise<boolean> | null = null;
// 使旧的异步加载失效（换文件、清空、删除时递增）。
let loadRequestId = 0;
// 文件切换串行执行，避免连续点击时两次加载互相覆盖。
let switchQueue: Promise<void> = Promise.resolve();

// 发送状态更新到状态栏
const emitStatusUpdate = (type: 'saving' | 'saved' | 'loading' | 'error', text: string) => {
    window.dispatchEvent(new CustomEvent('save-status', {
        detail: { type, text }
    }))
}

const emitUnsavedChangesUpdate = (hasChanges: boolean) => {
    window.dispatchEvent(new CustomEvent('unsaved-changes', {
        detail: hasChanges
    }))
}

const setDirty = (hasChanges: boolean) => {
    if (hasUnsavedChanges.value === hasChanges) return;
    hasUnsavedChanges.value = hasChanges;
    emitUnsavedChangesUpdate(hasChanges);
}

// Editor - 配置编辑器，正确使用@tiptap/markdown
const editor = useEditor({
    content: '',
    contentType: 'markdown',
    extensions: [
        StarterKit,
        TaskList,
        TaskItem.configure({
          nested: true,
        }),
        CodeBlock,
        Image.configure({
            resolveSrc: (src: string) => {
                const notePath = loadedPath.value;
                if (!notePath || /^[a-z][a-z0-9+.-]*:/i.test(src)) return src;
                try {
                    return convertFileSrc(resolveImageAbsPath(notePath, src));
                } catch (error) {
                    console.warn('Failed to resolve image source:', error);
                    return src;
                }
            },
        }),
        Markdown,
    ],
    onUpdate: () => {
        revision += 1;
        setDirty(true);
        updateStatistics()
        updateCursorPosition()
        updateOutline()
        scheduleAutoSave()
    },
    onSelectionUpdate: () => {
        updateCursorPosition()
    },
    editorProps: {
        attributes: {
            spellcheck: 'false',
        },
        handlePaste: (_view, event) => {
            const files: File[] = [];
            const items = event.clipboardData?.items;

            if (items) {
                for (const item of Array.from(items)) {
                    if (item.kind === 'file' && item.type.startsWith('image/')) {
                        const file = item.getAsFile();
                        if (file) files.push(file);
                    }
                }
            }

            if (files.length === 0) return false;

            event.preventDefault();
            void insertImages(files);
            return true;
        },
    },
})

// 自动保存：每次输入都重置计时器，避免“第一次输入后 60 秒才保存”。
let saveTimeout: ReturnType<typeof setTimeout> | null = null;

const cancelAutoSave = () => {
    if (saveTimeout !== null) {
        clearTimeout(saveTimeout);
        saveTimeout = null;
    }
};

const scheduleAutoSave = () => {
    cancelAutoSave();
    saveTimeout = setTimeout(() => {
        saveTimeout = null;
        if (hasUnsavedChanges.value) {
            void saveCurrentFile();
        }
    }, AUTOSAVE_DELAY);
};

type LoadResult = 'loaded' | 'failed' | 'stale';

// 文件操作函数
const loadFileContent = async (filePath: string): Promise<LoadResult> => {
    const ed = editor.value;
    if (!filePath || !ed) return 'failed';

    const requestId = ++loadRequestId;
    const previousLoadedPath = loadedPath.value;

    try {
        emitStatusUpdate('loading', '加载中...');
        const content = await readTextFile(filePath);

        // 期间又切换了文件或清空了编辑器，丢弃这次结果
        if (requestId !== loadRequestId) return 'stale';

        // 先更新路径再 setContent：图片节点在渲染时会用 loadedPath 解析相对路径
        loadedPath.value = filePath;
        ed.commands.setContent(content, {
            contentType: 'markdown',
            emitUpdate: false,
        });
        setDirty(false);
        cancelAutoSave();

        updateStatistics();
        updateCursorPosition();
        updateOutline();

        emitStatusUpdate('saved', '加载完成');
        return 'loaded';
    } catch (error) {
        if (requestId !== loadRequestId) return 'stale';
        loadedPath.value = previousLoadedPath;
        console.error('Failed to load file:', error);
        emitStatusUpdate('error', '加载失败');
        await showFileError('读取文件失败', error);
        return 'failed';
    }
};

const clearEditor = () => {
    loadRequestId += 1;
    cancelAutoSave();
    loadedPath.value = '';
    editor.value?.commands.setContent('', { emitUpdate: false });
    setDirty(false);
    updateOutline();
    systemStore.setEditingInfo({
        wordCount: 0,
        charCount: 0,
        cursorLine: 1,
        cursorCol: 1,
    });
};

const saveCurrentFile = (): Promise<boolean> => {
    if (activeSave) return activeSave;

    const ed = editor.value;
    const path = loadedPath.value;
    if (!path || !ed) return Promise.resolve(false);

    const saveRevision = revision;
    isSaving.value = true;
    emitStatusUpdate('saving', '保存中...');

    const savePromise = (async () => {
        try {
            const markdownContent = ed.getMarkdown();
            await writeTextFile(path, markdownContent);

            // 保存期间又输入了内容，就保持 dirty，交给下一次自动保存
            if (revision === saveRevision && loadedPath.value === path) {
                setDirty(false);
                cancelAutoSave();
            }
            emitStatusUpdate('saved', '已保存');
            return true;
        } catch (error) {
            console.error('Failed to save file:', error);
            emitStatusUpdate('error', '保存失败');
            await showFileError('保存文件失败', error);
            return false;
        } finally {
            isSaving.value = false;
            activeSave = null;
        }
    })();

    activeSave = savePromise;
    return savePromise;
};

// 等正在进行的保存结束；如果期间又改过，再保存一次。
const flushPendingChanges = async (): Promise<boolean> => {
    if (activeSave) {
        const saved = await activeSave;
        if (!saved) return false;
    }
    if (!hasUnsavedChanges.value) return true;
    return saveCurrentFile();
};

const unregisterFlushHandler = registerFlushHandler(flushPendingChanges);

// 粘贴图片：写到 <vault>/assets/images/，Markdown 里插入相对路径
const insertImages = async (files: File[]) => {
    const ed = editor.value;
    const vaultPath = systemStore.editingProject?.path;
    const notePath = loadedPath.value;

    if (!ed || !vaultPath || !notePath) {
        await showFileError('插入图片失败', new Error('请先打开一篇笔记'));
        return;
    }

    const insertAt = ed.state.selection.from;

    try {
        const imagesDir = await join(vaultPath, 'assets', 'images');
        await mkdir(imagesDir, { recursive: true });

        for (let i = 0; i < files.length; i += 1) {
            const file = files[i];
            const fileName = createImageFileName(file.type);
            const absolutePath = await join(imagesDir, fileName);
            const bytes = new Uint8Array(await file.arrayBuffer());
            await writeFile(absolutePath, bytes);

            // 写入期间切换了笔记，就不要把图片插进别的文档
            if (editor.value !== ed || loadedPath.value !== notePath) return;

            const src = toRelativeImageSrc(notePath, absolutePath);
            ed.chain()
                .focus()
                .insertContentAt(insertAt + i, { type: 'image', attrs: { src, alt: '' } })
                .run();
        }
    } catch (error) {
        console.error('Failed to insert image:', error);
        emitStatusUpdate('error', '图片保存失败');
        await showFileError('保存图片失败', error);
    }
};

/**
 * 切换文件。顺序很重要：
 * 1. 先把旧文件的未保存内容写回旧文件；
 * 2. 再加载新文件。
 * 旧实现直接保存到 editingFilePath（此时已是新文件），会把新文件覆盖掉。
 */
const handleFileChange = async (newPath: string) => {
    if (systemStore.editingFilePath !== newPath) return;
    if (newPath === loadedPath.value) return;

    if (!newPath) {
        clearEditor();
        return;
    }

    const previousPath = loadedPath.value;

    if (previousPath && hasUnsavedChanges.value) {
        // 弹窗期间不要触发自动保存，否则“丢弃”会失去意义
        cancelAutoSave();
        const shouldSave = await confirmSaveChanges(previousPath);
        if (shouldSave) {
            const saved = await flushPendingChanges();
            if (!saved) {
                // 保存失败：留在原文件，避免把内容写进新文件
                systemStore.setEditingFilePath(previousPath);
                return;
            }
        } else {
            // 用户选择丢弃：立刻清空，防止加载失败时旧内容被再次保存
            clearEditor();
        }
    }

    const result = await loadFileContent(newPath);
    if (result === 'loaded' || result === 'stale') return;

    // 加载失败：不要留下“编辑器里是旧内容、状态栏是新路径”的状态
    clearEditor();
    if (previousPath) {
        const restored = await loadFileContent(previousPath);
        if (restored === 'loaded') {
            systemStore.setEditingFilePath(previousPath);
            return;
        }
    }
    systemStore.setEditingFilePath('');
};

// 监听 editingFilePath 变化
watch(
    () => systemStore.editingFilePath,
    (newPath) => {
        switchQueue = switchQueue
            .then(() => handleFileChange(newPath))
            .catch((error) => console.error('切换文件失败:', error));
    },
);

// 监听编辑器初始化完成，然后加载文件
watch(editor, async (newEditor) => {
    if (!newEditor) return;
    const path = systemStore.editingFilePath;
    if (!path) return;

    const result = await loadFileContent(path);
    if (result === 'failed') {
        clearEditor();
        systemStore.setEditingFilePath('');
    }
}, { immediate: true });

// 统计函数
const updateStatistics = () => {
    if (!editor.value) return

    const text = editor.value.getText()
    const words = text.trim().split(/\s+/).filter(word => word.length > 0)
    systemStore.setEditingInfo({
        wordCount: words.length,
        charCount: text.length,
    })
}

const updateCursorPosition = () => {
    if (!editor.value) return

    const { from } = editor.value.state.selection
    const doc = editor.value.state.doc
    const text = doc.textBetween(0, from)
    const lines = text.split('\n')

    systemStore.setEditingInfo({
        cursorLine: lines.length,
        cursorCol: lines[lines.length - 1].length + 1,
    })
}

// 大纲：从 ProseMirror 文档里直接取标题节点。
// 不查 DOM，避免把编辑器之外的 h1/h2 也算进来（Typster 的旧实现就有这个问题）。
const updateOutline = () => {
    const ed = editor.value;
    if (!ed) {
        systemStore.setOutline([]);
        return;
    }

    const items: IOutlineItem[] = [];
    ed.state.doc.descendants((node, pos) => {
        if (node.type.name !== 'heading') return;
        const text = node.textContent.trim();
        if (!text) return;
        items.push({
            id: `h-${items.length}`,
            level: node.attrs.level as number,
            text,
            pos,
        });
    });
    systemStore.setOutline(items);
};

// 点击大纲：把光标移到标题起始处并滚动过去。
// 不直接用 DOM 元素的 scrollIntoView，滚动交给 ProseMirror 处理更可靠。
const revealByPosition = (pos: number) => {
    const ed = editor.value;
    if (!ed) return;

    const maxPos = ed.state.doc.content.size;
    const target = Math.min(Math.max(pos + 1, 1), maxPos);
    ed.chain().focus().setTextSelection(target).scrollIntoView().run();
};

const unregisterRevealHandler = registerRevealHandler(revealByPosition);

// 键盘快捷键处理
const handleKeyDown = (event: KeyboardEvent) => {
    // Command/Ctrl + S 保存
    if ((event.metaKey || event.ctrlKey) && event.key === 's') {
        event.preventDefault();
        if (hasUnsavedChanges.value) {
            void flushPendingChanges();
        }
    }
};

// 暴露保存函数供外部使用
defineExpose({
    saveFile: saveCurrentFile,
    flushPendingChanges,
    hasUnsavedChanges: () => hasUnsavedChanges.value,
    isSaving: () => isSaving.value
});

const handleBeforeUnload = (event: BeforeUnloadEvent) => {
    if (hasUnsavedChanges.value) {
        event.preventDefault();
        // 尽力而为：写入是异步的，真正可靠的保护是输入后 2 秒的自动保存
        void flushPendingChanges();
    }
};

onMounted(() => {
    updateStatistics()
    window.addEventListener('beforeunload', handleBeforeUnload);
    window.addEventListener('keydown', handleKeyDown);
})

onUnmounted(() => {
    unregisterFlushHandler();
    unregisterRevealHandler();
    // 离开页面前尽量把内容落盘；saveCurrentFile 会同步捕获当前 Markdown
    if (hasUnsavedChanges.value && !activeSave) {
        void saveCurrentFile();
    }
    cancelAutoSave();
    window.removeEventListener('beforeunload', handleBeforeUnload);
    window.removeEventListener('keydown', handleKeyDown);
    editor.value?.destroy()
})
</script>

<style scoped>
.markdown-editor {
    background: #ffffff;
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
    overflow: hidden;
}



.tiptap-editor {
    line-height: 1.6;
    font-size: 16px;
    color: #2c3e50;
    padding: 40px 60px;
    overflow-y: auto;
    background: #ffffff;

    :deep(.tiptap) {
        outline: none;
        min-height: 100%;
        width: 100%;
        max-width: 900px;
        margin: 0 auto;
        padding: 20px 0;
    }

    :deep(.tiptap img) {
        max-width: 100%;
        height: auto;
        border-radius: 4px;
    }

    :deep(.tiptap p) {
        margin-bottom: 16px;
        line-height: 1.8;
    }

    :deep(.tiptap h1) {
        font-size: 2em;
        font-weight: 600;
        margin-top: 32px;
        margin-bottom: 16px;
        line-height: 1.3;
        color: #1a1a1a;
    }

    :deep(.tiptap h2) {
        font-size: 1.5em;
        font-weight: 600;
        margin-top: 24px;
        margin-bottom: 12px;
        line-height: 1.4;
        color: #1a1a1a;
    }

    :deep(.tiptap h3) {
        font-size: 1.25em;
        font-weight: 600;
        margin-top: 20px;
        margin-bottom: 10px;
        line-height: 1.4;
        color: #1a1a1a;
    }
}
</style>
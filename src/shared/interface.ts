export interface IEditingInfo {
    wordCount: number;
    charCount: number;
    cursorLine: number;
    cursorCol: number;
}
export type SidebarType = 'file' | 'toc'

/** 当前笔记的大纲条目，由编辑器在文档变化时重建 */
export interface IOutlineItem {
    id: string;
    level: number; // 1-6
    text: string;
    pos: number;   // 标题节点在 ProseMirror 文档中的位置
}
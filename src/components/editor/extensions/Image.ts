import { Node, mergeAttributes } from '@tiptap/core';

export interface ImageOptions {
  inline: boolean;
  allowBase64: boolean;
  HTMLAttributes: Record<string, unknown>;
  /**
   * 把 Markdown 里的图片地址转换成 WebView 能加载的地址。
   * 磁盘上的相对路径不能直接给 <img src>，需要先转成绝对路径再走 Tauri 的 asset 协议。
   */
  resolveSrc: (src: string) => string;
}

declare module '@tiptap/core' {
  interface Commands<ReturnType> {
    image: {
      setImage: (options: { src: string; alt?: string; title?: string }) => ReturnType;
    };
  }
}

/**
 * 最小图片节点：同时支持 Markdown 的 `![](path)` 与 HTML 的 <img>。
 *
 * @tiptap/markdown 对没有 renderMarkdown 的节点会静默输出空字符串，
 * 所以这里必须实现 parseMarkdown / renderMarkdown，否则保存会丢图。
 */
export const Image = Node.create<ImageOptions>({
  name: 'image',
  inline: true,
  group: 'inline',
  atom: true,
  draggable: true,

  addOptions() {
    return {
      inline: true,
      allowBase64: false,
      HTMLAttributes: {},
      resolveSrc: (src: string) => src,
    };
  },

  addAttributes() {
    return {
      src: { default: null },
      alt: { default: null },
      title: { default: null },
    };
  },

  parseHTML() {
    return [
      {
        tag: this.options.allowBase64 ? 'img[src]' : 'img[src]:not([src^="data:"])',
      },
    ];
  },

  renderHTML({ HTMLAttributes }) {
    const src = (HTMLAttributes.src as string | null) ?? '';
    const displaySrc = src ? this.options.resolveSrc(src) : '';

    return [
      'img',
      mergeAttributes(this.options.HTMLAttributes, HTMLAttributes, {
        src: displaySrc,
        alt: HTMLAttributes.alt ?? '',
      }),
    ];
  },

  addCommands() {
    return {
      setImage:
        options =>
        ({ commands }) =>
          commands.insertContent({ type: this.name, attrs: options }),
    };
  },

  markdownTokenName: 'image',

  parseMarkdown: (token, helpers) => {
    return helpers.createNode('image', {
      src: token.href,
      alt: token.text || null,
      title: token.title || null,
    });
  },

  renderMarkdown: node => {
    const src = (node.attrs?.src as string | null) ?? '';
    if (!src) return '';

    const alt = String(node.attrs?.alt ?? '').replace(/([\\[\]])/g, '\\$1');
    const title = node.attrs?.title
      ? ` "${String(node.attrs.title).replace(/"/g, '\\"')}"`
      : '';

    return `![${alt}](${src}${title})`;
  },
});

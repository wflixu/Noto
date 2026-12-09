/** 图片资源路径工具：统一用 / 分隔，兼容 macOS 与 Windows。 */

const normalize = (path: string) => path.replace(/\\/g, '/');
const HAS_PROTOCOL = /^[a-z][a-z0-9+.-]*:/i;

const MIME_EXTENSIONS: Record<string, string> = {
  'image/png': 'png',
  'image/jpeg': 'jpg',
  'image/jpg': 'jpg',
  'image/gif': 'gif',
  'image/webp': 'webp',
  'image/svg+xml': 'svg',
  'image/bmp': 'bmp',
  'image/tiff': 'tiff',
  'image/avif': 'avif',
};

export function imageExtensionFromMime(mime: string): string {
  return MIME_EXTENSIONS[mime.toLowerCase()] ?? 'png';
}

export function createImageFileName(mime: string): string {
  const ext = imageExtensionFromMime(mime);
  const stamp = new Date().toISOString().replace(/[-:T.Z]/g, '').slice(0, 14);
  const random = Math.random().toString(36).slice(2, 8);
  return `image-${stamp}-${random}.${ext}`;
}

/**
 * 生成写进 Markdown 的相对路径：从笔记所在目录指向 Vault 里的 assets 图片。
 * 例如 Notes/a.md + <vault>/assets/images/x.png -> ../assets/images/x.png
 */
export function toRelativeImageSrc(notePath: string, imagePath: string): string {
  const noteParts = normalize(notePath).split('/').slice(0, -1);
  const imageParts = normalize(imagePath).split('/');

  let common = 0;
  while (
    common < noteParts.length &&
    common < imageParts.length &&
    noteParts[common] === imageParts[common]
  ) {
    common += 1;
  }

  const up = noteParts.length - common;
  return `${'../'.repeat(up)}${imageParts.slice(common).join('/')}`;
}

/**
 * 把 Markdown 里的相对路径还原成绝对路径，供 asset 协议加载。
 * 已经是绝对路径或带协议的地址原样返回。
 */
export function resolveImageAbsPath(notePath: string, src: string): string {
  const normalized = normalize(src);
  if (HAS_PROTOCOL.test(normalized) || normalized.startsWith('/')) {
    return normalized;
  }

  const parts = normalize(notePath).split('/').slice(0, -1);
  for (const segment of normalized.split('/')) {
    if (!segment || segment === '.') continue;
    if (segment === '..') {
      parts.pop();
    } else {
      parts.push(segment);
    }
  }
  return parts.join('/');
}

/**
 * 编辑器与外部操作（切换 Vault、重命名文件等）之间的保存桥。
 *
 * 外部操作在改变当前文件之前，必须先调用 `flushPendingChanges()`，
 * 确保编辑器里未保存的内容写到它自己的文件，而不是写到新选中的文件。
 */
type FlushHandler = () => Promise<boolean>;

let handler: FlushHandler | null = null;

/** 编辑器挂载时注册，返回注销函数。 */
export function registerFlushHandler(fn: FlushHandler): () => void {
  handler = fn;
  return () => {
    if (handler === fn) {
      handler = null;
    }
  };
}

/**
 * 立即把编辑器的未保存内容写回文件。
 *
 * @returns true 表示内容已安全落盘（或本来就没有未保存内容）；
 *          false 表示保存失败，调用方应中止后续的文件切换/重命名。
 */
export async function flushPendingChanges(): Promise<boolean> {
  if (!handler) {
    return true;
  }
  return handler();
}

type RevealHandler = (pos: number) => void;

let revealHandler: RevealHandler | null = null;

/** 编辑器挂载时注册，用于大纲点击跳转。返回注销函数。 */
export function registerRevealHandler(fn: RevealHandler): () => void {
  revealHandler = fn;
  return () => {
    if (revealHandler === fn) {
      revealHandler = null;
    }
  };
}

/** 把光标移到指定文档位置并滚动过去；编辑器未挂载时返回 false。 */
export function revealPosition(pos: number): boolean {
  if (!revealHandler) {
    return false;
  }
  revealHandler(pos);
  return true;
}

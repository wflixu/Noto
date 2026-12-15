//! 监视打开的目录：其他程序在目录中新建、删除、重命名或改写文件时，系统发出通知（macOS 为
//! FSEvents，Linux 为 inotify，Windows 为 ReadDirectoryChangesW，均经由 `notify` crate 接入）。
//!
//! 文件树、⌘P 的文件表和已打开的文档据此按路径各自更新，不必重新遍历整个目录。收集在 `notify`
//! 自己的线程上进行，第一条变化到达时唤醒界面线程一次，界面线程稍后用 [`Watcher::take`] 一次取走
//! 全部变化，因此密集改动只处理一次。
//!
//! Windows 上 WSL 发行版中的目录由发行版内的程序监视（`distro`）：经文件共享的通知不一定送达。

mod distro;

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use notify::event::EventKind;
use notify::{RecommendedWatcher, RecursiveMode, Watcher as _};

/// 一批变化最多记录的路径数（个）。
///
/// 超过该数量时不再逐个记录，改为重新扫描整个目录（切换分支、`npm install` 等一次改动成千上万个
/// 文件的情况）。该值取自调参。
const MAX_PATHS: usize = 4096;

/// 一批累积的文件系统变化。
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Changes {
    /// 发生变化的路径（绝对路径），对应的文件可能已被删除。
    pub paths: Vec<PathBuf>,
    /// 是否需要重新扫描整个目录：系统报告通知丢失、监视出错，或变化的路径超过 `MAX_PATHS` 个。
    ///
    /// 为 `true` 时 `paths` 不完整（此后的路径不再记录），调用方应当整个重新扫描，不依赖 `paths`。
    pub rescan: bool,
}

impl Changes {
    /// 是否没有任何变化：没有路径，也不需要重新扫描。
    pub fn is_empty(&self) -> bool {
        self.paths.is_empty() && !self.rescan
    }
}

#[derive(Default)]
struct Pending {
    paths: HashSet<PathBuf>,
    rescan: bool,
    /// 是否超出了系统允许的监视数量且尚未告知用户。
    limit: bool,
    /// 收集到第一条变化后是否已唤醒过界面线程；在 [`Watcher::take`] 取走之前不再重复唤醒。
    woken: bool,
}

impl Pending {
    /// 记录发生变化的路径 `paths`（`base` 是打开的目录）。
    fn add_paths(&mut self, base: &Path, paths: impl IntoIterator<Item = PathBuf>) {
        for path in paths {
            if !self.rescan && !hidden(base, &path) {
                self.paths.insert(path);
            }
        }
        if self.paths.len() > MAX_PATHS {
            self.paths.clear();
            self.rescan = true;
        }
    }

    /// 是否该唤醒界面线程：有内容且这一批还没有唤醒过；返回 `true` 时记为已唤醒。
    fn wake_due(&mut self) -> bool {
        let due = !self.woken && (self.rescan || self.limit || !self.paths.is_empty());
        self.woken |= due;
        due
    }
}

/// 实际执行监视的部分，释放时停止监视。
enum Inner {
    /// 本机的系统监视器。
    #[allow(dead_code)]
    System(RecommendedWatcher),
    /// WSL 发行版内的监视程序。
    Distro(distro::Helper),
}

/// 目录监视器：后台线程累积变化，界面线程一次取走。
///
/// 释放（drop）`Watcher` 即停止监视。
pub struct Watcher {
    root: PathBuf,
    pending: Arc<Mutex<Pending>>,
    inner: Inner,
}

/// 链接 `link` 指向的目录 `real` 是否大到不能整棵监视：它包含链接自己（指向上级目录），或
/// 包含主目录 `home`。这样的链接只监视它的这一层。
///
/// 整棵监视在有的系统上要给每个子目录登记一次：指向上级目录、主目录或根目录的链接会把整棵
/// 树都登记上，占满系统的监视名额。
fn is_wide(link: &Path, real: &Path, home: Option<&Path>) -> bool {
    link.starts_with(real) || home.is_some_and(|home| home.starts_with(real))
}

impl Watcher {
    /// 开始递归监视 `root` 及其所有子目录。
    ///
    /// 有变化时在后台线程上调用 `wake`，同一批变化只调用一次。`root` 位于 WSL 发行版中时优先使用
    /// 发行版内的监视程序；程序不存在或无法启动时使用系统监视器，[`Watcher::reliable`] 为假。
    ///
    /// # Errors
    ///
    /// 系统无法创建监视器或无法监视该目录时返回 `notify::Error`。
    pub fn start(root: &Path, wake: impl Fn() + Send + Sync + 'static) -> notify::Result<Watcher> {
        let wake = Arc::new(wake);
        if let Some(place) = crate::wsl::locate_here(root)
            && let Some(helper) = crate::wsl::watch_helper()
        {
            let command = crate::wsl::watch_command(&place, &helper);
            let notify = Arc::clone(&wake);
            let to_local = move |path: &str| place.windows_path(path);
            if let Ok(watcher) = Watcher::in_distro(root, command, to_local, move || notify()) {
                return Ok(watcher);
            }
        }
        let pending = Arc::new(Mutex::new(Pending::default()));
        let shared = Arc::clone(&pending);
        let base = root.to_path_buf();
        // `root` 是符号链接时，有的系统按它指向的真实路径报告变化：换回链接下的路径，文件树
        // 中的各行都在链接下面。
        let real = noto_config::files::canonicalize(root).ok();
        let real = real.filter(|real| real != root);
        // 监视真实路径：不跟随链接时，监视链接本身收不到它指向的目录中的变化。
        let watched = real.clone().unwrap_or_else(|| root.to_path_buf());
        let home = crate::wsl::home_dir(root);
        let home = home.and_then(|home| noto_config::files::canonicalize(home).ok());
        let wide = (real.as_deref()).is_some_and(|real| is_wide(root, real, home.as_deref()));
        let mode = match wide {
            true => RecursiveMode::NonRecursive,
            false => RecursiveMode::Recursive,
        };

        // 不跟随符号链接：文件树不展开链接到的目录，监视它们只会多占监视名额；链接指向上级
        // 目录时还会把整个上级目录树都监视上。
        let config = notify::Config::default().with_follow_symlinks(false);
        let mut inner = RecommendedWatcher::new(
            move |event: notify::Result<notify::Event>| {
                let mut pending = shared.lock().unwrap_or_else(PoisonError::into_inner);
                match event {
                    Ok(event) if event.need_rescan() => pending.rescan = true,
                    // 打开、读取文件不算变化。
                    Ok(event) if matches!(event.kind, EventKind::Access(_)) => return,
                    Ok(event) => {
                        let below = |path: PathBuf| match &real {
                            Some(real) => match path.strip_prefix(real) {
                                Ok(rest) if !path.starts_with(&base) => base.join(rest),
                                _ => path,
                            },
                            None => path,
                        };
                        pending.add_paths(&base, event.paths.into_iter().map(below));
                    }
                    Err(_) => pending.rescan = true,
                }
                if pending.wake_due() {
                    drop(pending);
                    wake();
                }
            },
            config,
        )?;
        inner.watch(&watched, mode)?;
        Ok(Watcher {
            root: root.to_path_buf(),
            pending,
            inner: Inner::System(inner),
        })
    }

    /// 由 `command` 启动的监视程序监视 `root`；报告的路径经 `to_local` 转换为本机路径。
    fn in_distro(
        root: &Path,
        command: std::process::Command,
        to_local: impl Fn(&str) -> PathBuf + Send + 'static,
        wake: impl Fn() + Send + 'static,
    ) -> std::io::Result<Watcher> {
        let pending = Arc::new(Mutex::new(Pending::default()));
        let shared = Arc::clone(&pending);
        let base = root.to_path_buf();
        let record = move |report| {
            if distro::apply(&shared, &base, report) {
                wake();
            }
        };
        Ok(Watcher {
            root: root.to_path_buf(),
            pending,
            inner: Inner::Distro(distro::Helper::spawn(command, to_local, record)?),
        })
    }

    /// 变化通知是否可靠：为假时调用方应在窗口获得焦点时自行重新检查。
    ///
    /// 经文件共享监视 WSL 发行版中的目录时通知不一定送达；发行版内的监视程序开始监视之前和退出之后
    /// 都没有通知。
    pub fn reliable(&self) -> bool {
        match &self.inner {
            Inner::System(_) => crate::wsl::locate_here(&self.root).is_none(),
            Inner::Distro(helper) => helper.live(),
        }
    }

    /// 发行版内的监视程序是否监视过后退出了（如发行版被关闭）：发行版恢复后可以重新启动监视。
    pub fn exited(&self) -> bool {
        matches!(&self.inner, Inner::Distro(helper) if helper.exited())
    }

    /// 是否刚超出系统允许的监视数量；同一次只返回一次 `true`。
    pub fn take_limit(&self) -> bool {
        let mut pending = self.pending.lock().unwrap_or_else(PoisonError::into_inner);
        std::mem::take(&mut pending.limit)
    }

    /// 返回被监视的根目录。
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// 取走并清空累积的变化，其中的 `paths` 已排序。
    pub fn take(&self) -> Changes {
        let mut pending = self.pending.lock().unwrap_or_else(PoisonError::into_inner);
        let mut paths: Vec<PathBuf> = pending.paths.drain().collect();
        paths.sort();
        let rescan = std::mem::take(&mut pending.rescan);
        pending.woken = false;
        Changes {
            paths,
            rescan,
        }
    }
}

/// `path` 是否位于文件树、⌘P 和全局搜索都排除的条目中（如 `.git`，见
/// [`noto_search::rules_for`]）。
///
/// 版本库操作会在这些目录中一次改动大量文件，因此在收集阶段直接丢弃。
fn hidden(root: &Path, path: &Path) -> bool {
    path.starts_with(root) && noto_search::rules_for(path).1.excludes_any(root, path)
}

#[cfg(test)]
mod tests;

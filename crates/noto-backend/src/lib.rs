//! 文件系统的访问入口。
//!
//! 文件操作在 [`fs`] 中，上层代码经它访问文件，不直接调用 `std::fs`。

pub mod fs;
pub mod host_path;
pub mod local;
mod path;
#[cfg(any(test, feature = "test-support"))]
pub mod testing;

pub use path::{names_host, native_lossy, relative_lossy};

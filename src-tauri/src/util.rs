use std::io;

#[derive(thiserror::Error, Debug)]
pub enum AppError {
    #[error("unknown error")]
    Unknown,
    #[error("unknown world")]
    UnknownWorld,
    #[error("io error occurred")]
    IO(#[from] io::Error),
    #[error("the provided path does not belong to the world")]
    UnrelatedPath,
}

// 手动实现 Serialize，因为 thiserror 不自动提供
impl serde::Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::ser::Serializer,
    {
        // 将错误序列化为字符串
        serializer.serialize_str(&self.to_string())
    }
}

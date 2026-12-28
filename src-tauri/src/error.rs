//! 统一错误类型模块：将后端各类错误转换为前端可读且结构稳定的错误信息。

use serde::Serialize;
use thiserror::Error;

/// 应用级统一错误枚举
#[derive(Debug, Error)]
pub enum AppError {
    /// 参数校验失败或业务规则不满足
    #[error("参数错误: {0}")]
    Validation(String),

    /// 未找到目标资源（如项目、版本、模型配置等）
    #[error("未找到目标资源: {0}")]
    NotFound(String),

    /// Sculta 建模脚本执行或导出错误
    #[error("建模引擎错误: {0}")]
    Sculta(String),

    /// 建模脚本执行超时或被用户主动取消
    #[error("建模任务已取消或超时: {0}")]
    CancelledOrTimeout(String),

    /// LLM 接口请求或响应解析错误
    #[error("LLM 接口错误: {0}")]
    Llm(String),

    /// SQLite 数据库读写错误
    #[error("数据库错误: {0}")]
    Database(#[from] rusqlite::Error),

    /// 系统钥匙串访问错误
    #[error("密钥存储错误: {0}")]
    Keyring(String),

    /// 文件 IO 错误
    #[error("文件读写错误: {0}")]
    Io(#[from] std::io::Error),

    /// JSON 序列化/反序列化错误
    #[error("JSON 处理错误: {0}")]
    Json(#[from] serde_json::Error),

    /// 其他内部错误
    #[error("内部错误: {0}")]
    Internal(String),
}

// 为 Tauri Command 返回值实现 Serialize，直接以字符串消息传递给前端
impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

/// 后端统一 Result 别名
pub type AppResult<T> = Result<T, AppError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_serializes_to_readable_chinese_message() {
        let err = AppError::Validation("项目名称不能为空".to_string());
        let json = serde_json::to_string(&err).expect("序列化应成功");
        assert!(json.contains("参数错误: 项目名称不能为空"));
    }

    #[test]
    fn not_found_display_matches_expected() {
        let err = AppError::NotFound("project-123".to_string());
        assert_eq!(err.to_string(), "未找到目标资源: project-123");
    }
}

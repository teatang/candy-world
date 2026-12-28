//! 系统安全钥匙串封装：使用 `keyring` crate 将 LLM API Key 存储到
//! macOS Keychain / Windows Credential Manager / Linux Secret Service 中，
//! 避免密钥以明文形式出现在 SQLite、配置文件或日志里。

use crate::error::{AppError, AppResult};

/// 钥匙串服务名称前缀
const KEYRING_SERVICE: &str = "io.candyworld.studio.llm";

/// 根据配置 ID 构造钥匙串账户键名
fn account_key(provider_id: &str) -> String {
    format!("provider:{provider_id}")
}

/// 将 API Key 保存到操作系统安全钥匙串
pub fn set_api_key(provider_id: &str, api_key: &str) -> AppResult<()> {
    let entry = keyring::Entry::new(KEYRING_SERVICE, &account_key(provider_id))
        .map_err(|e| AppError::Keyring(format!("初始化钥匙串条目失败: {e}")))?;
    entry
        .set_password(api_key)
        .map_err(|e| AppError::Keyring(format!("写入系统钥匙串失败: {e}")))
}

/// 从操作系统安全钥匙串读取 API Key（不存在则返回 Ok(None)）
pub fn get_api_key(provider_id: &str) -> AppResult<Option<String>> {
    let entry = keyring::Entry::new(KEYRING_SERVICE, &account_key(provider_id))
        .map_err(|e| AppError::Keyring(format!("初始化钥匙串条目失败: {e}")))?;
    match entry.get_password() {
        Ok(secret) if !secret.is_empty() => Ok(Some(secret)),
        Ok(_) => Ok(None),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(AppError::Keyring(format!("读取系统钥匙串失败: {e}"))),
    }
}

/// 删除操作系统安全钥匙串中的 API Key（不存在时视为成功）
pub fn delete_api_key(provider_id: &str) -> AppResult<()> {
    let entry = keyring::Entry::new(KEYRING_SERVICE, &account_key(provider_id))
        .map_err(|e| AppError::Keyring(format!("初始化钥匙串条目失败: {e}")))?;
    match entry.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(AppError::Keyring(format!("删除系统钥匙串条目失败: {e}"))),
    }
}

/// 检查指定配置是否已保存非空 API Key
pub fn has_api_key(provider_id: &str) -> bool {
    get_api_key(provider_id).ok().flatten().is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn account_key_has_stable_prefix() {
        assert_eq!(account_key("abc-123"), "provider:abc-123");
    }
}

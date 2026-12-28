//! SQLite 本地持久化层：管理项目、对话记录、模型版本快照、LLM 平台配置（含本地存储的 API Key）与全局 Agent 设置。
//! 为避免 macOS 未签名/开发构建频繁弹出系统钥匙串授权提示，API Key 直接存储在应用数据目录的 SQLite 中，
//! 且在查询配置列表时不返回明文 Key，仅返回 `has_api_key` 布尔标记。

use crate::error::{AppError, AppResult};
use crate::models::{
    AgentSettings, AgentStepRecord, ChatMessage, LlmProtocol, LlmProviderConfig, MessageRole,
    ModelMetrics, ModelVersion, Project,
};
use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;
use std::sync::Mutex;
use uuid::Uuid;

/// 线程安全的 SQLite 数据库句柄
pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    /// 打开或创建本地 SQLite 数据库并执行建表初始化
    pub fn open(path: &Path) -> AppResult<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path)?;
        conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL;")?;
        let db = Self {
            conn: Mutex::new(conn),
        };
        db.init_schema()?;
        Ok(db)
    }

    /// 创建内存数据库（专供单元测试使用）
    #[cfg(test)]
    pub fn open_in_memory() -> AppResult<Self> {
        let conn = Connection::open_in_memory()?;
        conn.execute_batch("PRAGMA foreign_keys = ON;")?;
        let db = Self {
            conn: Mutex::new(conn),
        };
        db.init_schema()?;
        Ok(db)
    }

    /// 初始化数据库表结构与索引
    fn init_schema(&self) -> AppResult<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| AppError::Internal("数据库锁异常".to_string()))?;
        conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS projects (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                description TEXT NOT NULL DEFAULT '',
                current_code TEXT NOT NULL DEFAULT '',
                active_version_id TEXT,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS messages (
                id TEXT PRIMARY KEY,
                project_id TEXT NOT NULL,
                role TEXT NOT NULL,
                content TEXT NOT NULL,
                version_id TEXT,
                steps_json TEXT NOT NULL DEFAULT '[]',
                created_at TEXT NOT NULL,
                FOREIGN KEY(project_id) REFERENCES projects(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS versions (
                id TEXT PRIMARY KEY,
                project_id TEXT NOT NULL,
                version_number INTEGER NOT NULL,
                summary TEXT NOT NULL,
                code TEXT NOT NULL,
                metrics_json TEXT NOT NULL,
                glb_rel_path TEXT NOT NULL,
                created_at TEXT NOT NULL,
                FOREIGN KEY(project_id) REFERENCES projects(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS llm_providers (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                protocol TEXT NOT NULL,
                base_url TEXT NOT NULL,
                model TEXT NOT NULL,
                temperature REAL NOT NULL DEFAULT 0.2,
                max_tokens INTEGER NOT NULL DEFAULT 4096,
                supports_vision INTEGER NOT NULL DEFAULT 0,
                is_default INTEGER NOT NULL DEFAULT 0,
                api_key TEXT NOT NULL DEFAULT '',
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS app_settings (
                key TEXT PRIMARY KEY,
                value_json TEXT NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_messages_project ON messages(project_id, created_at);
            CREATE INDEX IF NOT EXISTS idx_versions_project ON versions(project_id, version_number DESC);
            "#,
        )?;
        // 兼容升级旧版数据库：若 llm_providers 尚无 api_key 列，则安全补齐
        Self::ensure_llm_api_key_column(&conn)?;
        Ok(())
    }

    /// 检查并迁移旧版 llm_providers 表，确保存在 api_key 列
    fn ensure_llm_api_key_column(conn: &Connection) -> AppResult<()> {
        let mut stmt = conn.prepare("PRAGMA table_info(llm_providers)")?;
        let has_col = stmt
            .query_map([], |row| row.get::<_, String>(1))?
            .filter_map(Result::ok)
            .any(|name| name == "api_key");
        if !has_col {
            conn.execute(
                "ALTER TABLE llm_providers ADD COLUMN api_key TEXT NOT NULL DEFAULT ''",
                [],
            )?;
        }
        Ok(())
    }

    // ====================== 项目 CRUD ======================

    /// 创建新项目
    pub fn create_project(
        &self,
        name: &str,
        description: &str,
        initial_code: &str,
    ) -> AppResult<Project> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err(AppError::Validation("项目名称不能为空".to_string()));
        }
        let now = Utc::now().to_rfc3339();
        let project = Project {
            id: Uuid::new_v4().to_string(),
            name: trimmed.to_string(),
            description: description.trim().to_string(),
            current_code: initial_code.to_string(),
            active_version_id: None,
            created_at: now.clone(),
            updated_at: now,
        };
        let conn = self
            .conn
            .lock()
            .map_err(|_| AppError::Internal("数据库锁异常".to_string()))?;
        conn.execute(
            "INSERT INTO projects (id, name, description, current_code, active_version_id, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                project.id,
                project.name,
                project.description,
                project.current_code,
                project.active_version_id,
                project.created_at,
                project.updated_at
            ],
        )?;
        Ok(project)
    }

    /// 列出全部项目（按更新时间倒序）
    pub fn list_projects(&self) -> AppResult<Vec<Project>> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| AppError::Internal("数据库锁异常".to_string()))?;
        let mut stmt = conn.prepare(
            "SELECT id, name, description, current_code, active_version_id, created_at, updated_at
             FROM projects ORDER BY updated_at DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(Project {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                current_code: row.get(3)?,
                active_version_id: row.get(4)?,
                created_at: row.get(5)?,
                updated_at: row.get(6)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// 按 ID 获取项目
    pub fn get_project(&self, project_id: &str) -> AppResult<Project> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| AppError::Internal("数据库锁异常".to_string()))?;
        conn.query_row(
            "SELECT id, name, description, current_code, active_version_id, created_at, updated_at
             FROM projects WHERE id = ?1",
            params![project_id],
            |row| {
                Ok(Project {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    description: row.get(2)?,
                    current_code: row.get(3)?,
                    active_version_id: row.get(4)?,
                    created_at: row.get(5)?,
                    updated_at: row.get(6)?,
                })
            },
        )
        .optional()?
        .ok_or_else(|| AppError::NotFound(format!("项目 {project_id}")))
    }

    /// 更新项目名称与简介
    pub fn update_project_meta(
        &self,
        project_id: &str,
        name: &str,
        description: &str,
    ) -> AppResult<Project> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err(AppError::Validation("项目名称不能为空".to_string()));
        }
        let now = Utc::now().to_rfc3339();
        let conn = self
            .conn
            .lock()
            .map_err(|_| AppError::Internal("数据库锁异常".to_string()))?;
        let changed = conn.execute(
            "UPDATE projects SET name = ?1, description = ?2, updated_at = ?3 WHERE id = ?4",
            params![trimmed, description.trim(), now, project_id],
        )?;
        if changed == 0 {
            return Err(AppError::NotFound(format!("项目 {project_id}")));
        }
        drop(conn);
        self.get_project(project_id)
    }

    /// 更新项目当前代码与激活版本
    pub fn update_project_state(
        &self,
        project_id: &str,
        current_code: &str,
        active_version_id: Option<&str>,
    ) -> AppResult<()> {
        let now = Utc::now().to_rfc3339();
        let conn = self
            .conn
            .lock()
            .map_err(|_| AppError::Internal("数据库锁异常".to_string()))?;
        let changed = conn.execute(
            "UPDATE projects SET current_code = ?1, active_version_id = ?2, updated_at = ?3 WHERE id = ?4",
            params![current_code, active_version_id, now, project_id],
        )?;
        if changed == 0 {
            return Err(AppError::NotFound(format!("项目 {project_id}")));
        }
        Ok(())
    }

    /// 删除项目（级联删除其对话记录与版本记录），并返回待清理的 GLB 相对路径列表
    pub fn delete_project(&self, project_id: &str) -> AppResult<Vec<String>> {
        let versions = self.list_versions(project_id)?;
        let paths = versions.into_iter().map(|v| v.glb_rel_path).collect();
        let conn = self
            .conn
            .lock()
            .map_err(|_| AppError::Internal("数据库锁异常".to_string()))?;
        let changed = conn.execute("DELETE FROM projects WHERE id = ?1", params![project_id])?;
        if changed == 0 {
            return Err(AppError::NotFound(format!("项目 {project_id}")));
        }
        Ok(paths)
    }

    // ====================== 对话消息 ======================

    /// 添加对话消息
    pub fn add_message(
        &self,
        project_id: &str,
        role: MessageRole,
        content: &str,
        version_id: Option<&str>,
        steps: &[AgentStepRecord],
    ) -> AppResult<ChatMessage> {
        let role_str = match role {
            MessageRole::User => "user",
            MessageRole::Assistant => "assistant",
            MessageRole::System => "system",
        };
        let steps_json = serde_json::to_string(steps)?;
        let now = Utc::now().to_rfc3339();
        let msg = ChatMessage {
            id: Uuid::new_v4().to_string(),
            project_id: project_id.to_string(),
            role,
            content: content.to_string(),
            version_id: version_id.map(str::to_string),
            steps: steps.to_vec(),
            created_at: now.clone(),
        };
        let conn = self
            .conn
            .lock()
            .map_err(|_| AppError::Internal("数据库锁异常".to_string()))?;
        conn.execute(
            "INSERT INTO messages (id, project_id, role, content, version_id, steps_json, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                msg.id,
                msg.project_id,
                role_str,
                msg.content,
                msg.version_id,
                steps_json,
                msg.created_at
            ],
        )?;
        Ok(msg)
    }

    /// 获取项目全部对话消息（按时间正序）
    pub fn list_messages(&self, project_id: &str) -> AppResult<Vec<ChatMessage>> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| AppError::Internal("数据库锁异常".to_string()))?;
        let mut stmt = conn.prepare(
            "SELECT id, project_id, role, content, version_id, steps_json, created_at
             FROM messages WHERE project_id = ?1 ORDER BY created_at ASC, rowid ASC",
        )?;
        let rows = stmt.query_map(params![project_id], |row| {
            let role_raw: String = row.get(2)?;
            let role = match role_raw.as_str() {
                "user" => MessageRole::User,
                "assistant" => MessageRole::Assistant,
                _ => MessageRole::System,
            };
            let steps_json: String = row.get(5)?;
            let steps: Vec<AgentStepRecord> = serde_json::from_str(&steps_json).unwrap_or_default();
            Ok(ChatMessage {
                id: row.get(0)?,
                project_id: row.get(1)?,
                role,
                content: row.get(3)?,
                version_id: row.get(4)?,
                steps,
                created_at: row.get(6)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    // ====================== 版本快照 ======================

    /// 保存新的不可变模型版本快照并更新项目当前激活版本
    pub fn create_version(
        &self,
        project_id: &str,
        summary: &str,
        code: &str,
        metrics: &ModelMetrics,
        glb_rel_path: &str,
    ) -> AppResult<ModelVersion> {
        let metrics_json = serde_json::to_string(metrics)?;
        let now = Utc::now().to_rfc3339();
        let conn = self
            .conn
            .lock()
            .map_err(|_| AppError::Internal("数据库锁异常".to_string()))?;
        let next_num: i64 = conn.query_row(
            "SELECT COALESCE(MAX(version_number), 0) + 1 FROM versions WHERE project_id = ?1",
            params![project_id],
            |row| row.get(0),
        )?;
        let version = ModelVersion {
            id: Uuid::new_v4().to_string(),
            project_id: project_id.to_string(),
            version_number: next_num,
            summary: summary.trim().to_string(),
            code: code.to_string(),
            metrics: metrics.clone(),
            glb_rel_path: glb_rel_path.to_string(),
            created_at: now.clone(),
        };
        conn.execute(
            "INSERT INTO versions (id, project_id, version_number, summary, code, metrics_json, glb_rel_path, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                version.id,
                version.project_id,
                version.version_number,
                version.summary,
                version.code,
                metrics_json,
                version.glb_rel_path,
                version.created_at
            ],
        )?;
        conn.execute(
            "UPDATE projects SET current_code = ?1, active_version_id = ?2, updated_at = ?3 WHERE id = ?4",
            params![code, version.id, now, project_id],
        )?;
        Ok(version)
    }

    /// 列出项目全部版本快照（按版本号倒序）
    pub fn list_versions(&self, project_id: &str) -> AppResult<Vec<ModelVersion>> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| AppError::Internal("数据库锁异常".to_string()))?;
        let mut stmt = conn.prepare(
            "SELECT id, project_id, version_number, summary, code, metrics_json, glb_rel_path, created_at
             FROM versions WHERE project_id = ?1 ORDER BY version_number DESC",
        )?;
        let rows = stmt.query_map(params![project_id], |row| {
            let metrics_json: String = row.get(5)?;
            let metrics: ModelMetrics = serde_json::from_str(&metrics_json).map_err(|e| {
                rusqlite::Error::FromSqlConversionFailure(
                    5,
                    rusqlite::types::Type::Text,
                    Box::new(e),
                )
            })?;
            Ok(ModelVersion {
                id: row.get(0)?,
                project_id: row.get(1)?,
                version_number: row.get(2)?,
                summary: row.get(3)?,
                code: row.get(4)?,
                metrics,
                glb_rel_path: row.get(6)?,
                created_at: row.get(7)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// 获取单个版本快照
    pub fn get_version(&self, version_id: &str) -> AppResult<ModelVersion> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| AppError::Internal("数据库锁异常".to_string()))?;
        conn.query_row(
            "SELECT id, project_id, version_number, summary, code, metrics_json, glb_rel_path, created_at
             FROM versions WHERE id = ?1",
            params![version_id],
            |row| {
                let metrics_json: String = row.get(5)?;
                let metrics: ModelMetrics = serde_json::from_str(&metrics_json).map_err(|e| {
                    rusqlite::Error::FromSqlConversionFailure(
                        5,
                        rusqlite::types::Type::Text,
                        Box::new(e),
                    )
                })?;
                Ok(ModelVersion {
                    id: row.get(0)?,
                    project_id: row.get(1)?,
                    version_number: row.get(2)?,
                    summary: row.get(3)?,
                    code: row.get(4)?,
                    metrics,
                    glb_rel_path: row.get(6)?,
                    created_at: row.get(7)?,
                })
            },
        )
        .optional()?
        .ok_or_else(|| AppError::NotFound(format!("版本 {version_id}")))
    }

    /// 删除指定版本快照并返回其 GLB 相对路径
    pub fn delete_version(&self, version_id: &str) -> AppResult<(String, String)> {
        let version = self.get_version(version_id)?;
        let conn = self
            .conn
            .lock()
            .map_err(|_| AppError::Internal("数据库锁异常".to_string()))?;
        conn.execute("DELETE FROM versions WHERE id = ?1", params![version_id])?;
        Ok((version.project_id, version.glb_rel_path))
    }

    // ====================== LLM 平台配置 ======================

    /// 保存或更新 LLM 平台配置元数据
    #[allow(clippy::too_many_arguments)]
    pub fn upsert_llm_provider(
        &self,
        id: Option<&str>,
        name: &str,
        protocol: &LlmProtocol,
        base_url: &str,
        model: &str,
        temperature: f32,
        max_tokens: u32,
        supports_vision: bool,
        is_default: bool,
    ) -> AppResult<LlmProviderConfig> {
        let name = name.trim();
        let base_url = base_url.trim().trim_end_matches('/');
        let model = model.trim();
        if name.is_empty() {
            return Err(AppError::Validation("配置名称不能为空".to_string()));
        }
        if base_url.is_empty() {
            return Err(AppError::Validation("Base URL 不能为空".to_string()));
        }
        if model.is_empty() {
            return Err(AppError::Validation("模型名称不能为空".to_string()));
        }
        let protocol_str = protocol_to_str(protocol);
        let now = Utc::now().to_rfc3339();
        let conn = self
            .conn
            .lock()
            .map_err(|_| AppError::Internal("数据库锁异常".to_string()))?;

        // 如果设置为默认，先清空其他配置的默认标记
        if is_default {
            conn.execute("UPDATE llm_providers SET is_default = 0", [])?;
        }

        let provider_id = match id {
            Some(existing_id) if !existing_id.trim().is_empty() => {
                let changed = conn.execute(
                    "UPDATE llm_providers
                     SET name=?1, protocol=?2, base_url=?3, model=?4, temperature=?5, max_tokens=?6,
                         supports_vision=?7, is_default=?8, updated_at=?9
                     WHERE id=?10",
                    params![
                        name,
                        protocol_str,
                        base_url,
                        model,
                        temperature,
                        max_tokens as i64,
                        supports_vision as i32,
                        is_default as i32,
                        now,
                        existing_id
                    ],
                )?;
                if changed == 0 {
                    return Err(AppError::NotFound(format!("LLM 配置 {existing_id}")));
                }
                existing_id.to_string()
            }
            _ => {
                let new_id = Uuid::new_v4().to_string();
                let count: i64 =
                    conn.query_row("SELECT COUNT(*) FROM llm_providers", [], |r| r.get(0))?;
                let effective_default = is_default || count == 0;
                conn.execute(
                    "INSERT INTO llm_providers
                     (id, name, protocol, base_url, model, temperature, max_tokens, supports_vision, is_default, created_at, updated_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                    params![
                        new_id,
                        name,
                        protocol_str,
                        base_url,
                        model,
                        temperature,
                        max_tokens as i64,
                        supports_vision as i32,
                        effective_default as i32,
                        now,
                        now
                    ],
                )?;
                new_id
            }
        };
        drop(conn);
        self.get_llm_provider(&provider_id)
    }

    /// 列出全部 LLM 配置（默认项优先，其余按更新时间倒序；不返回明文 API Key）
    pub fn list_llm_providers(&self) -> AppResult<Vec<LlmProviderConfig>> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| AppError::Internal("数据库锁异常".to_string()))?;
        let mut stmt = conn.prepare(
            "SELECT id, name, protocol, base_url, model, temperature, max_tokens, supports_vision, is_default, created_at, updated_at,
                    LENGTH(TRIM(api_key)) > 0
             FROM llm_providers ORDER BY is_default DESC, updated_at DESC",
        )?;
        let rows = stmt.query_map([], map_provider_row)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// 获取单个 LLM 配置（不返回明文 API Key）
    pub fn get_llm_provider(&self, id: &str) -> AppResult<LlmProviderConfig> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| AppError::Internal("数据库锁异常".to_string()))?;
        conn.query_row(
            "SELECT id, name, protocol, base_url, model, temperature, max_tokens, supports_vision, is_default, created_at, updated_at,
                    LENGTH(TRIM(api_key)) > 0
             FROM llm_providers WHERE id = ?1",
            params![id],
            map_provider_row,
        )
        .optional()?
        .ok_or_else(|| AppError::NotFound(format!("LLM 配置 {id}")))
    }

    /// 获取默认 LLM 配置（不返回明文 API Key）
    pub fn get_default_llm_provider(&self) -> AppResult<Option<LlmProviderConfig>> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| AppError::Internal("数据库锁异常".to_string()))?;
        conn.query_row(
            "SELECT id, name, protocol, base_url, model, temperature, max_tokens, supports_vision, is_default, created_at, updated_at,
                    LENGTH(TRIM(api_key)) > 0
             FROM llm_providers ORDER BY is_default DESC, updated_at DESC LIMIT 1",
            [],
            map_provider_row,
        )
        .optional()
        .map_err(Into::into)
    }

    /// 保存或清空指定 LLM 配置的本地 API Key
    pub fn set_llm_provider_api_key(&self, id: &str, api_key: &str) -> AppResult<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| AppError::Internal("数据库锁异常".to_string()))?;
        let changed = conn.execute(
            "UPDATE llm_providers SET api_key = ?1 WHERE id = ?2",
            params![api_key.trim(), id],
        )?;
        if changed == 0 {
            return Err(AppError::NotFound(format!("LLM 配置 {id}")));
        }
        Ok(())
    }

    /// 读取指定 LLM 配置的本地 API Key（未配置或为空则返回 Ok(None)）
    pub fn get_llm_provider_api_key(&self, id: &str) -> AppResult<Option<String>> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| AppError::Internal("数据库锁异常".to_string()))?;
        let raw: Option<String> = conn
            .query_row(
                "SELECT api_key FROM llm_providers WHERE id = ?1",
                params![id],
                |row| row.get(0),
            )
            .optional()?;
        Ok(raw.map(|s| s.trim().to_string()).filter(|s| !s.is_empty()))
    }

    /// 删除指定 LLM 配置
    pub fn delete_llm_provider(&self, id: &str) -> AppResult<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| AppError::Internal("数据库锁异常".to_string()))?;
        let changed = conn.execute("DELETE FROM llm_providers WHERE id = ?1", params![id])?;
        if changed == 0 {
            return Err(AppError::NotFound(format!("LLM 配置 {id}")));
        }
        Ok(())
    }

    // ====================== Agent 全局设置 ======================

    /// 读取 Agent 全局设置（若尚未保存则返回默认值）
    pub fn get_agent_settings(&self) -> AppResult<AgentSettings> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| AppError::Internal("数据库锁异常".to_string()))?;
        let raw: Option<String> = conn
            .query_row(
                "SELECT value_json FROM app_settings WHERE key = 'agent_settings'",
                [],
                |row| row.get(0),
            )
            .optional()?;
        match raw {
            Some(json) => Ok(serde_json::from_str(&json).unwrap_or_default()),
            None => Ok(AgentSettings::default()),
        }
    }

    /// 保存 Agent 全局设置
    pub fn save_agent_settings(&self, settings: &AgentSettings) -> AppResult<AgentSettings> {
        let normalized = AgentSettings {
            max_retries: settings.max_retries.clamp(1, 10),
            eval_timeout_secs: settings.eval_timeout_secs.clamp(5, 120),
            strict_manifold: settings.strict_manifold,
            enable_vision_review: settings.enable_vision_review,
            default_unit: match settings.default_unit.to_lowercase().as_str() {
                "m" | "cm" | "mm" | "in" => settings.default_unit.to_lowercase(),
                _ => "mm".to_string(),
            },
        };
        let json = serde_json::to_string(&normalized)?;
        let conn = self
            .conn
            .lock()
            .map_err(|_| AppError::Internal("数据库锁异常".to_string()))?;
        conn.execute(
            "INSERT INTO app_settings (key, value_json) VALUES ('agent_settings', ?1)
             ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json",
            params![json],
        )?;
        Ok(normalized)
    }
}

fn protocol_to_str(protocol: &LlmProtocol) -> &'static str {
    match protocol {
        LlmProtocol::OpenaiCompatible => "openai-compatible",
        LlmProtocol::Anthropic => "anthropic",
        LlmProtocol::Gemini => "gemini",
    }
}

fn str_to_protocol(raw: &str) -> LlmProtocol {
    match raw {
        "anthropic" => LlmProtocol::Anthropic,
        "gemini" => LlmProtocol::Gemini,
        _ => LlmProtocol::OpenaiCompatible,
    }
}

fn map_provider_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<LlmProviderConfig> {
    let protocol_raw: String = row.get(2)?;
    let max_tokens_i64: i64 = row.get(6)?;
    let supports_vision: i32 = row.get(7)?;
    let is_default: i32 = row.get(8)?;
    let has_api_key: i32 = row.get(11)?;
    Ok(LlmProviderConfig {
        id: row.get(0)?,
        name: row.get(1)?,
        protocol: str_to_protocol(&protocol_raw),
        base_url: row.get(3)?,
        model: row.get(4)?,
        temperature: row.get(5)?,
        max_tokens: max_tokens_i64.max(128) as u32,
        supports_vision: supports_vision != 0,
        is_default: is_default != 0,
        has_api_key: has_api_key != 0,
        created_at: row.get(9)?,
        updated_at: row.get(10)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_metrics() -> ModelMetrics {
        ModelMetrics {
            part_count: 1,
            verts: 8,
            faces: 6,
            tris: 12,
            watertight: true,
            non_manifold_edges: 0,
            boundary_edges: 0,
            volume: 1000.0,
            surface_area: 600.0,
            bbox_size: [10.0, 10.0, 10.0],
            bbox_min: [-5.0, -5.0, -5.0],
            bbox_max: [5.0, 5.0, 5.0],
            observation_text: "ok".to_string(),
            elapsed_ms: 4.2,
            warnings: vec![],
        }
    }

    #[test]
    fn project_version_and_message_lifecycle() {
        let db = Database::open_in_memory().expect("内存数据库创建失败");
        let proj = db
            .create_project("糖果盒子", "测试描述", "box(10, 10, 10)")
            .expect("创建项目失败");
        assert_eq!(proj.name, "糖果盒子");

        let v1 = db
            .create_version(
                &proj.id,
                "初版",
                "box(10,10,10)",
                &sample_metrics(),
                "models/v1.glb",
            )
            .expect("创建版本 v1 失败");
        let v2 = db
            .create_version(
                &proj.id,
                "圆角版",
                "box(10,10,10)|bevel(all,1)",
                &sample_metrics(),
                "models/v2.glb",
            )
            .expect("创建版本 v2 失败");
        assert_eq!(v1.version_number, 1);
        assert_eq!(v2.version_number, 2);

        let updated = db.get_project(&proj.id).expect("读取项目失败");
        assert_eq!(updated.active_version_id.as_deref(), Some(v2.id.as_str()));

        db.add_message(&proj.id, MessageRole::User, "生成一个盒子", None, &[])
            .expect("写入消息失败");
        let msgs = db.list_messages(&proj.id).expect("读取消息失败");
        assert_eq!(msgs.len(), 1);
        assert_eq!(msgs[0].role, MessageRole::User);

        let removed = db.delete_project(&proj.id).expect("删除项目失败");
        assert_eq!(removed.len(), 2);
        assert!(db.list_projects().expect("列举项目失败").is_empty());
    }

    #[test]
    fn provider_crud_and_default_switching() {
        let db = Database::open_in_memory().expect("内存数据库创建失败");
        let p1 = db
            .upsert_llm_provider(
                None,
                "OpenAI",
                &LlmProtocol::OpenaiCompatible,
                "https://api.openai.com/v1",
                "gpt-4o",
                0.2,
                4096,
                true,
                false,
            )
            .expect("插入 p1 失败");
        assert!(p1.is_default, "第一个配置应自动成为默认");

        let p2 = db
            .upsert_llm_provider(
                None,
                "Claude",
                &LlmProtocol::Anthropic,
                "https://api.anthropic.com",
                "claude-3-7-sonnet-latest",
                0.3,
                4096,
                true,
                true,
            )
            .expect("插入 p2 失败");
        assert!(p2.is_default);

        let p1_after = db.get_llm_provider(&p1.id).expect("重新读取 p1 失败");
        assert!(!p1_after.is_default, "设置新默认后旧默认应被取消");
        assert!(!p1_after.has_api_key);

        db.set_llm_provider_api_key(&p1.id, "  sk-test-123  ")
            .expect("保存本地 API Key 失败");
        assert!(
            db.get_llm_provider(&p1.id)
                .expect("读取 p1 失败")
                .has_api_key
        );
        assert_eq!(
            db.get_llm_provider_api_key(&p1.id)
                .expect("读取 API Key 失败")
                .as_deref(),
            Some("sk-test-123")
        );

        db.set_llm_provider_api_key(&p1.id, "")
            .expect("清空本地 API Key 失败");
        assert!(
            !db.get_llm_provider(&p1.id)
                .expect("读取 p1 失败")
                .has_api_key
        );
        assert_eq!(
            db.get_llm_provider_api_key(&p1.id)
                .expect("读取 API Key 失败"),
            None
        );
    }

    #[test]
    fn migrate_legacy_llm_providers_table_adds_api_key_column() {
        let conn = Connection::open_in_memory().expect("打开内存库失败");
        conn.execute_batch(
            "CREATE TABLE llm_providers (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                protocol TEXT NOT NULL,
                base_url TEXT NOT NULL,
                model TEXT NOT NULL,
                temperature REAL NOT NULL DEFAULT 0.2,
                max_tokens INTEGER NOT NULL DEFAULT 4096,
                supports_vision INTEGER NOT NULL DEFAULT 0,
                is_default INTEGER NOT NULL DEFAULT 0,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );",
        )
        .expect("创建旧表失败");
        Database::ensure_llm_api_key_column(&conn).expect("迁移应成功");
        Database::ensure_llm_api_key_column(&conn).expect("重复迁移应幂等成功");
    }

    #[test]
    fn agent_settings_clamp_out_of_range_values() {
        let db = Database::open_in_memory().expect("内存数据库创建失败");
        let saved = db
            .save_agent_settings(&AgentSettings {
                max_retries: 99,
                eval_timeout_secs: 1,
                strict_manifold: true,
                enable_vision_review: true,
                default_unit: "parsec".to_string(),
            })
            .expect("保存设置失败");
        assert_eq!(saved.max_retries, 10);
        assert_eq!(saved.eval_timeout_secs, 5);
        assert_eq!(saved.default_unit, "mm");
    }
}

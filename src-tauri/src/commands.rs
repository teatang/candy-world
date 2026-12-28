//! Tauri IPC 命令模块：向前端 Vue 应用暴露类型安全的后端能力。

use crate::agent::run_modeling_agent;
use crate::db::Database;
use crate::error::{AppError, AppResult};
use crate::keyring_store;
use crate::llm::{test_connection, LlmMessage};
use crate::models::{
    AgentSettings, AgentStreamEvent, EvalResultPayload, LlmProviderConfig, MessageRole,
    ModelTemplate, ModelVersion, Project, ProjectDetail, UpsertLlmProviderInput,
};
use crate::sculta_engine::{eval_sculta_async, export_code_to_format_sync};
use crate::templates::builtin_templates;
use base64::engine::general_purpose::STANDARD as BASE64_STD;
use base64::Engine;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, State};
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

/// 全局共享应用状态
pub struct AppState {
    pub db: Arc<Database>,
    pub data_dir: PathBuf,
    /// 按 project_id 索引当前运行中的取消令牌
    pub active_runs: Arc<Mutex<HashMap<String, CancellationToken>>>,
}

impl AppState {
    /// 将 GLB 预览字节写入应用数据目录并返回相对路径
    fn save_glb_file(&self, project_id: &str, bytes: &[u8]) -> AppResult<String> {
        let rel_path = format!("models/{project_id}/{}.glb", Uuid::new_v4());
        let full_path = self.data_dir.join(&rel_path);
        if let Some(parent) = full_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(full_path, bytes)?;
        Ok(rel_path)
    }

    /// 读取相对路径对应的 GLB 字节并转为 Base64
    fn read_glb_base64(&self, rel_path: &str) -> Option<String> {
        let full_path = self.data_dir.join(rel_path);
        std::fs::read(full_path)
            .ok()
            .map(|bytes| BASE64_STD.encode(bytes))
    }

    /// 删除 GLB 缓存文件（忽略已不存在的错误）
    fn remove_glb_file(&self, rel_path: &str) {
        let full_path = self.data_dir.join(rel_path);
        let _ = std::fs::remove_file(full_path);
    }

    /// 为 LLM 配置补充系统钥匙串中的密钥存在标记
    fn attach_key_status(&self, mut config: LlmProviderConfig) -> LlmProviderConfig {
        config.has_api_key = keyring_store::has_api_key(&config.id);
        config
    }
}

// ====================== 项目管理命令 ======================

/// 获取全部建模项目列表
#[tauri::command]
pub fn list_projects(state: State<'_, AppState>) -> AppResult<Vec<Project>> {
    state.db.list_projects()
}

/// 创建新建模项目
#[tauri::command]
pub fn create_project(
    state: State<'_, AppState>,
    name: String,
    description: Option<String>,
    initial_code: Option<String>,
) -> AppResult<Project> {
    state.db.create_project(
        &name,
        description.as_deref().unwrap_or(""),
        initial_code.as_deref().unwrap_or(""),
    )
}

/// 获取项目详情（含历史对话、版本快照与当前 GLB Base64）
#[tauri::command]
pub fn get_project_detail(
    state: State<'_, AppState>,
    project_id: String,
) -> AppResult<ProjectDetail> {
    let project = state.db.get_project(&project_id)?;
    let messages = state.db.list_messages(&project_id)?;
    let versions = state.db.list_versions(&project_id)?;
    let active_glb_base64 = project
        .active_version_id
        .as_ref()
        .and_then(|vid| versions.iter().find(|v| &v.id == vid))
        .and_then(|v| state.read_glb_base64(&v.glb_rel_path));

    Ok(ProjectDetail {
        project,
        messages,
        versions,
        active_glb_base64,
    })
}

/// 重命名或更新项目描述
#[tauri::command]
pub fn update_project_meta(
    state: State<'_, AppState>,
    project_id: String,
    name: String,
    description: String,
) -> AppResult<Project> {
    state
        .db
        .update_project_meta(&project_id, &name, &description)
}

/// 删除项目并清理其本地 GLB 缓存文件
#[tauri::command]
pub fn delete_project(state: State<'_, AppState>, project_id: String) -> AppResult<()> {
    let rel_paths = state.db.delete_project(&project_id)?;
    for rel in rel_paths {
        state.remove_glb_file(&rel);
    }
    Ok(())
}

// ====================== Sculta 建模与版本管理命令 ======================

/// 返回内置的糖果主题 Sculta-Pipe 示例模板
#[tauri::command]
pub fn list_templates() -> Vec<ModelTemplate> {
    builtin_templates()
}

/// 直接执行用户手动编辑的 Sculta-Pipe 脚本并保存为新版本快照
#[tauri::command]
pub async fn run_sculta_code(
    state: State<'_, AppState>,
    project_id: String,
    code: String,
    summary: Option<String>,
) -> AppResult<EvalResultPayload> {
    let settings = state.db.get_agent_settings()?;
    let token = CancellationToken::new();
    {
        let mut runs = state
            .active_runs
            .lock()
            .map_err(|_| AppError::Internal("任务锁异常".to_string()))?;
        runs.insert(project_id.clone(), token.clone());
    }

    let eval_res = eval_sculta_async(
        code.clone(),
        settings.default_unit,
        settings.strict_manifold,
        settings.eval_timeout_secs,
        Some(token),
    )
    .await;

    if let Ok(mut runs) = state.active_runs.lock() {
        runs.remove(&project_id);
    }

    let out = eval_res?;
    let rel_path = state.save_glb_file(&project_id, &out.glb_bytes)?;
    let version = state.db.create_version(
        &project_id,
        summary.as_deref().unwrap_or("手动运行建模脚本"),
        &code,
        &out.metrics,
        &rel_path,
    )?;

    Ok(EvalResultPayload {
        version,
        glb_base64: BASE64_STD.encode(&out.glb_bytes),
    })
}

/// 切换或恢复到指定历史版本快照
#[tauri::command]
pub fn activate_version(
    state: State<'_, AppState>,
    project_id: String,
    version_id: String,
) -> AppResult<EvalResultPayload> {
    let version = state.db.get_version(&version_id)?;
    if version.project_id != project_id {
        return Err(AppError::Validation("版本不属于当前项目".to_string()));
    }
    state
        .db
        .update_project_state(&project_id, &version.code, Some(&version.id))?;
    let glb_base64 = state
        .read_glb_base64(&version.glb_rel_path)
        .ok_or_else(|| AppError::NotFound("本地 GLB 预览缓存文件缺失".to_string()))?;
    Ok(EvalResultPayload {
        version,
        glb_base64,
    })
}

/// 删除指定历史版本快照
#[tauri::command]
pub fn delete_version(
    state: State<'_, AppState>,
    version_id: String,
) -> AppResult<Vec<ModelVersion>> {
    let (project_id, glb_rel_path) = state.db.delete_version(&version_id)?;
    state.remove_glb_file(&glb_rel_path);
    state.db.list_versions(&project_id)
}

/// 导出指定 Sculta-Pipe 代码为目标 3D 格式并写入用户选择的本地路径
#[tauri::command]
pub async fn export_model_file(
    state: State<'_, AppState>,
    code: String,
    format: String,
    output_path: String,
) -> AppResult<String> {
    let settings = state.db.get_agent_settings()?;
    let bytes = tokio::task::spawn_blocking(move || {
        export_code_to_format_sync(
            &code,
            &format,
            &settings.default_unit,
            settings.strict_manifold,
        )
    })
    .await
    .map_err(|e| AppError::Internal(format!("导出线程异常: {e}")))??;

    let path = PathBuf::from(&output_path);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&path, bytes)?;
    Ok(output_path)
}

/// 取消指定项目当前正在进行的 Agent 或手动建模任务
#[tauri::command]
pub fn cancel_active_run(state: State<'_, AppState>, project_id: String) -> AppResult<()> {
    let runs = state
        .active_runs
        .lock()
        .map_err(|_| AppError::Internal("任务锁异常".to_string()))?;
    if let Some(token) = runs.get(&project_id) {
        token.cancel();
    }
    Ok(())
}

// ====================== Agent 对话命令 ======================

/// 发送用户自然语言建模需求，触发后端闭环 AI Agent 执行并通过 Tauri 事件流式推送进度
#[tauri::command]
pub async fn send_agent_prompt(
    app: AppHandle,
    state: State<'_, AppState>,
    project_id: String,
    prompt: String,
    provider_id: Option<String>,
) -> AppResult<EvalResultPayloadOrMessage> {
    let trimmed = prompt.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation("请输入建模描述".to_string()));
    }

    let project = state.db.get_project(&project_id)?;
    let settings = state.db.get_agent_settings()?;
    let provider = match provider_id {
        Some(id) if !id.trim().is_empty() => state.db.get_llm_provider(&id)?,
        _ => state.db.get_default_llm_provider()?.ok_or_else(|| {
            AppError::Validation("请先在“设置”中配置至少一个 LLM 模型平台".to_string())
        })?,
    };
    let api_key = keyring_store::get_api_key(&provider.id)?;

    // 将历史对话转换为 LLM 上下文（保留最近 12 条，控制 Token 开销）
    let history_records = state.db.list_messages(&project_id)?;
    let history_llm: Vec<LlmMessage> = history_records
        .iter()
        .rev()
        .take(12)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .filter_map(|m| match m.role {
            MessageRole::User => Some(LlmMessage::user(m.content.clone())),
            MessageRole::Assistant => Some(LlmMessage::assistant_text(m.content.clone())),
            MessageRole::System => None,
        })
        .collect();

    // 写入用户消息
    let user_msg = state
        .db
        .add_message(&project_id, MessageRole::User, trimmed, None, &[])?;

    let versions = state.db.list_versions(&project_id)?;
    let active_version = project
        .active_version_id
        .as_ref()
        .and_then(|vid| versions.iter().find(|v| &v.id == vid))
        .cloned();

    let run_id = Uuid::new_v4().to_string();
    let cancel_token = CancellationToken::new();
    {
        let mut runs = state
            .active_runs
            .lock()
            .map_err(|_| AppError::Internal("任务锁异常".to_string()))?;
        runs.insert(project_id.clone(), cancel_token.clone());
    }

    let _ = app.emit(
        "agent-event",
        AgentStreamEvent {
            project_id: project_id.clone(),
            run_id: run_id.clone(),
            event_type: "started".to_string(),
            step: None,
            message: Some("Agent 已开始建模".to_string()),
            eval_result: None,
        },
    );

    let db_ref = state.db.clone();
    let data_dir = state.data_dir.clone();
    let project_id_for_save = project_id.clone();
    let app_for_step = app.clone();
    let project_id_for_step = project_id.clone();
    let run_id_for_step = run_id.clone();
    let app_for_ver = app.clone();
    let project_id_for_ver = project_id.clone();
    let run_id_for_ver = run_id.clone();

    let agent_res = run_modeling_agent(
        &provider,
        api_key.as_deref(),
        &settings,
        trimmed,
        &history_llm,
        &project.current_code,
        active_version,
        cancel_token,
        move |summary, code, metrics, glb_bytes| {
            let rel_path = format!("models/{project_id_for_save}/{}.glb", Uuid::new_v4());
            let full_path = data_dir.join(&rel_path);
            if let Some(parent) = full_path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(&full_path, glb_bytes)?;
            db_ref.create_version(&project_id_for_save, summary, code, metrics, &rel_path)
        },
        move |step| {
            let _ = app_for_step.emit(
                "agent-event",
                AgentStreamEvent {
                    project_id: project_id_for_step.clone(),
                    run_id: run_id_for_step.clone(),
                    event_type: "step".to_string(),
                    step: Some(step),
                    message: None,
                    eval_result: None,
                },
            );
        },
        move |eval_result| {
            let _ = app_for_ver.emit(
                "agent-event",
                AgentStreamEvent {
                    project_id: project_id_for_ver.clone(),
                    run_id: run_id_for_ver.clone(),
                    event_type: "version_updated".to_string(),
                    step: None,
                    message: None,
                    eval_result: Some(eval_result),
                },
            );
        },
    )
    .await;

    if let Ok(mut runs) = state.active_runs.lock() {
        runs.remove(&project_id);
    }

    match agent_res {
        Ok(output) => {
            let ver_id = output.latest_eval.as_ref().map(|e| e.version.id.as_str());
            let assistant_msg = state.db.add_message(
                &project_id,
                MessageRole::Assistant,
                &output.assistant_reply,
                ver_id,
                &output.steps,
            )?;
            let _ = app.emit(
                "agent-event",
                AgentStreamEvent {
                    project_id,
                    run_id,
                    event_type: "completed".to_string(),
                    step: None,
                    message: Some(output.assistant_reply),
                    eval_result: output.latest_eval.clone(),
                },
            );
            Ok(EvalResultPayloadOrMessage {
                user_message: user_msg,
                assistant_message: assistant_msg,
                eval_result: output.latest_eval,
            })
        }
        Err(err) => {
            let event_type = match err {
                AppError::CancelledOrTimeout(_) => "cancelled",
                _ => "failed",
            };
            let _ = app.emit(
                "agent-event",
                AgentStreamEvent {
                    project_id,
                    run_id,
                    event_type: event_type.to_string(),
                    step: None,
                    message: Some(err.to_string()),
                    eval_result: None,
                },
            );
            Err(err)
        }
    }
}

/// Agent 完整返回体（包含持久化的用户与助手消息及可选模型结果）
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EvalResultPayloadOrMessage {
    pub user_message: crate::models::ChatMessage,
    pub assistant_message: crate::models::ChatMessage,
    pub eval_result: Option<EvalResultPayload>,
}

// ====================== LLM 配置与设置命令 ======================

/// 列出全部 LLM 平台配置（含钥匙串配置状态）
#[tauri::command]
pub fn list_llm_providers(state: State<'_, AppState>) -> AppResult<Vec<LlmProviderConfig>> {
    let list = state.db.list_llm_providers()?;
    Ok(list
        .into_iter()
        .map(|p| state.attach_key_status(p))
        .collect())
}

/// 新建或更新 LLM 平台配置（API Key 自动写入系统钥匙串）
#[tauri::command]
pub fn upsert_llm_provider(
    state: State<'_, AppState>,
    input: UpsertLlmProviderInput,
) -> AppResult<LlmProviderConfig> {
    let saved = state.db.upsert_llm_provider(
        input.id.as_deref(),
        &input.name,
        &input.protocol,
        &input.base_url,
        &input.model,
        input.temperature,
        input.max_tokens,
        input.supports_vision,
        input.is_default,
    )?;

    if let Some(key_opt) = input.api_key {
        let trimmed = key_opt.trim();
        if trimmed.is_empty() {
            let _ = keyring_store::delete_api_key(&saved.id);
        } else {
            keyring_store::set_api_key(&saved.id, trimmed)?;
        }
    }

    Ok(state.attach_key_status(saved))
}

/// 删除指定 LLM 平台配置及其钥匙串中的密钥
#[tauri::command]
pub fn delete_llm_provider(state: State<'_, AppState>, provider_id: String) -> AppResult<()> {
    state.db.delete_llm_provider(&provider_id)?;
    let _ = keyring_store::delete_api_key(&provider_id);
    Ok(())
}

/// 测试 LLM 平台配置连通性
#[tauri::command]
pub async fn test_llm_provider(
    state: State<'_, AppState>,
    provider_id: String,
) -> AppResult<String> {
    let config = state.db.get_llm_provider(&provider_id)?;
    let api_key = keyring_store::get_api_key(&provider_id)?;
    test_connection(&config, api_key.as_deref()).await
}

/// 读取全局 Agent 参数设置
#[tauri::command]
pub fn get_agent_settings(state: State<'_, AppState>) -> AppResult<AgentSettings> {
    state.db.get_agent_settings()
}

/// 保存全局 Agent 参数设置
#[tauri::command]
pub fn save_agent_settings(
    state: State<'_, AppState>,
    settings: AgentSettings,
) -> AppResult<AgentSettings> {
    state.db.save_agent_settings(&settings)
}

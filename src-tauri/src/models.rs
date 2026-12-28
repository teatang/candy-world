//! 领域数据模型定义：前后端 IPC 通信与数据库持久化共享的核心结构体。

use serde::{Deserialize, Serialize};

/// 建模项目元数据
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    /// 项目唯一 ID（UUID v4）
    pub id: String,
    /// 项目名称
    pub name: String,
    /// 项目简介或用户需求描述
    pub description: String,
    /// 当前激活的 Sculta-Pipe 源码
    pub current_code: String,
    /// 当前激活的版本 ID（为空表示尚未成功生成版本快照）
    pub active_version_id: Option<String>,
    /// 创建时间（RFC3339）
    pub created_at: String,
    /// 最近更新时间（RFC3339）
    pub updated_at: String,
}

/// 建模对话消息角色
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum MessageRole {
    User,
    Assistant,
    System,
}

/// 单条对话消息
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ChatMessage {
    pub id: String,
    pub project_id: String,
    pub role: MessageRole,
    pub content: String,
    /// 若本条消息触发了模型生成，则关联对应的版本 ID
    pub version_id: Option<String>,
    /// Agent 执行过程步骤摘要（JSON 序列化数组或空）
    pub steps: Vec<AgentStepRecord>,
    pub created_at: String,
}

/// 单步 Agent 工具调用/状态记录
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AgentStepRecord {
    /// 步骤编号（从 1 开始）
    pub index: usize,
    /// 步骤类型：thinking / tool_call / tool_result / error / vision_review / completed
    pub kind: String,
    /// 工具名称（可选）
    pub tool_name: Option<String>,
    /// 步骤标题
    pub title: String,
    /// 步骤详细内容
    pub detail: String,
    /// 步骤耗时（毫秒）
    pub duration_ms: Option<u64>,
    /// 是否成功
    pub ok: bool,
}

/// 模型几何与拓扑指标（由 Sculta MeshInvariants 汇总）
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ModelMetrics {
    /// 部件数量
    pub part_count: usize,
    /// 总顶点数
    pub verts: usize,
    /// 总面数
    pub faces: usize,
    /// 总三角面数
    pub tris: usize,
    /// 是否全部水密（Watertight，适合 3D 打印）
    pub watertight: bool,
    /// 非流形边总数
    pub non_manifold_edges: usize,
    /// 边界边总数
    pub boundary_edges: usize,
    /// 估算总体积
    pub volume: f64,
    /// 估算总表面积
    pub surface_area: f64,
    /// 整体包围盒尺寸 [x, y, z]
    pub bbox_size: [f64; 3],
    /// 整体包围盒最小点 [x, y, z]
    pub bbox_min: [f64; 3],
    /// 整体包围盒最大点 [x, y, z]
    pub bbox_max: [f64; 3],
    /// Sculta 返回的紧凑文本观测报告
    pub observation_text: String,
    /// 建模耗时（毫秒）
    pub elapsed_ms: f64,
    /// 警告信息列表
    pub warnings: Vec<String>,
}

/// 不可变模型版本快照
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ModelVersion {
    pub id: String,
    pub project_id: String,
    /// 版本序号（项目内自增，从 1 开始）
    pub version_number: i64,
    /// 版本标签或修改摘要
    pub summary: String,
    /// 对应的 Sculta-Pipe 源码
    pub code: String,
    /// 对应的几何指标
    pub metrics: ModelMetrics,
    /// 缓存的 GLB 预览文件路径（相对于 app_data_dir）
    pub glb_rel_path: String,
    pub created_at: String,
}

/// 建模执行结果（返回给前端，包含版本与 GLB Base64 预览数据）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EvalResultPayload {
    pub version: ModelVersion,
    /// GLB 二进制内容的 Base64 编码，前端可直接转 Blob URL 交给 TresJS 加载
    pub glb_base64: String,
}

/// 项目详情（含消息记录、版本历史与当前 GLB）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectDetail {
    pub project: Project,
    pub messages: Vec<ChatMessage>,
    pub versions: Vec<ModelVersion>,
    pub active_glb_base64: Option<String>,
}

/// LLM 协议适配器类型
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum LlmProtocol {
    /// OpenAI 兼容协议（OpenAI / DeepSeek / 通义千问 / 智谱 / Moonshot / 硅基流动 / Ollama / LM Studio 等）
    OpenaiCompatible,
    /// Anthropic Claude Messages API
    Anthropic,
    /// Google Gemini GenerateContent API
    Gemini,
}

/// LLM 平台配置项（API Key 仅保存在本地 SQLite，不在此结构体中明文返回）
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LlmProviderConfig {
    pub id: String,
    /// 配置显示名称，如 "DeepSeek R1 / Chat"
    pub name: String,
    /// 协议类型
    pub protocol: LlmProtocol,
    /// API Base URL（例如 https://api.openai.com/v1）
    pub base_url: String,
    /// 模型名称（例如 gpt-4o、deepseek-chat、claude-3-7-sonnet-latest、gemini-2.5-pro）
    pub model: String,
    /// 采样温度
    pub temperature: f32,
    /// 最大输出 token 数
    pub max_tokens: u32,
    /// 是否支持视觉多模态（Vision）自检
    pub supports_vision: bool,
    /// 是否为当前默认模型配置
    pub is_default: bool,
    /// 是否已在本地数据库中配置 API Key（本地模型如 Ollama 可留空）
    pub has_api_key: bool,
    pub created_at: String,
    pub updated_at: String,
}

/// 新建或更新 LLM 配置的请求体
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpsertLlmProviderInput {
    pub id: Option<String>,
    pub name: String,
    pub protocol: LlmProtocol,
    pub base_url: String,
    pub model: String,
    pub temperature: f32,
    pub max_tokens: u32,
    pub supports_vision: bool,
    pub is_default: bool,
    /// 新传入的 API Key；编辑时若为 None 则保留原有本地存储值；若为空字符串则清空
    pub api_key: Option<String>,
}

/// Agent 全局运行参数
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AgentSettings {
    /// 出错或非流形时自动重试修正的最大轮数（1~10）
    pub max_retries: u32,
    /// 单次 Sculta 建模执行超时时间（秒，5~120）
    pub eval_timeout_secs: u64,
    /// 是否启用严格水密流形检查
    pub strict_manifold: bool,
    /// 是否允许 Agent 在支持 Vision 的模型上调用 render_preview 视觉自检
    pub enable_vision_review: bool,
    /// 默认建模单位（mm / cm / m / in）
    pub default_unit: String,
}

impl Default for AgentSettings {
    fn default() -> Self {
        Self {
            max_retries: 5,
            eval_timeout_secs: 30,
            strict_manifold: true,
            enable_vision_review: false,
            default_unit: "mm".to_string(),
        }
    }
}

/// Agent 流式推送事件（通过 Tauri event "agent-event" 发送给前端）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentStreamEvent {
    pub project_id: String,
    pub run_id: String,
    /// 事件类型：started / step / version_updated / completed / failed / cancelled
    pub event_type: String,
    pub step: Option<AgentStepRecord>,
    pub message: Option<String>,
    pub eval_result: Option<EvalResultPayload>,
}

/// 内置示例模板
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelTemplate {
    pub id: String,
    pub name_zh: String,
    pub name_en: String,
    pub description_zh: String,
    pub description_en: String,
    pub category: String,
    pub code: String,
}

/**
 * 前后端共享的 TypeScript 领域模型类型定义
 * 所有字段命名均采用 camelCase，与 Rust 端 #[serde(rename_all = "camelCase")] 严格对齐。
 */

export type ThemeMode = 'light' | 'dark' | 'system'
export type LocaleCode = 'zh-CN' | 'en-US'
export type MessageRole = 'user' | 'assistant' | 'system'
export type LlmProtocol = 'openai-compatible' | 'anthropic' | 'gemini'
export type ExportFormatId = 'glb' | 'gltf' | 'obj' | 'stl' | '3mf' | 'ply' | 'step'
export type LightingPreset = 'studio' | 'candy' | 'night'

export interface Project {
  id: string
  name: string
  description: string
  currentCode: string
  activeVersionId: string | null
  createdAt: string
  updatedAt: string
}

export interface AgentStepRecord {
  index: number
  kind: 'thinking' | 'tool_call' | 'tool_result' | 'error' | 'vision_review' | 'completed' | string
  toolName: string | null
  title: string
  detail: string
  durationMs: number | null
  ok: boolean
}

export interface ChatMessage {
  id: string
  projectId: string
  role: MessageRole
  content: string
  versionId: string | null
  steps: AgentStepRecord[]
  createdAt: string
}

export interface ModelMetrics {
  partCount: number
  verts: number
  faces: number
  tris: number
  watertight: boolean
  nonManifoldEdges: number
  boundaryEdges: number
  volume: number
  surfaceArea: number
  bboxSize: [number, number, number]
  bboxMin: [number, number, number]
  bboxMax: [number, number, number]
  observationText: string
  elapsedMs: number
  warnings: string[]
}

export interface ModelVersion {
  id: string
  projectId: string
  versionNumber: number
  summary: string
  code: string
  metrics: ModelMetrics
  glbRelPath: string
  createdAt: string
}

export interface EvalResultPayload {
  version: ModelVersion
  glbBase64: string
}

export interface ProjectDetail {
  project: Project
  messages: ChatMessage[]
  versions: ModelVersion[]
  activeGlbBase64: string | null
}

export interface AgentRunResponse {
  userMessage: ChatMessage
  assistantMessage: ChatMessage
  evalResult: EvalResultPayload | null
}

export interface LlmProviderConfig {
  id: string
  name: string
  protocol: LlmProtocol
  baseUrl: string
  model: string
  temperature: number
  maxTokens: number
  supportsVision: boolean
  isDefault: boolean
  hasApiKey: boolean
  createdAt: string
  updatedAt: string
}

export interface UpsertLlmProviderInput {
  id?: string | null
  name: string
  protocol: LlmProtocol
  baseUrl: string
  model: string
  temperature: number
  maxTokens: number
  supportsVision: boolean
  isDefault: boolean
  /** undefined 表示保留原密钥，'' 表示清空密钥，非空字符串表示更新 */
  apiKey?: string | null
}

export interface AgentSettings {
  maxRetries: number
  evalTimeoutSecs: number
  strictManifold: boolean
  enableVisionReview: boolean
  defaultUnit: 'mm' | 'cm' | 'm' | 'in' | string
}

export interface AgentStreamEvent {
  projectId: string
  runId: string
  eventType: 'started' | 'step' | 'version_updated' | 'completed' | 'failed' | 'cancelled' | string
  step: AgentStepRecord | null
  message: string | null
  evalResult: EvalResultPayload | null
}

export interface ModelTemplate {
  id: string
  nameZh: string
  nameEn: string
  descriptionZh: string
  descriptionEn: string
  category: string
  code: string
}

export interface ExportFormatInfo {
  id: ExportFormatId
  label: string
  extension: string
  badgeZh: string
  badgeEn: string
  descZh: string
  descEn: string
}

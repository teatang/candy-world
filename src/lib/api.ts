import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import type {
  AgentRunResponse,
  AgentSettings,
  AgentStreamEvent,
  EvalResultPayload,
  LlmProviderConfig,
  ModelTemplate,
  ModelVersion,
  Project,
  ProjectDetail,
  UpsertLlmProviderInput,
} from '@/types'

/**
 * 判断当前是否运行在 Tauri 桌面容器内
 * 方便纯浏览器预览或单元测试环境下安全降级
 */
export function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
}

/** 封装后端 IPC 命令调用 */
export const api = {
  listProjects: () => invoke<Project[]>('list_projects'),

  createProject: (name: string, description?: string, initialCode?: string) =>
    invoke<Project>('create_project', { name, description, initialCode }),

  getProjectDetail: (projectId: string) =>
    invoke<ProjectDetail>('get_project_detail', { projectId }),

  updateProjectMeta: (projectId: string, name: string, description: string) =>
    invoke<Project>('update_project_meta', { projectId, name, description }),

  deleteProject: (projectId: string) =>
    invoke<void>('delete_project', { projectId }),

  listTemplates: () => invoke<ModelTemplate[]>('list_templates'),

  runScultaCode: (projectId: string, code: string, summary?: string) =>
    invoke<EvalResultPayload>('run_sculta_code', { projectId, code, summary }),

  activateVersion: (projectId: string, versionId: string) =>
    invoke<EvalResultPayload>('activate_version', { projectId, versionId }),

  deleteVersion: (versionId: string) =>
    invoke<ModelVersion[]>('delete_version', { versionId }),

  exportModelFile: (code: string, format: string, outputPath: string) =>
    invoke<string>('export_model_file', { code, format, outputPath }),

  cancelActiveRun: (projectId: string) =>
    invoke<void>('cancel_active_run', { projectId }),

  sendAgentPrompt: (projectId: string, prompt: string, providerId?: string) =>
    invoke<AgentRunResponse>('send_agent_prompt', { projectId, prompt, providerId }),

  listLlmProviders: () => invoke<LlmProviderConfig[]>('list_llm_providers'),

  upsertLlmProvider: (input: UpsertLlmProviderInput) =>
    invoke<LlmProviderConfig>('upsert_llm_provider', { input }),

  deleteLlmProvider: (providerId: string) =>
    invoke<void>('delete_llm_provider', { providerId }),

  testLlmProvider: (providerId: string) =>
    invoke<string>('test_llm_provider', { providerId }),

  getAgentSettings: () => invoke<AgentSettings>('get_agent_settings'),

  saveAgentSettings: (settings: AgentSettings) =>
    invoke<AgentSettings>('save_agent_settings', { settings }),

  /** 订阅 Rust 后端推送的 Agent 实时流式事件 */
  onAgentEvent: (handler: (event: AgentStreamEvent) => void): Promise<UnlistenFn> =>
    listen<AgentStreamEvent>('agent-event', (evt) => handler(evt.payload)),
}

import type { LlmProtocol, UpsertLlmProviderInput } from '@/types'

/**
 * 常用 LLM 平台预设（一键填充协议与 Base URL，方便用户快速配置）
 */
export interface ProviderPreset {
  id: string
  name: string
  protocol: LlmProtocol
  baseUrl: string
  defaultModel: string
  supportsVision: boolean
}

export const LLM_PROVIDER_PRESETS: ProviderPreset[] = [
  {
    id: 'openai',
    name: 'OpenAI',
    protocol: 'openai-compatible',
    baseUrl: 'https://api.openai.com/v1',
    defaultModel: 'gpt-4o',
    supportsVision: true,
  },
  {
    id: 'deepseek',
    name: 'DeepSeek',
    protocol: 'openai-compatible',
    baseUrl: 'https://api.deepseek.com/v1',
    defaultModel: 'deepseek-chat',
    supportsVision: false,
  },
  {
    id: 'qwen',
    name: '通义千问 (DashScope)',
    protocol: 'openai-compatible',
    baseUrl: 'https://dashscope.aliyuncs.com/compatible-mode/v1',
    defaultModel: 'qwen-plus',
    supportsVision: false,
  },
  {
    id: 'siliconflow',
    name: '硅基流动 (SiliconFlow)',
    protocol: 'openai-compatible',
    baseUrl: 'https://api.siliconflow.cn/v1',
    defaultModel: 'Qwen/Qwen2.5-72B-Instruct',
    supportsVision: false,
  },
  {
    id: 'zhipu',
    name: '智谱 GLM',
    protocol: 'openai-compatible',
    baseUrl: 'https://open.bigmodel.cn/api/paas/v4',
    defaultModel: 'glm-4-plus',
    supportsVision: false,
  },
  {
    id: 'moonshot',
    name: 'Moonshot Kimi',
    protocol: 'openai-compatible',
    baseUrl: 'https://api.moonshot.cn/v1',
    defaultModel: 'moonshot-v1-32k',
    supportsVision: false,
  },
  {
    id: 'anthropic',
    name: 'Anthropic Claude',
    protocol: 'anthropic',
    baseUrl: 'https://api.anthropic.com',
    defaultModel: 'claude-3-7-sonnet-latest',
    supportsVision: true,
  },
  {
    id: 'gemini',
    name: 'Google Gemini',
    protocol: 'gemini',
    baseUrl: 'https://generativelanguage.googleapis.com/v1beta',
    defaultModel: 'gemini-2.5-pro',
    supportsVision: true,
  },
  {
    id: 'ollama',
    name: 'Ollama (本地)',
    protocol: 'openai-compatible',
    baseUrl: 'http://localhost:11434/v1',
    defaultModel: 'qwen2.5-coder:14b',
    supportsVision: false,
  },
]

/** 校验 Base URL 格式是否合法（仅允许 http / https） */
export function isValidBaseUrl(raw: string): boolean {
  try {
    const parsed = new URL(raw.trim())
    return parsed.protocol === 'http:' || parsed.protocol === 'https:'
  } catch {
    return false
  }
}

/** 校验新建或编辑 LLM 配置表单，返回错误键列表 */
export function validateProviderInput(input: UpsertLlmProviderInput): string[] {
  const errors: string[] = []
  if (!input.name.trim()) errors.push('settings.validation.nameRequired')
  if (!isValidBaseUrl(input.baseUrl)) errors.push('settings.validation.invalidBaseUrl')
  if (!input.model.trim()) errors.push('settings.validation.modelRequired')
  if (input.temperature < 0 || input.temperature > 2) errors.push('settings.validation.invalidTemperature')
  if (input.maxTokens < 128 || input.maxTokens > 128000) errors.push('settings.validation.invalidMaxTokens')
  return errors
}

/** 校验项目名称 */
export function isValidProjectName(name: string): boolean {
  const trimmed = name.trim()
  return trimmed.length >= 1 && trimmed.length <= 80
}

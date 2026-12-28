import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { useAgentStore } from '@/stores/agent'
import { useSettingsStore, DEFAULT_AGENT_SETTINGS } from '@/stores/settings'

vi.mock('@/lib/api', () => ({
  isTauriRuntime: () => false,
  api: {
    onAgentEvent: vi.fn(),
    sendAgentPrompt: vi.fn(),
    cancelActiveRun: vi.fn(),
  },
}))

describe('useAgentStore 与 useSettingsStore 基础行为', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
  })

  it('Agent 初始状态正确且无残留步骤', () => {
    const store = useAgentStore()
    expect(store.running).toBe(false)
    expect(store.liveSteps).toEqual([])
    expect(store.error).toBeNull()
  })

  it('Settings 默认配置符合规范并正确解析 defaultProvider', () => {
    const store = useSettingsStore()
    expect(store.agentSettings).toEqual(DEFAULT_AGENT_SETTINGS)
    expect(store.defaultProvider).toBeNull()

    store.providers = [
      {
        id: 'p1',
        name: 'DeepSeek',
        protocol: 'openai-compatible',
        baseUrl: 'https://api.deepseek.com/v1',
        model: 'deepseek-chat',
        temperature: 0.2,
        maxTokens: 4096,
        supportsVision: false,
        isDefault: false,
        hasApiKey: true,
        createdAt: '',
        updatedAt: '',
      },
      {
        id: 'p2',
        name: 'OpenAI',
        protocol: 'openai-compatible',
        baseUrl: 'https://api.openai.com/v1',
        model: 'gpt-4o',
        temperature: 0.2,
        maxTokens: 4096,
        supportsVision: true,
        isDefault: true,
        hasApiKey: true,
        createdAt: '',
        updatedAt: '',
      },
    ]

    expect(store.defaultProvider?.id).toBe('p2')
  })
})

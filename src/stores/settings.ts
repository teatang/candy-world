import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { api, isTauriRuntime } from '@/lib/api'
import type { AgentSettings, LlmProviderConfig, UpsertLlmProviderInput } from '@/types'

/** 默认 Agent 运行参数 */
export const DEFAULT_AGENT_SETTINGS: AgentSettings = {
  maxRetries: 5,
  evalTimeoutSecs: 30,
  strictManifold: true,
  enableVisionReview: false,
  defaultUnit: 'mm',
}

/**
 * 系统设置状态管理：管理多平台 LLM 配置与全局 Agent 参数
 */
export const useSettingsStore = defineStore('settings', () => {
  const providers = ref<LlmProviderConfig[]>([])
  const agentSettings = ref<AgentSettings>({ ...DEFAULT_AGENT_SETTINGS })
  const loading = ref(false)
  const testingProviderId = ref<string | null>(null)
  const error = ref<string | null>(null)

  const defaultProvider = computed<LlmProviderConfig | null>(() => {
    return providers.value.find((p) => p.isDefault) ?? providers.value[0] ?? null
  })

  async function loadAll(): Promise<void> {
    if (!isTauriRuntime()) return
    loading.value = true
    error.value = null
    try {
      const [providerList, savedSettings] = await Promise.all([
        api.listLlmProviders(),
        api.getAgentSettings(),
      ])
      providers.value = providerList
      agentSettings.value = savedSettings
    } catch (err) {
      error.value = String(err)
    } finally {
      loading.value = false
    }
  }

  async function saveProvider(input: UpsertLlmProviderInput): Promise<LlmProviderConfig> {
    const saved = await api.upsertLlmProvider(input)
    providers.value = await api.listLlmProviders()
    return saved
  }

  async function removeProvider(providerId: string): Promise<void> {
    await api.deleteLlmProvider(providerId)
    providers.value = providers.value.filter((p) => p.id !== providerId)
  }

  async function testProvider(providerId: string): Promise<string> {
    testingProviderId.value = providerId
    try {
      return await api.testLlmProvider(providerId)
    } finally {
      testingProviderId.value = null
    }
  }

  async function saveAgentSettings(next: AgentSettings): Promise<AgentSettings> {
    const saved = await api.saveAgentSettings(next)
    agentSettings.value = saved
    return saved
  }

  return {
    providers,
    agentSettings,
    loading,
    testingProviderId,
    error,
    defaultProvider,
    loadAll,
    saveProvider,
    removeProvider,
    testProvider,
    saveAgentSettings,
  }
})

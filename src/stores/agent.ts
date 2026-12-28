import { defineStore } from 'pinia'
import { ref } from 'vue'
import type { UnlistenFn } from '@tauri-apps/api/event'
import { api, isTauriRuntime } from '@/lib/api'
import type { AgentStepRecord, AgentStreamEvent } from '@/types'
import { useProjectsStore } from './projects'

/**
 * Agent 运行状态与实时步骤流管理
 */
export const useAgentStore = defineStore('agent', () => {
  const running = ref(false)
  const activeProjectId = ref<string | null>(null)
  const liveSteps = ref<AgentStepRecord[]>([])
  const statusMessage = ref<string>('')
  const error = ref<string | null>(null)
  let unlisten: UnlistenFn | null = null

  /** 确保只注册一次 Tauri 事件监听器 */
  async function ensureListener(): Promise<void> {
    if (unlisten || !isTauriRuntime()) return
    unlisten = await api.onAgentEvent((event: AgentStreamEvent) => {
      const projectsStore = useProjectsStore()
      if (activeProjectId.value && event.projectId !== activeProjectId.value) return

      if (event.eventType === 'started') {
        running.value = true
        liveSteps.value = []
        error.value = null
        statusMessage.value = event.message ?? ''
      } else if (event.eventType === 'step' && event.step) {
        liveSteps.value = [...liveSteps.value, event.step]
      } else if (event.eventType === 'version_updated' && event.evalResult) {
        projectsStore.applyEvalResult(event.evalResult)
      } else if (event.eventType === 'completed') {
        running.value = false
        statusMessage.value = event.message ?? ''
      } else if (event.eventType === 'failed' || event.eventType === 'cancelled') {
        running.value = false
        error.value = event.message ?? null
      }
    })
  }

  /** 发送自然语言指令启动 Agent 建模闭环 */
  async function sendPrompt(projectId: string, prompt: string, providerId?: string): Promise<void> {
    await ensureListener()
    const projectsStore = useProjectsStore()
    activeProjectId.value = projectId
    running.value = true
    liveSteps.value = []
    error.value = null

    try {
      const response = await api.sendAgentPrompt(projectId, prompt, providerId)
      projectsStore.appendMessages(response.userMessage, response.assistantMessage)
      if (response.evalResult) {
        projectsStore.applyEvalResult(response.evalResult)
      }
    } catch (err) {
      error.value = String(err)
      throw err
    } finally {
      running.value = false
    }
  }

  /** 取消当前项目的 Agent 建模任务 */
  async function cancel(projectId: string): Promise<void> {
    if (!isTauriRuntime()) return
    await api.cancelActiveRun(projectId)
  }

  /** 释放事件监听器 */
  function dispose(): void {
    if (unlisten) {
      unlisten()
      unlisten = null
    }
  }

  return {
    running,
    activeProjectId,
    liveSteps,
    statusMessage,
    error,
    ensureListener,
    sendPrompt,
    cancel,
    dispose,
  }
})

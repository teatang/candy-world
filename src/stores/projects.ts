import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { api, isTauriRuntime } from '@/lib/api'
import type {
  ChatMessage,
  EvalResultPayload,
  ModelTemplate,
  ModelVersion,
  Project,
} from '@/types'

/**
 * 项目与建模工作台全局状态：
 * 维护项目列表、当前项目详情、对话记录、版本快照、Sculta-Pipe 代码与当前 GLB Base64 预览数据。
 */
export const useProjectsStore = defineStore('projects', () => {
  const projects = ref<Project[]>([])
  const templates = ref<ModelTemplate[]>([])
  const activeProject = ref<Project | null>(null)
  const messages = ref<ChatMessage[]>([])
  const versions = ref<ModelVersion[]>([])
  const activeGlbBase64 = ref<string | null>(null)
  const draftCode = ref('')
  const loading = ref(false)
  const evaluating = ref(false)
  const error = ref<string | null>(null)

  const activeVersion = computed<ModelVersion | null>(() => {
    if (!activeProject.value?.activeVersionId) return null
    return versions.value.find((v) => v.id === activeProject.value?.activeVersionId) ?? null
  })

  async function loadProjects(): Promise<void> {
    if (!isTauriRuntime()) return
    loading.value = true
    error.value = null
    try {
      projects.value = await api.listProjects()
    } catch (err) {
      error.value = String(err)
    } finally {
      loading.value = false
    }
  }

  async function loadTemplates(): Promise<void> {
    if (!isTauriRuntime()) return
    try {
      templates.value = await api.listTemplates()
    } catch (err) {
      error.value = String(err)
    }
  }

  async function openProject(projectId: string): Promise<void> {
    if (!isTauriRuntime()) return
    loading.value = true
    error.value = null
    try {
      const detail = await api.getProjectDetail(projectId)
      activeProject.value = detail.project
      messages.value = detail.messages
      versions.value = detail.versions
      activeGlbBase64.value = detail.activeGlbBase64
      draftCode.value = detail.project.currentCode
    } catch (err) {
      error.value = String(err)
    } finally {
      loading.value = false
    }
  }

  async function createProject(name: string, description = '', initialCode = ''): Promise<Project> {
    const project = await api.createProject(name, description, initialCode)
    projects.value = [project, ...projects.value]
    activeProject.value = project
    messages.value = []
    versions.value = []
    activeGlbBase64.value = null
    draftCode.value = initialCode
    return project
  }

  async function removeProject(projectId: string): Promise<void> {
    await api.deleteProject(projectId)
    projects.value = projects.value.filter((p) => p.id !== projectId)
    if (activeProject.value?.id === projectId) {
      activeProject.value = null
      messages.value = []
      versions.value = []
      activeGlbBase64.value = null
      draftCode.value = ''
    }
  }

  /** 将一次成功建模结果应用到当前状态（供手动运行与 Agent 流式更新复用） */
  function applyEvalResult(result: EvalResultPayload): void {
    const exists = versions.value.some((v) => v.id === result.version.id)
    if (!exists) {
      versions.value = [result.version, ...versions.value]
    }
    if (activeProject.value && activeProject.value.id === result.version.projectId) {
      activeProject.value = {
        ...activeProject.value,
        currentCode: result.version.code,
        activeVersionId: result.version.id,
        updatedAt: result.version.createdAt,
      }
      // 同步刷新项目列表摘要
      projects.value = projects.value.map((p) =>
        p.id === activeProject.value?.id ? { ...activeProject.value } : p,
      )
    }
    draftCode.value = result.version.code
    activeGlbBase64.value = result.glbBase64
  }

  async function runCode(summary?: string): Promise<EvalResultPayload | null> {
    if (!activeProject.value) return null
    evaluating.value = true
    error.value = null
    try {
      const result = await api.runScultaCode(activeProject.value.id, draftCode.value, summary)
      applyEvalResult(result)
      return result
    } catch (err) {
      error.value = String(err)
      throw err
    } finally {
      evaluating.value = false
    }
  }

  async function activateVersion(versionId: string): Promise<void> {
    if (!activeProject.value) return
    const result = await api.activateVersion(activeProject.value.id, versionId)
    applyEvalResult(result)
  }

  async function removeVersion(versionId: string): Promise<void> {
    versions.value = await api.deleteVersion(versionId)
  }

  function appendMessages(...items: ChatMessage[]): void {
    messages.value = [...messages.value, ...items]
  }

  return {
    projects,
    templates,
    activeProject,
    messages,
    versions,
    activeGlbBase64,
    draftCode,
    loading,
    evaluating,
    error,
    activeVersion,
    loadProjects,
    loadTemplates,
    openProject,
    createProject,
    removeProject,
    applyEvalResult,
    runCode,
    activateVersion,
    removeVersion,
    appendMessages,
  }
})

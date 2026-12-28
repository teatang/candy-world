<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import { Code2, History, MessageSquare, Plus, Sparkles } from 'lucide-vue-next'
import Button from '@/components/ui/Button.vue'
import Card from '@/components/ui/Card.vue'
import Dialog from '@/components/ui/Dialog.vue'
import Input from '@/components/ui/Input.vue'
import Label from '@/components/ui/Label.vue'
import ChatPanel from '@/components/studio/ChatPanel.vue'
import CodeEditorPanel from '@/components/studio/CodeEditorPanel.vue'
import VersionTimeline from '@/components/studio/VersionTimeline.vue'
import ExportDialog from '@/components/studio/ExportDialog.vue'
import ModelViewer from '@/components/viewer/ModelViewer.vue'
import { useProjectsStore } from '@/stores/projects'
import { useSettingsStore } from '@/stores/settings'
import { isValidProjectName } from '@/lib/validators'

const { t, locale } = useI18n()
const route = useRoute()
const router = useRouter()
const projectsStore = useProjectsStore()
const settingsStore = useSettingsStore()

const activeTab = ref<'chat' | 'code' | 'versions'>('chat')
const exportOpen = ref(false)
const createDialogOpen = ref(false)
const newProjectName = ref('')
const newProjectDesc = ref('')

async function syncProjectFromRoute(): Promise<void> {
  const paramId = typeof route.params.projectId === 'string' ? route.params.projectId : null
  if (paramId) {
    if (projectsStore.activeProject?.id !== paramId) {
      await projectsStore.openProject(paramId)
    }
    return
  }
  if (!projectsStore.activeProject && projectsStore.projects.length > 0) {
    await projectsStore.openProject(projectsStore.projects[0].id)
  }
}

watch(
  () => [route.params.projectId, projectsStore.projects.length],
  () => {
    syncProjectFromRoute()
  },
)

onMounted(() => {
  syncProjectFromRoute()
})

async function handleCreateProject(): Promise<void> {
  if (!isValidProjectName(newProjectName.value)) return
  const project = await projectsStore.createProject(newProjectName.value, newProjectDesc.value)
  newProjectName.value = ''
  newProjectDesc.value = ''
  createDialogOpen.value = false
  router.replace(`/studio/${project.id}`)
}

async function handleStartFromTemplate(): Promise<void> {
  const tpl = projectsStore.templates[0]
  if (!tpl) {
    createDialogOpen.value = true
    return
  }
  const name = locale.value === 'zh-CN' ? tpl.nameZh : tpl.nameEn
  const desc = locale.value === 'zh-CN' ? tpl.descriptionZh : tpl.descriptionEn
  const project = await projectsStore.createProject(name, desc, tpl.code)
  await projectsStore.runCode(name)
  router.replace(`/studio/${project.id}`)
}

async function handleSwitchProject(event: Event): Promise<void> {
  const id = (event.target as HTMLSelectElement).value
  if (id) {
    await projectsStore.openProject(id)
    router.replace(`/studio/${id}`)
  }
}
</script>

<template>
  <div class="flex h-full w-full min-h-0 flex-1 p-3 gap-3 overflow-hidden">
    <!-- 无项目空状态引导 -->
    <div v-if="!projectsStore.activeProject" class="flex flex-1 items-center justify-center">
      <Card class="max-w-md p-8 text-center">
        <div class="candy-gradient mx-auto mb-4 flex h-14 w-14 items-center justify-center rounded-2xl text-white shadow-lg shadow-pink-500/20">
          <Sparkles class="h-7 w-7" />
        </div>
        <h2 class="text-lg font-bold">{{ t('studio.noProjectTitle') }}</h2>
        <p class="mt-2 text-xs leading-relaxed text-muted-foreground">
          {{ t('studio.noProjectDesc') }}
        </p>
        <div class="mt-5 flex flex-wrap items-center justify-center gap-2.5">
          <Button variant="candy" @click="createDialogOpen = true">
            <Plus class="h-4 w-4" />
            <span>{{ t('studio.createFirstProject') }}</span>
          </Button>
          <Button variant="outline" @click="handleStartFromTemplate">
            <Sparkles class="h-4 w-4 text-pink-500" />
            <span>{{ t('studio.loadTemplate') }}</span>
          </Button>
        </div>
      </Card>
    </div>

    <!-- 主 Studio 分栏工作台 -->
    <template v-else>
      <!-- 左侧面板：项目选择 + 对话 / 代码 / 版本 -->
      <Card class="flex h-full w-[380px] min-w-[320px] max-w-[46vw] shrink-0 flex-col overflow-hidden">
        <!-- 项目切换栏 -->
        <div class="flex items-center gap-2 border-b border-border/70 px-3 py-2.5">
          <select
            :value="projectsStore.activeProject.id"
            class="h-8 flex-1 truncate rounded-lg border border-input bg-background/70 px-2.5 text-xs font-medium focus:outline-none focus:ring-2 focus:ring-ring/50"
            @change="handleSwitchProject"
          >
            <option v-for="proj in projectsStore.projects" :key="proj.id" :value="proj.id">
              {{ proj.name }}
            </option>
          </select>
          <Button
            variant="outline"
            size="icon"
            class="h-8 w-8 shrink-0"
            :title="t('studio.newProject')"
            @click="createDialogOpen = true"
          >
            <Plus class="h-4 w-4" />
          </Button>
        </div>

        <!-- Tab 栏 -->
        <div class="grid grid-cols-3 gap-1 border-b border-border/70 bg-muted/35 p-1.5">
          <button
            type="button"
            class="flex items-center justify-center gap-1 rounded-lg py-1.5 text-xs font-medium transition-all cursor-pointer"
            :class="
              activeTab === 'chat'
                ? 'bg-background text-foreground shadow-xs'
                : 'text-muted-foreground hover:text-foreground'
            "
            @click="activeTab = 'chat'"
          >
            <MessageSquare class="h-3.5 w-3.5" />
            <span>{{ t('studio.tabs.chat') }}</span>
          </button>
          <button
            type="button"
            class="flex items-center justify-center gap-1 rounded-lg py-1.5 text-xs font-medium transition-all cursor-pointer"
            :class="
              activeTab === 'code'
                ? 'bg-background text-foreground shadow-xs'
                : 'text-muted-foreground hover:text-foreground'
            "
            @click="activeTab = 'code'"
          >
            <Code2 class="h-3.5 w-3.5" />
            <span>{{ t('studio.tabs.code') }}</span>
          </button>
          <button
            type="button"
            class="flex items-center justify-center gap-1 rounded-lg py-1.5 text-xs font-medium transition-all cursor-pointer"
            :class="
              activeTab === 'versions'
                ? 'bg-background text-foreground shadow-xs'
                : 'text-muted-foreground hover:text-foreground'
            "
            @click="activeTab = 'versions'"
          >
            <History class="h-3.5 w-3.5" />
            <span>{{ t('studio.tabs.versions') }}</span>
          </button>
        </div>

        <!-- Tab 内容 -->
        <div class="min-h-0 flex-1 overflow-hidden">
          <ChatPanel v-if="activeTab === 'chat'" />
          <CodeEditorPanel v-else-if="activeTab === 'code'" />
          <VersionTimeline v-else />
        </div>
      </Card>

      <!-- 右侧主视口：TresJS 3D 实时预览 -->
      <div class="min-w-0 flex-1 h-full">
        <ModelViewer
          :glb-base64="projectsStore.activeGlbBase64"
          :metrics="projectsStore.activeVersion?.metrics ?? null"
          :unit="settingsStore.agentSettings.defaultUnit"
          :loading="projectsStore.evaluating"
          @export="exportOpen = true"
        />
      </div>

      <!-- 模型导出弹窗 -->
      <ExportDialog
        v-model:open="exportOpen"
        :code="projectsStore.activeVersion?.code || projectsStore.draftCode"
        :project-name="projectsStore.activeProject.name"
        :version-number="projectsStore.activeVersion?.versionNumber ?? null"
      />
    </template>

    <!-- 新建项目弹窗 -->
    <Dialog v-model:open="createDialogOpen" :title="t('studio.newProject')">
      <form class="space-y-3" @submit.prevent="handleCreateProject">
        <div class="space-y-1.5">
          <Label>{{ t('studio.projectName') }}</Label>
          <Input v-model="newProjectName" :placeholder="t('studio.projectPlaceholder')" />
        </div>
        <div class="flex justify-end gap-2 pt-2">
          <Button variant="outline" @click="createDialogOpen = false">
            {{ t('common.cancel') }}
          </Button>
          <Button variant="candy" type="submit" :disabled="!isValidProjectName(newProjectName)">
            {{ t('common.create') }}
          </Button>
        </div>
      </form>
    </Dialog>
  </div>
</template>

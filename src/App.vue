<script setup lang="ts">
import { onBeforeUnmount, onMounted } from 'vue'
import AppHeader from '@/components/layout/AppHeader.vue'
import { useProjectsStore } from '@/stores/projects'
import { useSettingsStore } from '@/stores/settings'
import { useAgentStore } from '@/stores/agent'

const projectsStore = useProjectsStore()
const settingsStore = useSettingsStore()
const agentStore = useAgentStore()

// 启动时并行拉取项目列表、内置模板与全局设置
onMounted(async () => {
  await Promise.all([
    projectsStore.loadProjects(),
    projectsStore.loadTemplates(),
    settingsStore.loadAll(),
    agentStore.ensureListener(),
  ])
})

onBeforeUnmount(() => {
  agentStore.dispose()
})
</script>

<template>
  <div class="flex h-screen w-screen flex-col overflow-hidden bg-transparent">
    <AppHeader />
    <main class="flex min-h-0 flex-1 overflow-hidden">
      <router-view />
    </main>
  </div>
</template>

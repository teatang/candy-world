<script setup lang="ts">
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRouter } from 'vue-router'
import { Box, FolderOpen, Plus, Search, Sparkles, Trash2 } from 'lucide-vue-next'
import Button from '@/components/ui/Button.vue'
import Card from '@/components/ui/Card.vue'
import Badge from '@/components/ui/Badge.vue'
import Input from '@/components/ui/Input.vue'
import Dialog from '@/components/ui/Dialog.vue'
import Label from '@/components/ui/Label.vue'
import { useProjectsStore } from '@/stores/projects'
import { formatDateTime } from '@/lib/utils'
import { isValidProjectName } from '@/lib/validators'
import type { ModelTemplate } from '@/types'

const { t, locale } = useI18n()
const router = useRouter()
const projectsStore = useProjectsStore()

const search = ref('')
const createOpen = ref(false)
const newName = ref('')
const newDesc = ref('')

const filteredProjects = computed(() => {
  const q = search.value.trim().toLowerCase()
  if (!q) return projectsStore.projects
  return projectsStore.projects.filter(
    (p) => p.name.toLowerCase().includes(q) || p.description.toLowerCase().includes(q),
  )
})

async function openInStudio(projectId: string): Promise<void> {
  await projectsStore.openProject(projectId)
  router.push(`/studio/${projectId}`)
}

async function handleCreate(): Promise<void> {
  if (!isValidProjectName(newName.value)) return
  const proj = await projectsStore.createProject(newName.value, newDesc.value)
  newName.value = ''
  newDesc.value = ''
  createOpen.value = false
  router.push(`/studio/${proj.id}`)
}

async function handleCreateFromTemplate(tpl: ModelTemplate): Promise<void> {
  const name = locale.value === 'zh-CN' ? tpl.nameZh : tpl.nameEn
  const desc = locale.value === 'zh-CN' ? tpl.descriptionZh : tpl.descriptionEn
  const proj = await projectsStore.createProject(name, desc, tpl.code)
  await projectsStore.runCode(name)
  router.push(`/studio/${proj.id}`)
}

async function handleDelete(id: string, name: string): Promise<void> {
  if (window.confirm(t('gallery.deleteConfirm', { name }))) {
    await projectsStore.removeProject(id)
  }
}
</script>

<template>
  <div class="h-full w-full overflow-y-auto p-6">
    <div class="mx-auto max-w-6xl space-y-6">
      <!-- 顶部标题与操作栏 -->
      <div class="flex flex-wrap items-center justify-between gap-4">
        <div>
          <h1 class="text-xl font-bold tracking-tight">{{ t('gallery.title') }}</h1>
          <p class="mt-0.5 text-xs text-muted-foreground">{{ t('gallery.subtitle') }}</p>
        </div>
        <div class="flex items-center gap-2.5">
          <div class="relative w-60">
            <Search class="pointer-events-none absolute left-2.5 top-1/2 h-3.5 w-3.5 -translate-y-1/2 text-muted-foreground" />
            <Input v-model="search" :placeholder="t('gallery.searchPlaceholder')" class="pl-8 text-xs" />
          </div>
          <Button variant="candy" @click="createOpen = true">
            <Plus class="h-4 w-4" />
            <span>{{ t('gallery.newProject') }}</span>
          </Button>
        </div>
      </div>

      <!-- 项目网格 -->
      <div v-if="filteredProjects.length === 0" class="rounded-2xl border border-dashed border-border p-10 text-center">
        <FolderOpen class="mx-auto mb-2.5 h-9 w-9 text-muted-foreground/60" />
        <h3 class="text-sm font-semibold">{{ t('gallery.emptyTitle') }}</h3>
        <p class="mt-1 text-xs text-muted-foreground">{{ t('gallery.emptyDesc') }}</p>
      </div>

      <div v-else class="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3">
        <Card
          v-for="proj in filteredProjects"
          :key="proj.id"
          class="flex flex-col justify-between p-4 transition-all hover:border-primary/50 hover:shadow-md"
        >
          <div>
            <div class="flex items-start justify-between gap-2">
              <div class="flex items-center gap-2.5">
                <div class="candy-gradient flex h-9 w-9 shrink-0 items-center justify-center rounded-xl text-white">
                  <Box class="h-4.5 w-4.5" />
                </div>
                <div class="min-w-0">
                  <h3 class="truncate text-sm font-semibold">{{ proj.name }}</h3>
                  <Badge :variant="proj.activeVersionId ? 'mint' : 'outline'" class="mt-0.5">
                    {{ proj.activeVersionId ? t('gallery.hasModel') : t('gallery.draft') }}
                  </Badge>
                </div>
              </div>
              <Button
                variant="ghost"
                size="icon"
                class="h-7 w-7 text-muted-foreground hover:text-destructive"
                :title="t('common.delete')"
                @click="handleDelete(proj.id, proj.name)"
              >
                <Trash2 class="h-3.5 w-3.5" />
              </Button>
            </div>
            <p v-if="proj.description" class="mt-2.5 line-clamp-2 text-xs text-muted-foreground">
              {{ proj.description }}
            </p>
          </div>

          <div class="mt-4 flex items-center justify-between border-t border-border/60 pt-3">
            <span class="text-[11px] text-muted-foreground">
              {{ t('gallery.updatedAt') }} {{ formatDateTime(proj.updatedAt, locale) }}
            </span>
            <Button variant="secondary" size="sm" @click="openInStudio(proj.id)">
              {{ t('gallery.openStudio') }}
            </Button>
          </div>
        </Card>
      </div>

      <!-- 内置糖果示例模板区 -->
      <section v-if="projectsStore.templates.length > 0" class="space-y-3 pt-2">
        <div class="flex items-center gap-2">
          <Sparkles class="h-4 w-4 text-pink-500" />
          <h2 class="text-sm font-semibold">{{ t('gallery.templateSection') }}</h2>
        </div>
        <div class="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-4">
          <Card v-for="tpl in projectsStore.templates" :key="tpl.id" class="flex flex-col justify-between p-4">
            <div>
              <h3 class="text-sm font-semibold">{{ locale === 'zh-CN' ? tpl.nameZh : tpl.nameEn }}</h3>
              <p class="mt-1 text-xs text-muted-foreground">
                {{ locale === 'zh-CN' ? tpl.descriptionZh : tpl.descriptionEn }}
              </p>
            </div>
            <Button
              variant="outline"
              size="sm"
              class="mt-3 w-full"
              @click="handleCreateFromTemplate(tpl)"
            >
              {{ t('gallery.useTemplate') }}
            </Button>
          </Card>
        </div>
      </section>
    </div>

    <!-- 新建项目弹窗 -->
    <Dialog v-model:open="createOpen" :title="t('gallery.newProject')">
      <form class="space-y-3" @submit.prevent="handleCreate">
        <div class="space-y-1.5">
          <Label>{{ t('studio.projectName') }}</Label>
          <Input v-model="newName" :placeholder="t('studio.projectPlaceholder')" />
        </div>
        <div class="flex justify-end gap-2 pt-2">
          <Button variant="outline" @click="createOpen = false">{{ t('common.cancel') }}</Button>
          <Button variant="candy" type="submit" :disabled="!isValidProjectName(newName)">
            {{ t('common.create') }}
          </Button>
        </div>
      </form>
    </Dialog>
  </div>
</template>

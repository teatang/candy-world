<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { History, RotateCcw, Trash2 } from 'lucide-vue-next'
import Button from '@/components/ui/Button.vue'
import Badge from '@/components/ui/Badge.vue'
import { useProjectsStore } from '@/stores/projects'
import { formatDateTime } from '@/lib/utils'

const { t, locale } = useI18n()
const projectsStore = useProjectsStore()

async function handleActivate(versionId: string): Promise<void> {
  await projectsStore.activateVersion(versionId)
}

async function handleDelete(versionId: string): Promise<void> {
  if (window.confirm(t('studio.versions.deleteConfirm'))) {
    await projectsStore.removeVersion(versionId)
  }
}
</script>

<template>
  <div class="flex h-full min-h-0 flex-col overflow-y-auto p-3">
    <div
      v-if="projectsStore.versions.length === 0"
      class="flex flex-1 flex-col items-center justify-center rounded-2xl border border-dashed border-border p-6 text-center text-muted-foreground"
    >
      <History class="mb-2 h-8 w-8 opacity-50" />
      <p class="text-xs">{{ t('studio.versions.empty') }}</p>
    </div>

    <div v-else class="space-y-2">
      <div
        v-for="ver in projectsStore.versions"
        :key="ver.id"
        class="rounded-xl border p-3 transition-all"
        :class="
          projectsStore.activeProject?.activeVersionId === ver.id
            ? 'border-primary/60 bg-primary/8 shadow-xs'
            : 'border-border/80 bg-background/60 hover:bg-muted/40'
        "
      >
        <div class="flex items-start justify-between gap-2">
          <div class="min-w-0">
            <div class="flex items-center gap-1.5">
              <span class="text-xs font-bold">v{{ ver.versionNumber }}</span>
              <Badge v-if="projectsStore.activeProject?.activeVersionId === ver.id" variant="default">
                {{ t('studio.versions.active') }}
              </Badge>
              <Badge :variant="ver.metrics.watertight ? 'mint' : 'amber'">
                {{ ver.metrics.watertight ? t('studio.versions.watertight') : t('studio.versions.nonWatertight') }}
              </Badge>
            </div>
            <p class="mt-1 truncate text-xs font-medium text-foreground/90">
              {{ ver.summary }}
            </p>
            <p class="mt-0.5 text-[10px] text-muted-foreground">
              {{ t('studio.versions.parts') }} {{ ver.metrics.partCount }} ·
              {{ t('studio.versions.faces') }} {{ ver.metrics.faces.toLocaleString() }} ·
              {{ formatDateTime(ver.createdAt, locale) }}
            </p>
          </div>

          <div class="flex shrink-0 items-center gap-1">
            <Button
              v-if="projectsStore.activeProject?.activeVersionId !== ver.id"
              variant="outline"
              size="icon"
              class="h-7 w-7"
              :title="t('studio.versions.activate')"
              @click="handleActivate(ver.id)"
            >
              <RotateCcw class="h-3.5 w-3.5" />
            </Button>
            <Button
              variant="ghost"
              size="icon"
              class="h-7 w-7 text-muted-foreground hover:text-destructive"
              :title="t('common.delete')"
              @click="handleDelete(ver.id)"
            >
              <Trash2 class="h-3.5 w-3.5" />
            </Button>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

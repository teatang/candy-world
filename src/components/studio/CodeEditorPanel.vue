<script setup lang="ts">
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { Play, Sparkles, Copy, Check } from 'lucide-vue-next'
import Button from '@/components/ui/Button.vue'
import { useProjectsStore } from '@/stores/projects'
import type { ModelTemplate } from '@/types'

const { t, locale } = useI18n()
const projectsStore = useProjectsStore()
const runError = ref<string | null>(null)
const copied = ref(false)

async function handleRun(): Promise<void> {
  if (!projectsStore.activeProject) return
  runError.value = null
  try {
    await projectsStore.runCode()
  } catch (err) {
    runError.value = String(err)
  }
}

async function applyTemplate(tpl: ModelTemplate): Promise<void> {
  projectsStore.draftCode = tpl.code
  const summary = locale.value === 'zh-CN' ? `模板：${tpl.nameZh}` : `Template: ${tpl.nameEn}`
  runError.value = null
  try {
    await projectsStore.runCode(summary)
  } catch (err) {
    runError.value = String(err)
  }
}

async function copyCode(): Promise<void> {
  await navigator.clipboard.writeText(projectsStore.draftCode)
  copied.value = true
  setTimeout(() => {
    copied.value = false
  }, 1500)
}
</script>

<template>
  <div class="flex h-full min-h-0 flex-col gap-3 p-3">
    <!-- 模板快捷栏 -->
    <div v-if="projectsStore.templates.length > 0" class="space-y-1.5">
      <div class="flex items-center gap-1.5 text-[11px] font-medium text-muted-foreground">
        <Sparkles class="h-3.5 w-3.5 text-pink-500" />
        <span>{{ t('studio.code.templates') }}</span>
      </div>
      <div class="flex flex-wrap gap-1.5">
        <button
          v-for="tpl in projectsStore.templates"
          :key="tpl.id"
          type="button"
          class="rounded-full border border-border bg-background/70 px-2.5 py-1 text-[11px] font-medium transition-colors hover:border-primary/60 hover:bg-primary/8 cursor-pointer"
          :disabled="projectsStore.evaluating"
          @click="applyTemplate(tpl)"
        >
          {{ locale === 'zh-CN' ? tpl.nameZh : tpl.nameEn }}
        </button>
      </div>
    </div>

    <!-- 脚本编辑框 -->
    <div class="flex min-h-0 flex-1 flex-col overflow-hidden rounded-xl border border-border bg-background/75">
      <div class="flex items-center justify-between border-b border-border/60 bg-muted/40 px-3 py-1.5">
        <span class="text-[11px] font-medium text-muted-foreground">{{ t('studio.code.title') }}</span>
        <button
          type="button"
          class="inline-flex items-center gap-1 rounded-md px-1.5 py-0.5 text-[11px] text-muted-foreground hover:bg-background hover:text-foreground cursor-pointer"
          @click="copyCode"
        >
          <Check v-if="copied" class="h-3 w-3 text-emerald-500" />
          <Copy v-else class="h-3 w-3" />
          <span>{{ copied ? t('common.copied') : t('common.copy') }}</span>
        </button>
      </div>
      <textarea
        v-model="projectsStore.draftCode"
        :placeholder="t('studio.code.placeholder')"
        spellcheck="false"
        class="min-h-0 flex-1 w-full resize-none bg-transparent p-3 font-mono text-xs leading-relaxed focus:outline-none"
      />
    </div>

    <div
      v-if="runError"
      class="max-h-24 overflow-y-auto rounded-lg border border-destructive/30 bg-destructive/10 px-3 py-2 text-[11px] text-destructive"
    >
      {{ runError }}
    </div>

    <div class="flex items-center justify-between gap-2">
      <span class="text-[11px] text-muted-foreground line-clamp-1">
        {{ t('studio.code.hint') }}
      </span>
      <Button
        variant="candy"
        size="sm"
        class="shrink-0"
        :disabled="projectsStore.evaluating || !projectsStore.draftCode.trim()"
        @click="handleRun"
      >
        <Play class="h-3.5 w-3.5" />
        <span>{{ projectsStore.evaluating ? t('studio.code.running') : t('studio.code.run') }}</span>
      </Button>
    </div>
  </div>
</template>

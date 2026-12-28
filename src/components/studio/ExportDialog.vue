<script setup lang="ts">
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { save } from '@tauri-apps/plugin-dialog'
import { Check, Download } from 'lucide-vue-next'
import Dialog from '@/components/ui/Dialog.vue'
import Button from '@/components/ui/Button.vue'
import Badge from '@/components/ui/Badge.vue'
import { EXPORT_FORMATS, buildExportFileName } from '@/lib/formats'
import { api, isTauriRuntime } from '@/lib/api'
import type { ExportFormatId } from '@/types'

const props = defineProps<{
  open: boolean
  code: string
  projectName: string
  versionNumber: number | null
}>()

const emit = defineEmits<{
  (e: 'update:open', value: boolean): void
}>()

const { t, locale } = useI18n()
const selectedFormat = ref<ExportFormatId>('glb')
const exporting = ref(false)
const feedback = ref<{ type: 'ok' | 'err'; text: string } | null>(null)

async function handleExport(): Promise<void> {
  if (!props.code.trim()) {
    feedback.value = { type: 'err', text: t('studio.export.noModel') }
    return
  }
  if (!isTauriRuntime()) return

  feedback.value = null
  const defaultName = buildExportFileName(props.projectName, props.versionNumber, selectedFormat.value)
  const targetPath = await save({
    defaultPath: defaultName,
    filters: [{ name: selectedFormat.value.toUpperCase(), extensions: [selectedFormat.value] }],
  })
  if (!targetPath) return

  exporting.value = true
  try {
    const saved = await api.exportModelFile(props.code, selectedFormat.value, targetPath)
    feedback.value = { type: 'ok', text: t('studio.export.successMsg', { path: saved }) }
  } catch (err) {
    feedback.value = { type: 'err', text: String(err) }
  } finally {
    exporting.value = false
  }
}
</script>

<template>
  <Dialog
    :open="open"
    :title="t('studio.export.title')"
    :description="t('studio.export.subtitle')"
    class="max-w-xl"
    @update:open="emit('update:open', $event)"
  >
    <div class="grid grid-cols-1 gap-2 sm:grid-cols-2">
      <button
        v-for="fmt in EXPORT_FORMATS"
        :key="fmt.id"
        type="button"
        class="flex flex-col items-start gap-1 rounded-xl border p-3 text-left transition-all cursor-pointer"
        :class="
          selectedFormat === fmt.id
            ? 'border-primary bg-primary/8 shadow-sm'
            : 'border-border bg-background/50 hover:bg-muted/60'
        "
        @click="selectedFormat = fmt.id"
      >
        <div class="flex w-full items-center justify-between gap-2">
          <div class="flex items-center gap-1.5">
            <span class="text-sm font-bold">{{ fmt.label }}</span>
            <Badge :variant="selectedFormat === fmt.id ? 'default' : 'outline'">
              {{ locale === 'zh-CN' ? fmt.badgeZh : fmt.badgeEn }}
            </Badge>
          </div>
          <Check v-if="selectedFormat === fmt.id" class="h-4 w-4 text-primary" />
        </div>
        <p class="text-[11px] leading-relaxed text-muted-foreground">
          {{ locale === 'zh-CN' ? fmt.descZh : fmt.descEn }}
        </p>
      </button>
    </div>

    <div
      v-if="feedback"
      class="mt-3 rounded-lg border px-3 py-2 text-xs"
      :class="
        feedback.type === 'ok'
          ? 'border-emerald-500/30 bg-emerald-500/10 text-emerald-600 dark:text-emerald-300'
          : 'border-destructive/30 bg-destructive/10 text-destructive'
      "
    >
      {{ feedback.text }}
    </div>

    <div class="mt-4 flex justify-end gap-2">
      <Button variant="outline" @click="emit('update:open', false)">
        {{ t('common.close') }}
      </Button>
      <Button variant="candy" :disabled="exporting" @click="handleExport">
        <Download class="h-4 w-4" />
        <span>{{ exporting ? t('studio.export.exporting') : t('studio.export.confirmExport') }}</span>
      </Button>
    </div>
  </Dialog>
</template>

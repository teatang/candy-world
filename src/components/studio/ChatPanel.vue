<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRouter } from 'vue-router'
import {
  Send,
  Square,
  Sparkles,
  CheckCircle2,
  AlertCircle,
  Eye,
  Wrench,
  ChevronDown,
  ChevronRight,
  Settings,
} from 'lucide-vue-next'
import Button from '@/components/ui/Button.vue'
import Textarea from '@/components/ui/Textarea.vue'
import Badge from '@/components/ui/Badge.vue'
import { useProjectsStore } from '@/stores/projects'
import { useAgentStore } from '@/stores/agent'
import { useSettingsStore } from '@/stores/settings'
import { formatDateTime } from '@/lib/utils'

const { t, locale, tm } = useI18n()
const router = useRouter()
const projectsStore = useProjectsStore()
const agentStore = useAgentStore()
const settingsStore = useSettingsStore()

const promptText = ref('')
const expandedSteps = ref<Record<string, boolean>>({})
const scrollRef = ref<HTMLElement | null>(null)

const quickPrompts = computed(() => (tm('studio.chat.quickPrompts') as string[]) || [])
const hasProvider = computed(() => Boolean(settingsStore.defaultProvider))

function scrollToBottom(): void {
  nextTick(() => {
    if (scrollRef.value) {
      scrollRef.value.scrollTop = scrollRef.value.scrollHeight
    }
  })
}

watch(
  () => [projectsStore.messages.length, agentStore.liveSteps.length],
  () => scrollToBottom(),
)

async function handleSend(customPrompt?: string): Promise<void> {
  const text = (customPrompt ?? promptText.value).trim()
  if (!text || !projectsStore.activeProject || agentStore.running) return
  promptText.value = ''
  try {
    await agentStore.sendPrompt(
      projectsStore.activeProject.id,
      text,
      settingsStore.defaultProvider?.id,
    )
  } catch {
    // 错误已记录在 agentStore.error 中直接展示
  }
}

function onKeydown(e: KeyboardEvent): void {
  if ((e.metaKey || e.ctrlKey) && e.key === 'Enter') {
    e.preventDefault()
    handleSend()
  }
}

function toggleMessageSteps(msgId: string): void {
  expandedSteps.value[msgId] = !expandedSteps.value[msgId]
}

async function handleStop(): Promise<void> {
  if (projectsStore.activeProject) {
    await agentStore.cancel(projectsStore.activeProject.id)
  }
}
</script>

<template>
  <div class="flex h-full min-h-0 flex-col">
    <!-- 未配置 LLM 提示条 -->
    <div
      v-if="!hasProvider"
      class="mx-3 mt-3 flex items-center justify-between gap-2 rounded-xl border border-amber-500/30 bg-amber-500/10 px-3 py-2 text-xs text-amber-700 dark:text-amber-300"
    >
      <span class="line-clamp-2">{{ t('studio.chat.noProviderHint') }}</span>
      <Button variant="outline" size="sm" class="h-7 shrink-0 gap-1 px-2 text-[11px]" @click="router.push('/settings')">
        <Settings class="h-3 w-3" />
        <span>{{ t('studio.chat.goSettings') }}</span>
      </Button>
    </div>

    <!-- 对话消息流 -->
    <div ref="scrollRef" class="flex-1 space-y-3 overflow-y-auto p-3">
      <!-- 空对话欢迎卡片 -->
      <div
        v-if="projectsStore.messages.length === 0 && !agentStore.running"
        class="rounded-2xl border border-dashed border-border bg-muted/30 p-4 text-center"
      >
        <div class="candy-gradient mx-auto mb-2.5 flex h-10 w-10 items-center justify-center rounded-xl text-white shadow-md shadow-pink-500/20">
          <Sparkles class="h-5 w-5" />
        </div>
        <h4 class="text-sm font-semibold">{{ t('studio.chat.welcomeTitle') }}</h4>
        <p class="mt-1 text-xs text-muted-foreground">{{ t('studio.chat.welcomeDesc') }}</p>
        <div class="mt-3 flex flex-col gap-1.5 text-left">
          <button
            v-for="qp in quickPrompts"
            :key="qp"
            type="button"
            class="rounded-xl border border-border/70 bg-background/70 px-3 py-2 text-xs text-foreground/85 transition-colors hover:border-primary/50 hover:bg-primary/5 cursor-pointer"
            @click="promptText = qp"
          >
            {{ qp }}
          </button>
        </div>
      </div>

      <!-- 历史消息列表 -->
      <div
        v-for="msg in projectsStore.messages"
        :key="msg.id"
        class="flex flex-col gap-1.5"
        :class="msg.role === 'user' ? 'items-end' : 'items-start'"
      >
        <div
          class="max-w-[92%] rounded-2xl px-3.5 py-2.5 text-xs leading-relaxed shadow-xs whitespace-pre-wrap"
          :class="
            msg.role === 'user'
              ? 'candy-gradient text-white rounded-br-sm'
              : 'border border-border/80 bg-background/80 text-foreground rounded-bl-sm'
          "
        >
          {{ msg.content }}
        </div>

        <!-- 折叠的 Agent 执行步骤回放 -->
        <div v-if="msg.steps && msg.steps.length > 0" class="w-full max-w-[94%]">
          <button
            type="button"
            class="flex items-center gap-1 text-[11px] text-muted-foreground hover:text-foreground cursor-pointer"
            @click="toggleMessageSteps(msg.id)"
          >
            <ChevronDown v-if="expandedSteps[msg.id]" class="h-3 w-3" />
            <ChevronRight v-else class="h-3 w-3" />
            <span>{{ t('studio.chat.stepsTitle') }} ({{ msg.steps.length }})</span>
          </button>
          <div
            v-if="expandedSteps[msg.id]"
            class="mt-1.5 space-y-1.5 rounded-xl border border-border/70 bg-muted/35 p-2.5"
          >
            <div v-for="step in msg.steps" :key="step.index" class="flex items-start gap-2 text-[11px]">
              <Eye v-if="step.kind === 'vision_review'" class="mt-0.5 h-3.5 w-3.5 shrink-0 text-purple-500" />
              <Wrench v-else-if="step.kind === 'tool_call'" class="mt-0.5 h-3.5 w-3.5 shrink-0 text-sky-500" />
              <AlertCircle v-else-if="!step.ok" class="mt-0.5 h-3.5 w-3.5 shrink-0 text-destructive" />
              <CheckCircle2 v-else class="mt-0.5 h-3.5 w-3.5 shrink-0 text-emerald-500" />
              <div class="min-w-0 flex-1">
                <div class="flex items-center justify-between gap-2">
                  <span class="font-medium">{{ step.title }}</span>
                  <span v-if="step.durationMs !== null" class="text-[10px] text-muted-foreground">
                    {{ step.durationMs }} ms
                  </span>
                </div>
                <p class="mt-0.5 max-h-24 overflow-y-auto break-all text-[10px] text-muted-foreground font-mono">
                  {{ step.detail }}
                </p>
              </div>
            </div>
          </div>
        </div>

        <span class="px-1 text-[10px] text-muted-foreground">
          {{ formatDateTime(msg.createdAt, locale) }}
        </span>
      </div>

      <!-- 实时 Agent 步骤流 -->
      <div
        v-if="agentStore.running"
        class="rounded-2xl border border-primary/35 bg-primary/5 p-3 space-y-2"
      >
        <div class="flex items-center justify-between gap-2">
          <div class="flex items-center gap-2 text-xs font-medium text-primary">
            <div class="h-3.5 w-3.5 animate-spin rounded-full border-2 border-primary border-t-transparent" />
            <span>{{ t('studio.chat.running') }}</span>
          </div>
          <Badge variant="default">{{ agentStore.liveSteps.length }}</Badge>
        </div>
        <div v-if="agentStore.liveSteps.length > 0" class="space-y-1.5 max-h-48 overflow-y-auto">
          <div v-for="step in agentStore.liveSteps" :key="step.index" class="flex items-start gap-2 text-[11px]">
            <CheckCircle2 v-if="step.ok" class="mt-0.5 h-3.5 w-3.5 shrink-0 text-emerald-500" />
            <AlertCircle v-else class="mt-0.5 h-3.5 w-3.5 shrink-0 text-destructive" />
            <div class="min-w-0 flex-1">
              <span class="font-medium">{{ step.title }}</span>
              <span v-if="step.durationMs !== null" class="ml-1.5 text-[10px] text-muted-foreground">
                ({{ step.durationMs }} ms)
              </span>
            </div>
          </div>
        </div>
      </div>

      <!-- 错误提示 -->
      <div
        v-if="agentStore.error"
        class="rounded-xl border border-destructive/30 bg-destructive/10 px-3 py-2 text-xs text-destructive"
      >
        {{ agentStore.error }}
      </div>
    </div>

    <!-- 底部输入区 -->
    <div class="border-t border-border/70 p-3">
      <div class="flex flex-col gap-2">
        <Textarea
          v-model="promptText"
          :rows="3"
          :disabled="agentStore.running"
          :placeholder="t('studio.chat.placeholder')"
          @keydown="onKeydown"
        />
        <div class="flex items-center justify-between gap-2">
          <span class="text-[11px] text-muted-foreground truncate">
            {{ settingsStore.defaultProvider ? settingsStore.defaultProvider.model : 'Sculta-Pipe' }}
          </span>
          <div class="flex items-center gap-1.5">
            <Button v-if="agentStore.running" variant="destructive" size="sm" @click="handleStop">
              <Square class="h-3.5 w-3.5" />
              <span>{{ t('studio.chat.stop') }}</span>
            </Button>
            <Button
              v-else
              variant="candy"
              size="sm"
              :disabled="!promptText.trim() || !hasProvider"
              @click="handleSend()"
            >
              <Send class="h-3.5 w-3.5" />
              <span>{{ t('studio.chat.send') }}</span>
            </Button>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { reactive, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import {
  KeyRound,
  Plus,
  Trash2,
  Edit3,
  CheckCircle2,
  PlugZap,
  ShieldCheck,
  Sparkles,
  Sun,
  Moon,
  Monitor,
  Sliders,
} from 'lucide-vue-next'
import Button from '@/components/ui/Button.vue'
import Card from '@/components/ui/Card.vue'
import Badge from '@/components/ui/Badge.vue'
import Input from '@/components/ui/Input.vue'
import Label from '@/components/ui/Label.vue'
import Switch from '@/components/ui/Switch.vue'
import Dialog from '@/components/ui/Dialog.vue'
import { useSettingsStore } from '@/stores/settings'
import { useThemeStore } from '@/stores/theme'
import { setAppLocale } from '@/locales'
import { LLM_PROVIDER_PRESETS, validateProviderInput, type ProviderPreset } from '@/lib/validators'
import type { LlmProviderConfig, UpsertLlmProviderInput } from '@/types'

const { t, locale } = useI18n()
const settingsStore = useSettingsStore()
const themeStore = useThemeStore()

const providerDialogOpen = ref(false)
const editingId = ref<string | null>(null)
const formErrors = ref<string[]>([])
const testResults = ref<Record<string, { ok: boolean; text: string }>>({})
const agentSavedTip = ref(false)

const form = reactive<UpsertLlmProviderInput>({
  id: null,
  name: '',
  protocol: 'openai-compatible',
  baseUrl: 'https://api.openai.com/v1',
  model: 'gpt-4o',
  temperature: 0.2,
  maxTokens: 4096,
  supportsVision: false,
  isDefault: false,
  apiKey: '',
})

const agentForm = reactive({ ...settingsStore.agentSettings })

function openCreateDialog(): void {
  editingId.value = null
  formErrors.value = []
  Object.assign(form, {
    id: null,
    name: '',
    protocol: 'openai-compatible',
    baseUrl: 'https://api.openai.com/v1',
    model: 'gpt-4o',
    temperature: 0.2,
    maxTokens: 4096,
    supportsVision: false,
    isDefault: settingsStore.providers.length === 0,
    apiKey: '',
  })
  providerDialogOpen.value = true
}

function openEditDialog(item: LlmProviderConfig): void {
  editingId.value = item.id
  formErrors.value = []
  Object.assign(form, {
    id: item.id,
    name: item.name,
    protocol: item.protocol,
    baseUrl: item.baseUrl,
    model: item.model,
    temperature: item.temperature,
    maxTokens: item.maxTokens,
    supportsVision: item.supportsVision,
    isDefault: item.isDefault,
    apiKey: '',
  })
  providerDialogOpen.value = true
}

function applyPreset(preset: ProviderPreset): void {
  form.name = preset.name
  form.protocol = preset.protocol
  form.baseUrl = preset.baseUrl
  form.model = preset.defaultModel
  form.supportsVision = preset.supportsVision
}

async function submitProvider(): Promise<void> {
  const errs = validateProviderInput(form)
  if (errs.length > 0) {
    formErrors.value = errs
    return
  }
  formErrors.value = []
  const payload: UpsertLlmProviderInput = {
    ...form,
    temperature: Number(form.temperature),
    maxTokens: Number(form.maxTokens),
    // 编辑时若 API Key 输入为空，传 undefined 以保留本地已保存的密钥
    apiKey: editingId.value && !form.apiKey?.trim() ? undefined : form.apiKey,
  }
  await settingsStore.saveProvider(payload)
  providerDialogOpen.value = false
}

async function handleDeleteProvider(item: LlmProviderConfig): Promise<void> {
  if (window.confirm(t('settings.llm.deleteConfirm', { name: item.name }))) {
    await settingsStore.removeProvider(item.id)
  }
}

async function handleTestProvider(item: LlmProviderConfig): Promise<void> {
  try {
    const res = await settingsStore.testProvider(item.id)
    testResults.value[item.id] = { ok: true, text: res }
  } catch (err) {
    testResults.value[item.id] = { ok: false, text: String(err) }
  }
}

async function handleSaveAgentSettings(): Promise<void> {
  const saved = await settingsStore.saveAgentSettings({
    maxRetries: Number(agentForm.maxRetries),
    evalTimeoutSecs: Number(agentForm.evalTimeoutSecs),
    strictManifold: agentForm.strictManifold,
    enableVisionReview: agentForm.enableVisionReview,
    defaultUnit: agentForm.defaultUnit,
  })
  Object.assign(agentForm, saved)
  agentSavedTip.value = true
  setTimeout(() => {
    agentSavedTip.value = false
  }, 2000)
}
</script>

<template>
  <div class="h-full w-full overflow-y-auto p-6">
    <div class="mx-auto max-w-4xl space-y-6">
      <div>
        <h1 class="text-xl font-bold tracking-tight">{{ t('settings.title') }}</h1>
        <p class="mt-0.5 text-xs text-muted-foreground">{{ t('settings.subtitle') }}</p>
      </div>

      <!-- 1. LLM 平台配置 -->
      <Card class="p-5 space-y-4">
        <div class="flex items-center justify-between gap-4">
          <div class="flex items-center gap-2">
            <KeyRound class="h-4.5 w-4.5 text-primary" />
            <h2 class="text-sm font-semibold">{{ t('settings.sections.llm') }}</h2>
          </div>
          <Button variant="candy" size="sm" @click="openCreateDialog">
            <Plus class="h-3.5 w-3.5" />
            <span>{{ t('settings.llm.add') }}</span>
          </Button>
        </div>

        <div
          v-if="settingsStore.providers.length === 0"
          class="rounded-xl border border-dashed border-border p-6 text-center text-xs text-muted-foreground"
        >
          {{ t('settings.llm.empty') }}
        </div>

        <div v-else class="space-y-2.5">
          <div
            v-for="item in settingsStore.providers"
            :key="item.id"
            class="rounded-xl border border-border/80 bg-background/60 p-3.5 space-y-2"
          >
            <div class="flex flex-wrap items-start justify-between gap-3">
              <div class="min-w-0">
                <div class="flex flex-wrap items-center gap-1.5">
                  <span class="text-sm font-semibold">{{ item.name }}</span>
                  <Badge v-if="item.isDefault" variant="default">{{ t('common.default') }}</Badge>
                  <Badge :variant="item.hasApiKey ? 'mint' : 'amber'">
                    {{ item.hasApiKey ? t('settings.llm.keySaved') : t('settings.llm.keyMissing') }}
                  </Badge>
                  <Badge v-if="item.supportsVision" variant="secondary">Vision</Badge>
                </div>
                <p class="mt-1 truncate text-xs text-muted-foreground font-mono">
                  {{ item.model }} · {{ item.baseUrl }}
                </p>
              </div>
              <div class="flex items-center gap-1.5">
                <Button
                  variant="outline"
                  size="sm"
                  class="h-7 gap-1 px-2 text-xs"
                  :disabled="settingsStore.testingProviderId === item.id"
                  @click="handleTestProvider(item)"
                >
                  <PlugZap class="h-3.5 w-3.5" />
                  <span>{{
                    settingsStore.testingProviderId === item.id
                      ? t('settings.llm.testing')
                      : t('settings.llm.test')
                  }}</span>
                </Button>
                <Button variant="ghost" size="icon" class="h-7 w-7" @click="openEditDialog(item)">
                  <Edit3 class="h-3.5 w-3.5" />
                </Button>
                <Button
                  variant="ghost"
                  size="icon"
                  class="h-7 w-7 text-muted-foreground hover:text-destructive"
                  @click="handleDeleteProvider(item)"
                >
                  <Trash2 class="h-3.5 w-3.5" />
                </Button>
              </div>
            </div>
            <div
              v-if="testResults[item.id]"
              class="rounded-lg px-2.5 py-1.5 text-[11px]"
              :class="
                testResults[item.id].ok
                  ? 'bg-emerald-500/10 text-emerald-600 dark:text-emerald-300'
                  : 'bg-destructive/10 text-destructive'
              "
            >
              {{ testResults[item.id].text }}
            </div>
          </div>
        </div>
      </Card>

      <!-- 2. Agent 建模参数 -->
      <Card class="p-5 space-y-4">
        <div class="flex items-center gap-2">
          <Sliders class="h-4.5 w-4.5 text-primary" />
          <h2 class="text-sm font-semibold">{{ t('settings.sections.agent') }}</h2>
        </div>

        <div class="grid grid-cols-1 gap-4 sm:grid-cols-3">
          <div class="space-y-1.5">
            <Label>{{ t('settings.agent.maxRetries') }}</Label>
            <Input v-model="agentForm.maxRetries" type="number" />
          </div>
          <div class="space-y-1.5">
            <Label>{{ t('settings.agent.evalTimeout') }}</Label>
            <Input v-model="agentForm.evalTimeoutSecs" type="number" />
          </div>
          <div class="space-y-1.5">
            <Label>{{ t('settings.agent.defaultUnit') }}</Label>
            <select
              v-model="agentForm.defaultUnit"
              class="flex h-9 w-full rounded-lg border border-input bg-background/70 px-3 text-sm focus:outline-none focus:ring-2 focus:ring-ring/50"
            >
              <option value="mm">mm（毫米）</option>
              <option value="cm">cm（厘米）</option>
              <option value="m">m（米）</option>
              <option value="in">in（英寸）</option>
            </select>
          </div>
        </div>

        <div class="space-y-3 pt-1">
          <div class="flex items-center justify-between gap-4 rounded-xl border border-border/60 bg-background/50 p-3">
            <div>
              <p class="text-xs font-medium">{{ t('settings.agent.strictManifold') }}</p>
              <p class="mt-0.5 text-[11px] text-muted-foreground">{{ t('settings.agent.strictManifoldDesc') }}</p>
            </div>
            <Switch v-model="agentForm.strictManifold" />
          </div>

          <div class="flex items-center justify-between gap-4 rounded-xl border border-border/60 bg-background/50 p-3">
            <div>
              <p class="text-xs font-medium">{{ t('settings.agent.enableVision') }}</p>
              <p class="mt-0.5 text-[11px] text-muted-foreground">{{ t('settings.agent.enableVisionDesc') }}</p>
            </div>
            <Switch v-model="agentForm.enableVisionReview" />
          </div>
        </div>

        <div class="flex items-center justify-end gap-3">
          <span v-if="agentSavedTip" class="inline-flex items-center gap-1 text-xs text-emerald-500">
            <CheckCircle2 class="h-3.5 w-3.5" />
            {{ t('settings.agent.saved') }}
          </span>
          <Button variant="default" size="sm" @click="handleSaveAgentSettings">
            {{ t('common.save') }}
          </Button>
        </div>
      </Card>

      <!-- 3. 外观与语言 -->
      <Card class="p-5 space-y-4">
        <div class="flex items-center gap-2">
          <Sparkles class="h-4.5 w-4.5 text-primary" />
          <h2 class="text-sm font-semibold">{{ t('settings.sections.appearance') }}</h2>
        </div>

        <div class="flex flex-wrap items-center justify-between gap-4 rounded-xl border border-border/60 bg-background/50 p-3.5">
          <div>
            <p class="text-xs font-medium">{{ t('settings.appearance.themeLabel') }}</p>
            <p class="mt-0.5 text-[11px] text-muted-foreground">{{ t('settings.appearance.themeDesc') }}</p>
          </div>
          <div class="flex items-center gap-1 rounded-xl border border-border bg-muted/40 p-1">
            <Button :variant="themeStore.mode === 'light' ? 'default' : 'ghost'" size="sm" class="h-7 gap-1 px-2.5 text-xs" @click="themeStore.setMode('light')">
              <Sun class="h-3.5 w-3.5" /> {{ t('theme.light') }}
            </Button>
            <Button :variant="themeStore.mode === 'dark' ? 'default' : 'ghost'" size="sm" class="h-7 gap-1 px-2.5 text-xs" @click="themeStore.setMode('dark')">
              <Moon class="h-3.5 w-3.5" /> {{ t('theme.dark') }}
            </Button>
            <Button :variant="themeStore.mode === 'system' ? 'default' : 'ghost'" size="sm" class="h-7 gap-1 px-2.5 text-xs" @click="themeStore.setMode('system')">
              <Monitor class="h-3.5 w-3.5" /> {{ t('theme.system') }}
            </Button>
          </div>
        </div>

        <div class="flex flex-wrap items-center justify-between gap-4 rounded-xl border border-border/60 bg-background/50 p-3.5">
          <div>
            <p class="text-xs font-medium">{{ t('settings.appearance.languageLabel') }}</p>
            <p class="mt-0.5 text-[11px] text-muted-foreground">{{ t('settings.appearance.languageDesc') }}</p>
          </div>
          <div class="flex items-center gap-1 rounded-xl border border-border bg-muted/40 p-1">
            <Button :variant="locale === 'zh-CN' ? 'default' : 'ghost'" size="sm" class="h-7 px-3 text-xs" @click="setAppLocale('zh-CN')">
              简体中文
            </Button>
            <Button :variant="locale === 'en-US' ? 'default' : 'ghost'" size="sm" class="h-7 px-3 text-xs" @click="setAppLocale('en-US')">
              English
            </Button>
          </div>
        </div>
      </Card>

      <!-- 4. 关于与开源协议 -->
      <Card class="p-5 space-y-3">
        <div class="flex items-center gap-2">
          <ShieldCheck class="h-4.5 w-4.5 text-emerald-500" />
          <h2 class="text-sm font-semibold">{{ t('settings.sections.about') }}</h2>
        </div>
        <div class="grid grid-cols-1 gap-3 sm:grid-cols-2 text-xs">
          <div class="rounded-xl border border-border/60 bg-background/50 p-3">
            <p class="font-semibold">{{ t('settings.about.licenseTitle') }}</p>
            <p class="mt-1 text-muted-foreground">{{ t('settings.about.licenseDesc') }}</p>
          </div>
          <div class="rounded-xl border border-border/60 bg-background/50 p-3">
            <p class="font-semibold">{{ t('settings.about.engineTitle') }}</p>
            <p class="mt-1 text-muted-foreground">{{ t('settings.about.engineDesc') }}</p>
          </div>
        </div>
        <div class="flex flex-wrap items-center gap-1.5 pt-1 text-[11px] text-muted-foreground">
          <span class="mr-1 font-medium text-foreground">{{ t('settings.about.targetsTitle') }}:</span>
          <Badge v-for="tgt in ['MSI', 'DMG', 'APP', 'AppImage', 'DEB', 'RPM', 'x64', 'ARM64']" :key="tgt" variant="outline">
            {{ tgt }}
          </Badge>
        </div>
      </Card>
    </div>

    <!-- 添加 / 编辑 LLM 配置弹窗 -->
    <Dialog
      v-model:open="providerDialogOpen"
      :title="editingId ? t('settings.llm.edit') : t('settings.llm.add')"
      class="max-w-xl"
    >
      <div class="space-y-4">
        <!-- 平台预设按钮 -->
        <div class="space-y-1.5">
          <Label>{{ t('settings.llm.presets') }}</Label>
          <div class="flex flex-wrap gap-1.5">
            <button
              v-for="preset in LLM_PROVIDER_PRESETS"
              :key="preset.id"
              type="button"
              class="rounded-full border border-border bg-background/60 px-2.5 py-1 text-[11px] transition-colors hover:border-primary/60 hover:bg-primary/8 cursor-pointer"
              @click="applyPreset(preset)"
            >
              {{ preset.name }}
            </button>
          </div>
        </div>

        <form class="space-y-3" @submit.prevent="submitProvider">
          <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
            <div class="space-y-1.5">
              <Label>{{ t('settings.llm.name') }}</Label>
              <Input v-model="form.name" placeholder="DeepSeek / OpenAI / Claude" />
            </div>
            <div class="space-y-1.5">
              <Label>{{ t('settings.llm.protocol') }}</Label>
              <select
                v-model="form.protocol"
                class="flex h-9 w-full rounded-lg border border-input bg-background/70 px-2.5 text-xs focus:outline-none focus:ring-2 focus:ring-ring/50"
              >
                <option value="openai-compatible">{{ t('settings.llm.protocolOpenai') }}</option>
                <option value="anthropic">{{ t('settings.llm.protocolAnthropic') }}</option>
                <option value="gemini">{{ t('settings.llm.protocolGemini') }}</option>
              </select>
            </div>
          </div>

          <div class="space-y-1.5">
            <Label>{{ t('settings.llm.baseUrl') }}</Label>
            <Input v-model="form.baseUrl" placeholder="https://api.openai.com/v1" />
          </div>

          <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
            <div class="space-y-1.5">
              <Label>{{ t('settings.llm.model') }}</Label>
              <Input v-model="form.model" placeholder="gpt-4o" />
            </div>
            <div class="space-y-1.5">
              <Label>{{ t('settings.llm.apiKey') }}</Label>
              <Input
                v-model="form.apiKey"
                type="password"
                :placeholder="editingId ? t('settings.llm.apiKeyKeepPlaceholder') : t('settings.llm.apiKeyPlaceholder')"
              />
            </div>
          </div>

          <div class="grid grid-cols-2 gap-3">
            <div class="space-y-1.5">
              <Label>{{ t('settings.llm.temperature') }}</Label>
              <Input v-model="form.temperature" type="number" />
            </div>
            <div class="space-y-1.5">
              <Label>{{ t('settings.llm.maxTokens') }}</Label>
              <Input v-model="form.maxTokens" type="number" />
            </div>
          </div>

          <div class="flex flex-wrap items-center justify-between gap-4 pt-1">
            <div class="flex items-center gap-2">
              <Switch v-model="form.supportsVision" />
              <Label>{{ t('settings.llm.supportsVision') }}</Label>
            </div>
            <div class="flex items-center gap-2">
              <Switch v-model="form.isDefault" />
              <Label>{{ t('settings.llm.setDefault') }}</Label>
            </div>
          </div>

          <div
            v-if="formErrors.length > 0"
            class="rounded-lg border border-destructive/30 bg-destructive/10 px-3 py-2 text-xs text-destructive space-y-0.5"
          >
            <p v-for="err in formErrors" :key="err">{{ t(err) }}</p>
          </div>

          <div class="flex justify-end gap-2 pt-2">
            <Button variant="outline" @click="providerDialogOpen = false">{{ t('common.cancel') }}</Button>
            <Button variant="candy" type="submit">{{ t('common.save') }}</Button>
          </div>
        </form>
      </div>
    </Dialog>
  </div>
</template>

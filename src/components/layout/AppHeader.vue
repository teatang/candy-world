<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import { Box, LayoutGrid, Settings, Sun, Moon, Monitor, Languages } from 'lucide-vue-next'
import { useThemeStore } from '@/stores/theme'
import { setAppLocale } from '@/locales'
import Button from '@/components/ui/Button.vue'
import type { LocaleCode } from '@/types'

const { t, locale } = useI18n()
const route = useRoute()
const router = useRouter()
const themeStore = useThemeStore()

const navItems = [
  { name: 'studio', path: '/studio', icon: Box, labelKey: 'nav.studio' },
  { name: 'gallery', path: '/gallery', icon: LayoutGrid, labelKey: 'nav.gallery' },
  { name: 'settings', path: '/settings', icon: Settings, labelKey: 'nav.settings' },
]

function toggleLocale(): void {
  const next: LocaleCode = locale.value === 'zh-CN' ? 'en-US' : 'zh-CN'
  setAppLocale(next)
}
</script>

<template>
  <header class="glass-panel sticky top-0 z-40 flex h-14 shrink-0 items-center justify-between border-b border-border/70 px-4">
    <!-- 品牌 Logo 与名称 -->
    <button
      type="button"
      class="flex items-center gap-2.5 text-left cursor-pointer group"
      @click="router.push('/studio')"
    >
      <div class="candy-gradient flex h-8 w-8 items-center justify-center rounded-xl shadow-md shadow-pink-500/20 transition-transform group-hover:scale-105">
        <div class="h-3.5 w-3.5 rounded-full border-[3px] border-white/95" />
      </div>
      <div class="flex items-baseline gap-1.5">
        <span class="candy-gradient-text text-base font-bold tracking-tight">
          {{ t('app.name') }}
        </span>
        <span class="hidden text-xs font-medium text-muted-foreground sm:inline">
          {{ t('app.subtitle') }}
        </span>
      </div>
    </button>

    <!-- 中间导航标签 -->
    <nav class="flex items-center gap-1 rounded-xl border border-border/60 bg-muted/45 p-1">
      <button
        v-for="item in navItems"
        :key="item.name"
        type="button"
        class="flex items-center gap-1.5 rounded-lg px-3 py-1.5 text-xs font-medium transition-all cursor-pointer"
        :class="
          route.name === item.name
            ? 'bg-background text-foreground shadow-sm'
            : 'text-muted-foreground hover:text-foreground'
        "
        @click="router.push(item.path)"
      >
        <component :is="item.icon" class="h-3.5 w-3.5" />
        <span>{{ t(item.labelKey) }}</span>
      </button>
    </nav>

    <!-- 右侧工具栏：主题切换 + 中英文切换 -->
    <div class="flex items-center gap-1.5">
      <Button
        variant="outline"
        size="sm"
        class="h-8 gap-1.5 px-2.5 text-xs"
        :title="t('theme.switch')"
        @click="themeStore.cycleMode()"
      >
        <Sun v-if="themeStore.mode === 'light'" class="h-3.5 w-3.5 text-amber-500" />
        <Moon v-else-if="themeStore.mode === 'dark'" class="h-3.5 w-3.5 text-indigo-400" />
        <Monitor v-else class="h-3.5 w-3.5 text-emerald-500" />
        <span class="hidden sm:inline">{{ t(`theme.${themeStore.mode}`) }}</span>
      </Button>

      <Button
        variant="outline"
        size="sm"
        class="h-8 gap-1.5 px-2.5 text-xs"
        :title="t('lang.switch')"
        @click="toggleLocale"
      >
        <Languages class="h-3.5 w-3.5" />
        <span>{{ locale === 'zh-CN' ? t('lang.en') : t('lang.zh') }}</span>
      </Button>
    </div>
  </header>
</template>

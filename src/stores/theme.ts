import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import type { ThemeMode } from '@/types'

const STORAGE_KEY = 'candy-world-theme'

/**
 * 主题状态管理：支持日间（light）、夜间（dark）与跟随系统（system）三态切换，
 * 并自动监听操作系统 `prefers-color-scheme` 变化。
 */
export const useThemeStore = defineStore('theme', () => {
  const mode = ref<ThemeMode>(loadStoredMode())
  const systemDark = ref<boolean>(getSystemPrefersDark())
  let mediaListenerAttached = false

  const resolvedTheme = computed<'light' | 'dark'>(() => {
    if (mode.value === 'system') {
      return systemDark.value ? 'dark' : 'light'
    }
    return mode.value
  })

  function loadStoredMode(): ThemeMode {
    if (typeof window === 'undefined') return 'system'
    const raw = window.localStorage.getItem(STORAGE_KEY)
    if (raw === 'light' || raw === 'dark' || raw === 'system') return raw
    return 'system'
  }

  function getSystemPrefersDark(): boolean {
    if (typeof window === 'undefined' || !window.matchMedia) return false
    return window.matchMedia('(prefers-color-scheme: dark)').matches
  }

  /** 将解析后的主题同步到 document.documentElement 的 classList */
  function applyTheme(): void {
    if (typeof document === 'undefined') return
    const root = document.documentElement
    if (resolvedTheme.value === 'dark') {
      root.classList.add('dark')
    } else {
      root.classList.remove('dark')
    }
  }

  /** 初始化主题并绑定系统配色变更监听 */
  function init(): void {
    systemDark.value = getSystemPrefersDark()
    applyTheme()
    if (!mediaListenerAttached && typeof window !== 'undefined' && window.matchMedia) {
      const mql = window.matchMedia('(prefers-color-scheme: dark)')
      mql.addEventListener('change', (e) => {
        systemDark.value = e.matches
        if (mode.value === 'system') applyTheme()
      })
      mediaListenerAttached = true
    }
  }

  /** 切换主题模式并持久化 */
  function setMode(next: ThemeMode): void {
    mode.value = next
    if (typeof window !== 'undefined') {
      window.localStorage.setItem(STORAGE_KEY, next)
    }
    applyTheme()
  }

  /** 循环切换：system -> light -> dark -> system */
  function cycleMode(): void {
    const order: ThemeMode[] = ['light', 'dark', 'system']
    const idx = order.indexOf(mode.value)
    setMode(order[(idx + 1) % order.length])
  }

  return {
    mode,
    systemDark,
    resolvedTheme,
    init,
    setMode,
    cycleMode,
    applyTheme,
  }
})

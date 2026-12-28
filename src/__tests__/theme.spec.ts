import { beforeEach, describe, expect, it } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { useThemeStore } from '@/stores/theme'

describe('useThemeStore 主题状态管理', () => {
  beforeEach(() => {
    window.localStorage.clear()
    document.documentElement.classList.remove('dark')
    setActivePinia(createPinia())
  })

  it('默认模式为跟随系统并可切换日间与夜间', () => {
    const store = useThemeStore()
    expect(store.mode).toBe('system')

    store.setMode('dark')
    expect(store.mode).toBe('dark')
    expect(store.resolvedTheme).toBe('dark')
    expect(document.documentElement.classList.contains('dark')).toBe(true)
    expect(window.localStorage.getItem('candy-world-theme')).toBe('dark')

    store.setMode('light')
    expect(store.resolvedTheme).toBe('light')
    expect(document.documentElement.classList.contains('dark')).toBe(false)
  })

  it('cycleMode 按 light -> dark -> system 循环切换', () => {
    const store = useThemeStore()
    store.setMode('light')
    store.cycleMode()
    expect(store.mode).toBe('dark')
    store.cycleMode()
    expect(store.mode).toBe('system')
    store.cycleMode()
    expect(store.mode).toBe('light')
  })
})

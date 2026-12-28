import { createI18n } from 'vue-i18n'
import zhCN from './zh-CN'
import enUS from './en-US'
import type { LocaleCode } from '@/types'

const STORAGE_KEY = 'candy-world-locale'

/** 读取持久化的语言偏好；未设置时根据浏览器语言自动选择 */
export function resolveInitialLocale(): LocaleCode {
  if (typeof window !== 'undefined') {
    const saved = window.localStorage.getItem(STORAGE_KEY)
    if (saved === 'zh-CN' || saved === 'en-US') return saved
    const browserLang = window.navigator.language || 'zh-CN'
    return browserLang.toLowerCase().startsWith('zh') ? 'zh-CN' : 'en-US'
  }
  return 'zh-CN'
}

export const i18n = createI18n({
  legacy: false,
  locale: resolveInitialLocale(),
  fallbackLocale: 'zh-CN',
  messages: {
    'zh-CN': zhCN,
    'en-US': enUS,
  },
})

/** 切换并持久化当前界面语言 */
export function setAppLocale(locale: LocaleCode): void {
  i18n.global.locale.value = locale
  if (typeof window !== 'undefined') {
    window.localStorage.setItem(STORAGE_KEY, locale)
    document.documentElement.lang = locale
  }
}

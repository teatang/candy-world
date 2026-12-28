import { describe, expect, it } from 'vitest'
import zhCN from '@/locales/zh-CN'
import enUS from '@/locales/en-US'

/** 递归提取嵌套对象的叶子键路径 */
function flattenKeys(obj: Record<string, unknown>, prefix = ''): string[] {
  const keys: string[] = []
  for (const [k, v] of Object.entries(obj)) {
    const path = prefix ? `${prefix}.${k}` : k
    if (v && typeof v === 'object' && !Array.isArray(v)) {
      keys.push(...flattenKeys(v as Record<string, unknown>, path))
    } else {
      keys.push(path)
    }
  }
  return keys.sort()
}

describe('i18n 中英文词条完整性校验', () => {
  it('zh-CN 与 en-US 拥有完全一致的键集合', () => {
    const zhKeys = flattenKeys(zhCN as unknown as Record<string, unknown>)
    const enKeys = flattenKeys(enUS as unknown as Record<string, unknown>)
    expect(zhKeys).toEqual(enKeys)
  })
})

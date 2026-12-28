import { describe, expect, it } from 'vitest'
import {
  LLM_PROVIDER_PRESETS,
  isValidBaseUrl,
  isValidProjectName,
  validateProviderInput,
} from '@/lib/validators'

describe('validators 表单校验工具', () => {
  it('isValidBaseUrl 仅接受 http/https 合法地址', () => {
    expect(isValidBaseUrl('https://api.openai.com/v1')).toBe(true)
    expect(isValidBaseUrl('http://localhost:11434/v1')).toBe(true)
    expect(isValidBaseUrl('ftp://example.com')).toBe(false)
    expect(isValidBaseUrl('not-a-url')).toBe(false)
  })

  it('validateProviderInput 正确检出缺失字段与越界参数', () => {
    const errors = validateProviderInput({
      name: '',
      protocol: 'openai-compatible',
      baseUrl: 'invalid-url',
      model: '',
      temperature: 3.5,
      maxTokens: 64,
      supportsVision: false,
      isDefault: false,
    })
    expect(errors).toContain('settings.validation.nameRequired')
    expect(errors).toContain('settings.validation.invalidBaseUrl')
    expect(errors).toContain('settings.validation.modelRequired')
    expect(errors).toContain('settings.validation.invalidTemperature')
    expect(errors).toContain('settings.validation.invalidMaxTokens')
  })

  it('所有内置 LLM 预设均通过表单校验', () => {
    for (const preset of LLM_PROVIDER_PRESETS) {
      const errors = validateProviderInput({
        name: preset.name,
        protocol: preset.protocol,
        baseUrl: preset.baseUrl,
        model: preset.defaultModel,
        temperature: 0.2,
        maxTokens: 4096,
        supportsVision: preset.supportsVision,
        isDefault: false,
      })
      expect(errors).toEqual([])
    }
  })

  it('isValidProjectName 校验项目名称长度边界', () => {
    expect(isValidProjectName('')).toBe(false)
    expect(isValidProjectName('   ')).toBe(false)
    expect(isValidProjectName('草莓糖霜甜甜圈')).toBe(true)
    expect(isValidProjectName('a'.repeat(81))).toBe(false)
  })
})

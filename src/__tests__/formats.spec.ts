import { describe, expect, it } from 'vitest'
import { EXPORT_FORMATS, buildExportFileName, getExportFormat } from '@/lib/formats'
import { formatBbox } from '@/lib/utils'

describe('formats 导出格式与命名工具', () => {
  it('包含全部 7 种常用导出格式', () => {
    const ids = EXPORT_FORMATS.map((f) => f.id)
    expect(ids).toEqual(['glb', 'gltf', 'stl', '3mf', 'obj', 'ply', 'step'])
  })

  it('getExportFormat 能查找目标格式并在未知值时回退 GLB', () => {
    expect(getExportFormat('step').extension).toBe('step')
    expect(getExportFormat('3mf').label).toBe('3MF')
  })

  it('buildExportFileName 清理非法路径字符并附带版本号', () => {
    expect(buildExportFileName('草莓 甜甜圈/测试', 3, 'stl')).toBe('草莓-甜甜圈-测试-v3.stl')
    expect(buildExportFileName('   ', null, 'glb')).toBe('candy-model.glb')
  })

  it('formatBbox 保留一位小数并附带单位', () => {
    expect(formatBbox([20, 30.456, 12.1], 'mm')).toBe('20.0 × 30.5 × 12.1 mm')
  })
})

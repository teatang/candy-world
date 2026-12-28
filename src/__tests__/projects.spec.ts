import { beforeEach, describe, expect, it } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { useProjectsStore } from '@/stores/projects'
import type { EvalResultPayload } from '@/types'

describe('useProjectsStore 项目与版本状态管理', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
  })

  it('applyEvalResult 更新激活版本、代码与 GLB 预览数据', () => {
    const store = useProjectsStore()
    store.projects = [
      {
        id: 'proj-1',
        name: '糖果盒',
        description: '',
        currentCode: '',
        activeVersionId: null,
        createdAt: '2026-12-28T10:00:00Z',
        updatedAt: '2026-12-28T10:00:00Z',
      },
    ]
    store.activeProject = { ...store.projects[0] }

    const payload: EvalResultPayload = {
      version: {
        id: 'ver-1',
        projectId: 'proj-1',
        versionNumber: 1,
        summary: '初始盒体',
        code: 'b = box(20, 20, 10)',
        metrics: {
          partCount: 1,
          verts: 8,
          faces: 6,
          tris: 12,
          watertight: true,
          nonManifoldEdges: 0,
          boundaryEdges: 0,
          volume: 4000,
          surfaceArea: 1600,
          bboxSize: [20, 20, 10],
          bboxMin: [-10, -10, -5],
          bboxMax: [10, 10, 5],
          observationText: 'ok',
          elapsedMs: 3.1,
          warnings: [],
        },
        glbRelPath: 'models/proj-1/ver-1.glb',
        createdAt: '2026-12-28T10:01:00Z',
      },
      glbBase64: 'Z2xURg==',
    }

    store.applyEvalResult(payload)

    expect(store.versions).toHaveLength(1)
    expect(store.activeVersion?.id).toBe('ver-1')
    expect(store.activeProject?.activeVersionId).toBe('ver-1')
    expect(store.draftCode).toBe('b = box(20, 20, 10)')
    expect(store.activeGlbBase64).toBe('Z2xURg==')
  })
})

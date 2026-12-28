import type { ExportFormatId, ExportFormatInfo } from '@/types'

/**
 * Candy World 支持的常用 3D 模型导出格式元数据
 * 底层直接复用 Sculta 的零依赖多格式导出内核
 */
export const EXPORT_FORMATS: ExportFormatInfo[] = [
  {
    id: 'glb',
    label: 'GLB',
    extension: 'glb',
    badgeZh: '网页 / 通用推荐',
    badgeEn: 'Web / General',
    descZh: '包含 PBR 材质与层级节点的紧凑二进制 glTF 2.0 文件，适合网页预览、Blender 与 Unity。',
    descEn: 'Compact binary glTF 2.0 with PBR materials and hierarchy for Web, Blender, and Unity.',
  },
  {
    id: 'gltf',
    label: 'GLTF',
    extension: 'gltf',
    badgeZh: 'JSON 开放标准',
    badgeEn: 'Open JSON',
    descZh: '可读性高的 JSON 格式 glTF 2.0，便于调试场景节点与跨引擎集成。',
    descEn: 'Human-readable JSON glTF 2.0 ideal for inspection and pipeline integration.',
  },
  {
    id: 'stl',
    label: 'STL',
    extension: 'stl',
    badgeZh: '3D 打印推荐',
    badgeEn: '3D Printing',
    descZh: '二进制三角网格标准格式，兼容所有主流切片软件（OrcaSlicer、PrusaSlicer、Cura）。',
    descEn: 'Binary triangle mesh compatible with all major 3D printing slicers.',
  },
  {
    id: '3mf',
    label: '3MF',
    extension: '3mf',
    badgeZh: '新一代打印格式',
    badgeEn: 'Modern Printing',
    descZh: '保留单位、多部件与水密信息的现代 3D 打印容器格式。',
    descEn: 'Modern manufacturing format preserving units, multi-part metadata, and manifold solids.',
  },
  {
    id: 'obj',
    label: 'OBJ',
    extension: 'obj',
    badgeZh: '经典交换格式',
    badgeEn: 'Classic Exchange',
    descZh: '通用多边形网格格式，几乎被所有 3D DCC 软件原生支持。',
    descEn: 'Universal polygon mesh format supported across virtually all DCC tools.',
  },
  {
    id: 'ply',
    label: 'PLY',
    extension: 'ply',
    badgeZh: '几何研究',
    badgeEn: 'Geometry Research',
    descZh: '多边形文件格式，常用于点云、网格分析与学术工具链。',
    descEn: 'Polygon File Format popular for mesh processing and scientific tools.',
  },
  {
    id: 'step',
    label: 'STEP',
    extension: 'step',
    badgeZh: 'CAD 工程推荐',
    badgeEn: 'CAD / Engineering',
    descZh: 'AP214 边界表示工程交换格式，可导入 Fusion 360、FreeCAD、SolidWorks 等 CAD 工具。',
    descEn: 'Analytic B-Rep AP214 format compatible with Fusion 360, FreeCAD, and SolidWorks.',
  },
]

/** 按格式 ID 查找导出元数据 */
export function getExportFormat(id: ExportFormatId): ExportFormatInfo {
  return EXPORT_FORMATS.find((item) => item.id === id) ?? EXPORT_FORMATS[0]
}

/** 构造安全的默认导出文件名 */
export function buildExportFileName(projectName: string, versionNumber: number | null, format: ExportFormatId): string {
  const safeBase = projectName
    .trim()
    .replace(/[\\/:*?"<>|\s]+/g, '-')
    .replace(/-+/g, '-')
    .replace(/^-|-$/g, '') || 'candy-model'
  const suffix = versionNumber !== null ? `-v${versionNumber}` : ''
  return `${safeBase}${suffix}.${format}`
}

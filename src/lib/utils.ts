import { type ClassValue, clsx } from 'clsx'
import { twMerge } from 'tailwind-merge'

/**
 * shadcn-vue 标准样式类名合并工具：安全合并条件类名并解决 Tailwind 冲突
 */
export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs))
}

/**
 * 将 Base64 字符串解码为二进制 GLB Blob URL，供 Three.js / TresJS 加载
 */
export function base64ToGlbUrl(base64: string): string {
  const binary = atob(base64)
  const len = binary.length
  const bytes = new Uint8Array(len)
  for (let i = 0; i < len; i++) {
    bytes[i] = binary.charCodeAt(i)
  }
  const blob = new Blob([bytes], { type: 'model/gltf-binary' })
  return URL.createObjectURL(blob)
}

/**
 * 格式化时间字符串为简洁的本地展示格式
 */
export function formatDateTime(iso: string, locale: string): string {
  const date = new Date(iso)
  if (Number.isNaN(date.getTime())) return iso
  return new Intl.DateTimeFormat(locale, {
    month: '2-digit',
    day: '2-digit',
    hour: '2-digit',
    minute: '2-digit',
  }).format(date)
}

/**
 * 格式化模型包围盒尺寸显示
 */
export function formatBbox(size: [number, number, number], unit = 'mm'): string {
  return `${size[0].toFixed(1)} × ${size[1].toFixed(1)} × ${size[2].toFixed(1)} ${unit}`
}

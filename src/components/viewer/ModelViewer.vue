<script setup lang="ts">
import { computed, onBeforeUnmount, ref, shallowRef, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { TresCanvas } from '@tresjs/core'
import { OrbitControls } from '@tresjs/cientos'
import * as THREE from 'three'
import { GLTFLoader } from 'three/examples/jsm/loaders/GLTFLoader.js'
import {
  Box,
  Download,
  Grid3x3,
  Orbit,
  RotateCcw,
  Sparkles,
  Sun,
  Layers,
} from 'lucide-vue-next'
import Button from '@/components/ui/Button.vue'
import Badge from '@/components/ui/Badge.vue'
import { useThemeStore } from '@/stores/theme'
import { base64ToGlbUrl, formatBbox } from '@/lib/utils'
import type { LightingPreset, ModelMetrics } from '@/types'

const props = defineProps<{
  glbBase64: string | null
  metrics: ModelMetrics | null
  unit?: string
  loading?: boolean
}>()

const emit = defineEmits<{
  (e: 'export'): void
}>()

const { t } = useI18n()
const themeStore = useThemeStore()

const showGrid = ref(true)
const wireframe = ref(false)
const autoRotate = ref(false)
const lightingPreset = ref<LightingPreset>('candy')
const parsing = ref(false)
const cameraPosition = ref<[number, number, number]>([4.5, 3.6, 5.2])
const modelGroup = shallowRef<THREE.Group | null>(null)

let activeBlobUrl: string | null = null
const loader = new GLTFLoader()

// 根据主题与光照预设动态计算画布背景色与灯光颜色
const canvasBg = computed(() => {
  if (lightingPreset.value === 'night' || themeStore.resolvedTheme === 'dark') {
    return '#131020'
  }
  if (lightingPreset.value === 'candy') {
    return '#fbf4f8'
  }
  return '#f4f6fa'
})

const gridColors = computed<[string, string]>(() => {
  if (lightingPreset.value === 'night' || themeStore.resolvedTheme === 'dark') {
    return ['#53467e', '#2c2544']
  }
  return ['#d9a6c3', '#e8dbe6']
})

const lightConfig = computed(() => {
  if (lightingPreset.value === 'candy') {
    return { ambient: 0.78, keyColor: '#fff5fa', keyIntensity: 1.9, rimColor: '#5eead4', rimIntensity: 1.1 }
  }
  if (lightingPreset.value === 'night') {
    return { ambient: 0.45, keyColor: '#c4b5fd', keyIntensity: 1.8, rimColor: '#ff7dad', rimIntensity: 1.3 }
  }
  return { ambient: 0.85, keyColor: '#ffffff', keyIntensity: 2.0, rimColor: '#dbeafe', rimIntensity: 0.9 }
})

/** 释放旧的 Three.js 场景资源，防止切换模型时显存泄漏 */
function disposeModel(obj: THREE.Object3D | null): void {
  if (!obj) return
  obj.traverse((child) => {
    if (child instanceof THREE.Mesh) {
      child.geometry.dispose()
      const mats = Array.isArray(child.material) ? child.material : [child.material]
      mats.forEach((m) => m.dispose())
    }
  })
}

/** 切换线框渲染模式 */
function applyWireframe(obj: THREE.Object3D | null, enabled: boolean): void {
  if (!obj) return
  obj.traverse((child) => {
    if (child instanceof THREE.Mesh) {
      const mats = Array.isArray(child.material) ? child.material : [child.material]
      mats.forEach((m) => {
        if ('wireframe' in m) {
          ;(m as THREE.MeshStandardMaterial).wireframe = enabled
        }
      })
    }
  })
}

/** 居中模型并自适应计算理想相机距离 */
function fitModelAndCamera(group: THREE.Group): void {
  const box = new THREE.Box3().setFromObject(group)
  if (box.isEmpty()) return
  const center = box.getCenter(new THREE.Vector3())
  const size = box.getSize(new THREE.Vector3())
  const maxDim = Math.max(size.x, size.y, size.z, 0.001)

  // 将模型水平居中、底部贴合 Y=0 地面网格
  const targetScale = 2.6 / maxDim
  group.scale.setScalar(targetScale)
  group.position.set(
    -center.x * targetScale,
    -box.min.y * targetScale,
    -center.z * targetScale,
  )
  cameraPosition.value = [3.8, 2.8, 4.2]
}

function loadFromBase64(base64: string | null): void {
  if (activeBlobUrl) {
    URL.revokeObjectURL(activeBlobUrl)
    activeBlobUrl = null
  }
  if (modelGroup.value) {
    disposeModel(modelGroup.value)
    modelGroup.value = null
  }
  if (!base64) return

  parsing.value = true
  try {
    activeBlobUrl = base64ToGlbUrl(base64)
    loader.load(
      activeBlobUrl,
      (gltf) => {
        const sceneRoot = gltf.scene
        fitModelAndCamera(sceneRoot)
        applyWireframe(sceneRoot, wireframe.value)
        modelGroup.value = sceneRoot
        parsing.value = false
      },
      undefined,
      () => {
        parsing.value = false
      },
    )
  } catch {
    parsing.value = false
  }
}

function resetCamera(): void {
  cameraPosition.value = [3.8, 2.8, 4.2]
}

function cycleLighting(): void {
  const order: LightingPreset[] = ['candy', 'studio', 'night']
  lightingPreset.value = order[(order.indexOf(lightingPreset.value) + 1) % order.length]
}

watch(() => props.glbBase64, loadFromBase64, { immediate: true })
watch(wireframe, (enabled) => applyWireframe(modelGroup.value, enabled))

onBeforeUnmount(() => {
  if (activeBlobUrl) URL.revokeObjectURL(activeBlobUrl)
  disposeModel(modelGroup.value)
})
</script>

<template>
  <div class="relative flex h-full w-full flex-col overflow-hidden rounded-2xl border border-border/80 bg-card shadow-sm">
    <!-- 顶部悬浮工具栏 -->
    <div class="pointer-events-none absolute inset-x-3 top-3 z-20 flex items-center justify-between gap-2">
      <div class="pointer-events-auto flex items-center gap-1 rounded-xl border border-border/70 bg-background/80 p-1 shadow-sm backdrop-blur-md">
        <Button
          :variant="showGrid ? 'secondary' : 'ghost'"
          size="sm"
          class="h-7 gap-1 px-2 text-xs"
          @click="showGrid = !showGrid"
        >
          <Grid3x3 class="h-3.5 w-3.5" />
          <span class="hidden md:inline">{{ t('studio.viewer.grid') }}</span>
        </Button>
        <Button
          :variant="wireframe ? 'secondary' : 'ghost'"
          size="sm"
          class="h-7 gap-1 px-2 text-xs"
          @click="wireframe = !wireframe"
        >
          <Layers class="h-3.5 w-3.5" />
          <span class="hidden md:inline">{{ t('studio.viewer.wireframe') }}</span>
        </Button>
        <Button
          :variant="autoRotate ? 'secondary' : 'ghost'"
          size="sm"
          class="h-7 gap-1 px-2 text-xs"
          @click="autoRotate = !autoRotate"
        >
          <Orbit class="h-3.5 w-3.5" />
          <span class="hidden md:inline">{{ t('studio.viewer.autoRotate') }}</span>
        </Button>
        <Button variant="ghost" size="sm" class="h-7 gap-1 px-2 text-xs" @click="cycleLighting">
          <Sparkles v-if="lightingPreset === 'candy'" class="h-3.5 w-3.5 text-pink-500" />
          <Sun v-else class="h-3.5 w-3.5 text-amber-500" />
          <span class="hidden md:inline">{{
            t(`studio.viewer.lighting${lightingPreset.charAt(0).toUpperCase()}${lightingPreset.slice(1)}`)
          }}</span>
        </Button>
        <Button variant="ghost" size="sm" class="h-7 gap-1 px-2 text-xs" @click="resetCamera">
          <RotateCcw class="h-3.5 w-3.5" />
          <span class="hidden md:inline">{{ t('studio.viewer.resetCamera') }}</span>
        </Button>
      </div>

      <Button
        variant="candy"
        size="sm"
        class="pointer-events-auto h-8 gap-1.5 px-3 text-xs"
        :disabled="!glbBase64"
        @click="emit('export')"
      >
        <Download class="h-3.5 w-3.5" />
        <span>{{ t('studio.viewer.export') }}</span>
      </Button>
    </div>

    <!-- TresJS 实时 3D 视口 -->
    <div class="relative flex-1 min-h-0">
      <TresCanvas :clear-color="canvasBg" :shadows="true" class="h-full w-full">
        <TresPerspectiveCamera :position="cameraPosition" :fov="42" :look-at="[0, 0.8, 0]" />
        <OrbitControls
          :enable-damping="true"
          :auto-rotate="autoRotate"
          :auto-rotate-speed="1.8"
          :target="[0, 0.8, 0]"
        />

        <!-- 糖果影棚三点布光 -->
        <TresAmbientLight :intensity="lightConfig.ambient" />
        <TresDirectionalLight
          :position="[6, 10, 7]"
          :color="lightConfig.keyColor"
          :intensity="lightConfig.keyIntensity"
          :cast-shadow="true"
        />
        <TresDirectionalLight
          :position="[-6, 4, -5]"
          :color="lightConfig.rimColor"
          :intensity="lightConfig.rimIntensity"
        />
        <TresHemisphereLight :args="['#fff8fc', '#4a3d6b', 0.55]" />

        <TresGridHelper v-if="showGrid" :args="[10, 20, gridColors[0], gridColors[1]]" />
        <primitive v-if="modelGroup" :object="modelGroup" />
      </TresCanvas>

      <!-- 空状态引导遮罩 -->
      <div
        v-if="!glbBase64 && !loading && !parsing"
        class="pointer-events-none absolute inset-0 flex flex-col items-center justify-center p-6 text-center"
      >
        <div class="candy-gradient mb-4 flex h-14 w-14 items-center justify-center rounded-2xl shadow-lg shadow-pink-500/20">
          <Box class="h-7 w-7 text-white" />
        </div>
        <h3 class="text-base font-semibold">{{ t('studio.viewer.emptyTitle') }}</h3>
        <p class="mt-1.5 max-w-xs text-xs text-muted-foreground">
          {{ t('studio.viewer.emptyDesc') }}
        </p>
      </div>

      <!-- 加载中浮层 -->
      <div
        v-if="loading || parsing"
        class="pointer-events-none absolute inset-0 flex items-center justify-center bg-background/30 backdrop-blur-[2px]"
      >
        <div class="glass-panel flex items-center gap-2.5 rounded-full border border-border px-4 py-2 text-xs font-medium shadow-lg">
          <div class="h-3.5 w-3.5 animate-spin rounded-full border-2 border-primary border-t-transparent" />
          <span>{{ t('studio.viewer.loadingGlb') }}</span>
        </div>
      </div>
    </div>

    <!-- 底部几何与拓扑信息 HUD -->
    <div
      v-if="metrics"
      class="pointer-events-none absolute bottom-3 inset-x-3 z-20 flex flex-wrap items-center justify-between gap-2"
    >
      <div class="pointer-events-auto flex flex-wrap items-center gap-2 rounded-xl border border-border/70 bg-background/82 px-3 py-1.5 text-[11px] shadow-sm backdrop-blur-md">
        <Badge :variant="metrics.watertight ? 'mint' : 'amber'">
          {{ metrics.watertight ? t('studio.viewer.metrics.watertight') : t('studio.viewer.metrics.open') }}
        </Badge>
        <span class="text-muted-foreground">
          {{ t('studio.viewer.metrics.parts') }}: <strong class="text-foreground">{{ metrics.partCount }}</strong>
        </span>
        <span class="text-muted-foreground">
          {{ t('studio.viewer.metrics.verts') }}: <strong class="text-foreground">{{ metrics.verts.toLocaleString() }}</strong>
        </span>
        <span class="text-muted-foreground">
          {{ t('studio.viewer.metrics.faces') }}: <strong class="text-foreground">{{ metrics.faces.toLocaleString() }}</strong>
        </span>
        <span class="hidden text-muted-foreground sm:inline">
          {{ t('studio.viewer.metrics.size') }}: <strong class="text-foreground">{{ formatBbox(metrics.bboxSize, unit || 'mm') }}</strong>
        </span>
        <span class="hidden text-muted-foreground md:inline">
          {{ t('studio.viewer.metrics.time') }}: <strong class="text-foreground">{{ metrics.elapsedMs.toFixed(1) }} ms</strong>
        </span>
      </div>
    </div>
  </div>
</template>

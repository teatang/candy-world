<script setup lang="ts">
import { cn } from '@/lib/utils'

const props = defineProps<{
  class?: string
}>()
</script>

<template>
  <div :class="cn('glass-panel rounded-2xl border border-border/80 shadow-sm text-card-foreground', props.class)">
    <slot />
  </div>
</template>

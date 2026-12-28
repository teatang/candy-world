<script setup lang="ts">
import { cn } from '@/lib/utils'

const props = defineProps<{
  class?: string
}>()
</script>

<template>
  <label :class="cn('text-xs font-medium text-foreground/90 leading-none select-none', props.class)">
    <slot />
  </label>
</template>

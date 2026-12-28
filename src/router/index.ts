import { createRouter, createWebHashHistory } from 'vue-router'
import StudioView from '@/views/StudioView.vue'
import GalleryView from '@/views/GalleryView.vue'
import SettingsView from '@/views/SettingsView.vue'

/**
 * 桌面端使用 Hash 路由，确保 Tauri 打包后的本地协议下刷新和跳转完全稳定。
 */
export const router = createRouter({
  history: createWebHashHistory(),
  routes: [
    {
      path: '/',
      redirect: '/studio',
    },
    {
      path: '/studio/:projectId?',
      name: 'studio',
      component: StudioView,
    },
    {
      path: '/gallery',
      name: 'gallery',
      component: GalleryView,
    },
    {
      path: '/settings',
      name: 'settings',
      component: SettingsView,
    },
  ],
})

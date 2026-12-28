import { createApp } from 'vue'
import { createPinia } from 'pinia'
import App from './App.vue'
import { router } from './router'
import { i18n } from './locales'
import { useThemeStore } from './stores/theme'
import './style.css'

const app = createApp(App)
const pinia = createPinia()

app.use(pinia)
app.use(router)
app.use(i18n)

// 在挂载前应用主题，避免亮暗切换首帧闪烁
useThemeStore().init()
document.documentElement.lang = i18n.global.locale.value

app.mount('#app')

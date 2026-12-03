import { createApp } from 'vue'
import { createPinia } from 'pinia'
import App from './App.vue'

const app = createApp(App)
const pinia = createPinia()

app.use(pinia)
app.mount('#app')

// Register Tauri commands globally
if (window.__TAURI__) {
  window.__TAURI__.invoke('get_supported_formats', (formats) => {
    // Update supported formats from Rust backend
  })
}

import { invoke } from '@tauri-apps/api/core'
import { defineStore } from 'pinia'

export const useVoiceStore = defineStore('voice', {
  state: () => ({
    supportedFormats: ['wav', 'mp3', 'flac', 'm4a', 'ogg', 'opus', 'aiff'],
    projects: [],
  }),

  getters: {
    projectCount: (state) => state.projects.length,
  },

  actions: {
    async loadSupportedFormats() {
      try {
        this.supportedFormats = await invoke('get_supported_formats')
      } catch (error) {
        console.warn('Failed to load supported formats:', error)
      }
    },

    addProject(project) {
      this.projects.unshift(project)
    },

    removeProject(id) {
      this.projects = this.projects.filter((project) => project.id !== id)
    },

    clearProjects() {
      this.projects = []
    },
  },
})

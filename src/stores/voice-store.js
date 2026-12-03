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
    addProject(project) {
      this.projects.unshift(project)
    },
    
    removeProject(id) {
      this.projects = this.projects.filter(p => p.id !== id)
    },
    
    clearProjects() {
      this.projects = []
    },
  },
})

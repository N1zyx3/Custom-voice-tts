<script setup>
import { ref, computed } from 'vue'
import { useVoiceStore } from './stores/voice-store'

const voiceStore = useVoiceStore()

const text = ref('')
const refAudioPath = ref('')
const refText = ref('')
const isProcessing = ref(false)
const outputAudioPath = ref('')
const projects = ref([])
const supportedFormats = computed(() => voiceStore.supportedFormats)

// Handle synthesis
async function handleSynthesize() {
  if (!text.value.trim()) {
    alert('Please enter text to synthesize')
    return
  }
  
  if (!refAudioPath.value) {
    alert('Please select reference audio file')
    return
  }
  
  if (!refText.value.trim()) {
    alert('Please enter reference text')
    return
  }
  
  isProcessing.value = true
  
  try {
    const result = await window.__TAURI__.fs.writeTextFile(
      'input.txt',
      text.value
    )
    
    // Call Rust backend for synthesis
    const response = await window.__TAURI__.invoke('synthesize', {
      text: text.value,
      ref_audio_path: refAudioPath.value,
      ref_text: refText.value
    })
    
    outputAudioPath.value = response.output_path
  } catch (error) {
    console.error('Synthesis failed:', error)
    alert('Synthesis failed. Please check the logs.')
  } finally {
    isProcessing.value = false
  }
}

// Load projects on init
async function loadProjects() {
  try {
    projects.value = await window.__TAURI__.invoke('load_projects')
  } catch (error) {
    console.error('Failed to load projects:', error)
  }
}

onMounted(() => {
  loadProjects()
})
</script>

<template>
  <div class="app">
    <header class="header">
      <h1>Custom Voice TTS</h1>
      <p>Create custom voice clones with AI</p>
    </header>

    <main class="main">
      <!-- Synthesis Section -->
      <section class="synthesis-section">
        <div class="card">
          <h2>Synthesize Speech</h2>
          
          <div class="form-group">
            <label for="text-input">Text to Speak</label>
            <textarea
              id="text-input"
              v-model="text"
              rows="6"
              placeholder="Enter the text you want to synthesize..."
            ></textarea>
          </div>

          <div class="form-group">
            <label for="ref-audio">Reference Audio File</label>
            <input
              type="file"
              id="ref-audio"
              accept=".wav,.mp3,.flac,.m4a,.ogg,.opus,.aiff"
              @change="(e) => refAudioPath.value = e.target.files[0]?.path || ''"
            />
            <small>Supported formats: {{ supportedFormats.join(', ') }}</small>
          </div>

          <div class="form-group">
            <label for="ref-text">Reference Text</label>
            <textarea
              id="ref-text"
              v-model="refText"
              rows="3"
              placeholder="Enter the text that was spoken in the reference audio..."
            ></textarea>
          </div>

          <button @click="handleSynthesize" :disabled="isProcessing">
            {{ isProcessing ? 'Generating...' : 'Generate Voice' }}
          </button>
        </div>

        <!-- Output Section -->
        <div v-if="outputAudioPath" class="output-section">
          <h3>Result</h3>
          <p>Generated: {{ outputAudioPath }}</p>
          <audio :src="outputAudioPath" controls></audio>
          
          <div class="export-buttons">
            <button @click="exportAudio('mp3')">Export as MP3</button>
            <button @click="exportAudio('wav')">Export as WAV</button>
          </div>
        </div>
      </section>

      <!-- Projects Section -->
      <section class="projects-section">
        <h2>My Projects</h2>
        
        <div class="projects-grid">
          <div v-for="project in projects" :key="project.id" class="project-card">
            <h4>{{ project.name }}</h4>
            <p>{{ truncateText(project.text_preview, 50) }}</p>
            <small>{{ formatDate(project.created_at) }}</small>
          </div>
        </div>
      </section>
    </main>
  </div>
</template>

<style>
* {
  margin: 0;
  padding: 0;
  box-sizing: border-box;
}

body {
  font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
  background: #f5f7fa;
  color: #333;
}

.app {
  min-height: 100vh;
}

.header {
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
  color: white;
  padding: 2rem;
  text-align: center;
}

.main {
  max-width: 1200px;
  margin: 0 auto;
  padding: 2rem;
}

.synthesis-section, .projects-section {
  margin-bottom: 3rem;
}

.card {
  background: white;
  border-radius: 12px;
  padding: 2rem;
  box-shadow: 0 4px 6px rgba(0, 0, 0, 0.1);
}

.form-group {
  margin-bottom: 1.5rem;
}

label {
  display: block;
  font-weight: 600;
  margin-bottom: 0.5rem;
  color: #555;
}

textarea, input[type="file"] {
  width: 100%;
  padding: 0.75rem;
  border: 2px solid #e0e0e0;
  border-radius: 8px;
  font-size: 1rem;
}

textarea:focus, input:focus {
  outline: none;
  border-color: #667eea;
}

button {
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
  color: white;
  padding: 0.875rem 2rem;
  border: none;
  border-radius: 8px;
  font-size: 1rem;
  font-weight: 600;
  cursor: pointer;
  transition: transform 0.2s;
}

button:hover:not(:disabled) {
  transform: translateY(-2px);
}

button:disabled {
  opacity: 0.6;
  cursor: not-allowed;
}

.output-section {
  margin-top: 2rem;
  padding: 1.5rem;
  background: #f8f9fa;
  border-radius: 8px;
}

.export-buttons {
  display: flex;
  gap: 1rem;
  margin-top: 1rem;
}

.projects-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(300px, 1fr));
  gap: 1.5rem;
}

.project-card {
  background: white;
  padding: 1.5rem;
  border-radius: 8px;
  box-shadow: 0 2px 4px rgba(0, 0, 0, 0.1);
}

.truncate-text {
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}

small {
  color: #888;
  font-size: 0.875rem;
}
</style>

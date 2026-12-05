<script setup>
import { computed, onMounted, ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { open, save } from '@tauri-apps/plugin-dialog'
import { useVoiceStore } from './stores/voice-store'

const voiceStore = useVoiceStore()

const text = ref('')
const refAudioPath = ref('')
const refText = ref('')
const projectName = ref('')
const isProcessing = ref(false)
const outputAudioPath = ref('')
const audioUrl = ref('')
const projects = ref([])
const statusMessage = ref('')
const errorMessage = ref('')

const supportedFormats = computed(() => voiceStore.supportedFormats)

const refAudioName = computed(() => {
  if (!refAudioPath.value) return 'No file selected'
  return refAudioPath.value.split(/[\\/]/).pop()
})

function basename(path) {
  return path ? path.split(/[\\/]/).pop() : ''
}

function truncateText(value, length = 80) {
  if (!value) return ''
  return value.length > length ? `${value.slice(0, length)}...` : value
}

function formatDate(value) {
  if (!value) return ''
  const date = new Date(value)
  return Number.isNaN(date.getTime()) ? value : date.toLocaleString()
}

async function selectReferenceAudio() {
  errorMessage.value = ''

  try {
    const selected = await open({
      multiple: false,
      directory: false,
      filters: [
        {
          name: 'Audio',
          extensions: voiceStore.supportedFormats,
        },
      ],
    })

    if (selected) {
      refAudioPath.value = selected
    }
  } catch (error) {
    errorMessage.value = `Failed to open file dialog: ${error}`
  }
}

async function handleSynthesize() {
  errorMessage.value = ''
  statusMessage.value = ''

  if (!text.value.trim()) {
    errorMessage.value = 'Please enter text to synthesize.'
    return
  }

  if (!refAudioPath.value) {
    errorMessage.value = 'Please select a reference audio file.'
    return
  }

  if (!refText.value.trim()) {
    errorMessage.value = 'Please enter the reference transcript.'
    return
  }

  isProcessing.value = true

  try {
    const response = await invoke('synthesize', {
      text: text.value,
      refAudioPath: refAudioPath.value,
      refText: refText.value,
    })

    outputAudioPath.value = response.output_path

    const bytes = await invoke('read_audio', { path: response.output_path })
    if (audioUrl.value) {
      URL.revokeObjectURL(audioUrl.value)
    }
    audioUrl.value = URL.createObjectURL(new Blob([bytes], { type: 'audio/wav' }))

    statusMessage.value = `Generated ${response.duration_ms} ms of audio.`
  } catch (error) {
    console.error('Synthesis failed:', error)
    errorMessage.value = String(error)
  } finally {
    isProcessing.value = false
  }
}

async function exportAudio(format) {
  if (!outputAudioPath.value) {
    errorMessage.value = 'Generate audio before exporting.'
    return
  }

  errorMessage.value = ''
  statusMessage.value = ''

  try {
    const target = await save({
      defaultPath: `output.${format}`,
      filters: [
        {
          name: format.toUpperCase(),
          extensions: [format],
        },
      ],
    })

    if (!target) return

    const response = await invoke('export_audio', {
      inputPath: outputAudioPath.value,
      outputPath: target,
    })

    statusMessage.value = response.message
  } catch (error) {
    console.error('Export failed:', error)
    errorMessage.value = String(error)
  }
}

async function saveProject() {
  errorMessage.value = ''
  statusMessage.value = ''

  if (!projectName.value.trim()) {
    errorMessage.value = 'Enter a project name first.'
    return
  }

  if (!refAudioPath.value || !refText.value.trim()) {
    errorMessage.value = 'Select reference audio and enter its transcript.'
    return
  }

  try {
    await invoke('save_project', {
      projectName: projectName.value,
      text: text.value,
      refAudioPath: refAudioPath.value,
      refText: refText.value,
    })

    projectName.value = ''
    statusMessage.value = 'Project saved.'
    await loadProjects()
  } catch (error) {
    console.error('Failed to save project:', error)
    errorMessage.value = String(error)
  }
}

async function loadProjects() {
  try {
    projects.value = await invoke('load_projects')
  } catch (error) {
    console.error('Failed to load projects:', error)
    errorMessage.value = String(error)
  }
}

async function deleteProject(project) {
  try {
    await invoke('delete_project', { projectId: project.id })
    await loadProjects()
  } catch (error) {
    errorMessage.value = String(error)
  }
}

function useProject(project) {
  refAudioPath.value = project.ref_audio_path
  refText.value = project.ref_text
  text.value = project.text || project.text_preview
  projectName.value = project.name
}

onMounted(async () => {
  await voiceStore.loadSupportedFormats()
  await loadProjects()
})
</script>

<template>
  <div class="app">
    <header class="header">
      <h1>Custom Voice TTS</h1>
      <p>Create custom voice clones with AI</p>
    </header>

    <main class="main">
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
            <label>Reference Audio File</label>
            <div class="file-picker">
              <button type="button" class="secondary" @click="selectReferenceAudio">
                Choose audio file
              </button>
              <span class="file-name">{{ refAudioName }}</span>
            </div>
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

          <p v-if="statusMessage" class="status success">{{ statusMessage }}</p>
          <p v-if="errorMessage" class="status error">{{ errorMessage }}</p>
        </div>

        <div v-if="outputAudioPath" class="output-section">
          <h3>Result</h3>
          <p>Generated file: {{ outputAudioPath }}</p>
          <audio v-if="audioUrl" :src="audioUrl" controls></audio>

          <div class="export-buttons">
            <button @click="exportAudio('mp3')">Export as MP3</button>
            <button @click="exportAudio('wav')">Export as WAV</button>
          </div>

          <div class="save-project">
            <input v-model="projectName" type="text" placeholder="Project name" />
            <button @click="saveProject">Save Project</button>
          </div>
        </div>
      </section>

      <section class="projects-section">
        <h2>My Projects</h2>

        <p v-if="!projects.length" class="empty">No saved projects yet.</p>

        <div class="projects-grid">
          <div v-for="project in projects" :key="project.id" class="project-card">
            <h4>{{ project.name }}</h4>
            <p>{{ truncateText(project.text_preview || project.ref_text, 80) }}</p>
            <small>{{ formatDate(project.created_at) }}</small>
            <div class="project-actions">
              <button class="secondary" @click="useProject(project)">Use</button>
              <button class="danger" @click="deleteProject(project)">Delete</button>
            </div>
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

.synthesis-section,
.projects-section {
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

textarea,
input[type='text'] {
  width: 100%;
  padding: 0.75rem;
  border: 2px solid #e0e0e0;
  border-radius: 8px;
  font-size: 1rem;
}

textarea:focus,
input:focus {
  outline: none;
  border-color: #667eea;
}

.file-picker {
  display: flex;
  align-items: center;
  gap: 1rem;
  flex-wrap: wrap;
}

.file-name {
  color: #666;
  word-break: break-all;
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

button.secondary {
  background: #eef1ff;
  color: #4a5bd4;
  padding: 0.625rem 1.25rem;
}

button.danger {
  background: #ffecec;
  color: #c0392b;
  padding: 0.625rem 1.25rem;
}

.status {
  margin-top: 1rem;
  padding: 0.75rem 1rem;
  border-radius: 8px;
}

.status.success {
  background: #e8f8ef;
  color: #1e7d4f;
}

.status.error {
  background: #ffecec;
  color: #c0392b;
}

.output-section {
  margin-top: 2rem;
  padding: 1.5rem;
  background: #f8f9fa;
  border-radius: 8px;
}

.output-section audio {
  width: 100%;
  margin-top: 1rem;
}

.export-buttons,
.save-project,
.project-actions {
  display: flex;
  gap: 1rem;
  margin-top: 1rem;
  flex-wrap: wrap;
}

.save-project input {
  flex: 1;
  min-width: 220px;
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

.project-card p {
  margin: 0.75rem 0;
  color: #555;
}

.empty {
  color: #888;
}

small {
  color: #888;
  font-size: 0.875rem;
}
</style>

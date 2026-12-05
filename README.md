# Custom Voice TTS 🎤

Кроссплатформенное приложение для синтеза речи с клонированием голоса на базе **Tauri 2 + Rust**, **Vue 3** и **Qwen3-TTS**.

## ✨ Возможности

- 🚀 Windows, macOS и Linux
- 🎙️ Клонирование голоса через Qwen3-TTS
- 💾 Сохранение голосовых профилей
- 📤 Экспорт результата в WAV и MP3
- 🎨 Интерфейс на Vue 3 + Pinia

## 🛠️ Стек

- **Backend:** Rust, Tauri 2, `tauri-plugin-dialog`
- **Frontend:** Vue 3, Pinia, Vite
- **Синтез речи:** Python 3, `qwen-tts`, PyTorch, SoundFile
- **Обработка аудио:** FFmpeg

Rust вызывает Python-мост `src-tauri/python_bridge.py` как отдельный процесс. Модель загружается при первом синтезе и кэшируется Hugging Face.

## 📦 Требования

1. **Node.js** 18+
2. **Rust** stable (MSVC toolchain на Windows)
3. **Python** 3.10+ и пакеты:
   ```bash
   pip install torch torchaudio qwen-tts soundfile
   ```
4. **FFmpeg** в `PATH`

На Linux также нужны системные зависимости Tauri:
```bash
sudo apt install libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf \
  build-essential curl wget file libssl-dev libxdo-dev libayatana-appindicator3-dev
```

## 🚀 Установка и запуск

```bash
npm install
npm run tauri:dev
```

Первая генерация скачает модель Qwen3-TTS (~1–2 ГБ) и может занять несколько минут.

### Сборка

```bash
npm run build          # только frontend (dist/)
npm run tauri:build    # нативный установщик для текущей ОС
```

Кросс-компиляция выполняется в GitHub Actions (`.github/workflows/`).

## 📁 Структура

```
custom-voice-tts/
├── src/                         # Vue frontend
│   ├── App.vue
│   ├── main.js
│   └── stores/voice-store.js
├── src-tauri/
│   ├── Cargo.toml
│   ├── tauri.conf.json
│   ├── capabilities/default.json
│   ├── python_bridge.py         # Python-мост Qwen3-TTS
│   └── src/
│       ├── main.rs
│       ├── commands.rs          # Tauri-команды
│       ├── audio_engine/        # FFmpeg-нормализация и форматы
│       ├── voice_synthesis/     # Запуск Python-моста
│       └── custom_voice/        # Голосовые профили
├── index.html
├── package.json
└── vite.config.js
```

## 🔧 Переменные окружения

| Переменная | Назначение |
|---|---|
| `CUSTOM_VOICE_TTS_PYTHON` | Путь к Python-интерпретатору (по умолчанию `python` на Windows, `python3` на Linux/macOS) |
| `CUDA_VISIBLE_DEVICES` | Выбор GPU для PyTorch |

Устройство (`cuda:0` или `cpu`) выбирается автоматически.

## 🐛 Решение проблем

### FFmpeg не найден
Установите FFmpeg и добавьте его в `PATH`:
```bash
# Linux
sudo apt install ffmpeg
# macOS
brew install ffmpeg
# Windows
# https://ffmpeg.org/download.html
```

### Python-пакеты не найдены
```bash
pip install torch torchaudio qwen-tts soundfile
```

### CUDA недоступна
Приложение автоматически использует CPU. Синтез будет медленнее.

## 📝 Лицензия

MIT

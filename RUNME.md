# 🚀 Запуск Custom Voice TTS

## Шаг 1: Установка зависимостей

```bash
# Node.js зависимости
npm install

# Python зависимости
pip install torch torchaudio qwen-tts soundfile

# Проверить Python-мост
python src-tauri/python_bridge.py --help
```

FFmpeg должен быть доступен в `PATH`.

## Шаг 2: Запуск приложения

```bash
npm run tauri:dev
```

Vite-сервер запускается на `http://localhost:5173`, окно Tauri открывается автоматически.

### Сборка

```bash
# Для текущей платформы
npm run tauri:build
```

Установщики появятся в `src-tauri/target/release/bundle/`.

## Шаг 3: Использование

1. Введите текст для синтеза.
2. Нажмите **Choose audio file** и выберите референсный файл (`.wav`, `.mp3` и др.).
3. Введите транскрипт референсного аудио.
4. Нажмите **Generate Voice** и дождитесь завершения.
5. Воспроизведите результат или экспортируйте его в WAV/MP3.
6. При необходимости сохраните проект кнопкой **Save Project**.

## ⚙️ Требования

- **Python 3.10+**: `torch`, `torchaudio`, `qwen-tts`, `soundfile`
- **FFmpeg** в `PATH`
- **GPU** (опционально): NVIDIA CUDA для ускорения
- **Rust stable** и системные зависимости Tauri

## 🐛 Отладка

```bash
ffmpeg -version
python -c "import torch; print(torch.cuda.is_available())"
python -c "import qwen_tts; print('ok')"

# Указать конкретный Python
# Windows PowerShell
$env:CUSTOM_VOICE_TTS_PYTHON = "C:\Python311\python.exe"
# Linux/macOS
export CUSTOM_VOICE_TTS_PYTHON=python3
```

## 📚 Документация

Полное описание — в `README.md`.

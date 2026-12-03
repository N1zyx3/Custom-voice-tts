# Custom Voice TTS 🎤

Приложение для синтеза речи с кастомными голосами на базе **Tauri + Rust** и **Qwen3-TTS**.

## ✨ Особенности

- 🚀 Кроссплатформенное приложение (Windows, macOS, Linux)
- 🎙️ Клонирование голоса с помощью Qwen3-TTS модели
- 💾 Поддержка кастомных голосов
- 📤 Экспорт в MP3/WAV форматы
- 🎨 Современный GUI интерфейс на Vue 3

## 🛠️ Технологии

### Backend (Rust)
- **Tauri 1.5** - фреймворк для нативных приложений
- **PyO3** - интеграция с Python кодом
- **FFmpeg** - обработка аудио файлов
- **Tokio** - асинхронность

### Frontend (Vue.js)
- **Vue 3** + Composition API
- **Pinia** - управление состоянием
- **Vite** - сборка и разработка

### AI Model
- **Qwen3-TTS-12Hz-1.7B-Base** - модель для синтеза речи

## 📦 Установка

### Требования

1. **Node.js** v18+
2. **Rust** toolchain
3. **Python** 3.9+ с библиотеками:
   ```bash
   pip install torch torchaudio qwen-tts soundfile
   ```
4. **FFmpeg** (для конвертации аудио)

### Установка зависимостей

```bash
# Установить Node.js зависимости
npm install

# Перейти в директорию Python
cd src-tauri
python python_bridge.py --help  # Проверить Python настройки
```

## 🚀 Использование

### Запуск разработки

```bash
# Режим разработки (hot reload)
npm run tauri:dev

# Или короткая команда
npm run dev
```

### Сборка для продакшена

```bash
# Сборка приложения
npm run tauri:build

# Или короткая команда
npm run build
```

## 📁 Структура проекта

```
custom-voice-tts/
├── src-tauri/              # Rust backend
│   ├── Cargo.toml         # Зависимости Rust
│   ├── build.rs           # Build script
│   ├── tauri.conf.json    # Tauri конфигурация
│   └── src/
│       ├── main.rs        # Точка входа
│       ├── lib.rs         # Основной модуль
│       ├── commands.rs    # Tauri API
│       ├── audio_engine/  # Обработка аудио
│       ├── voice_synthesis/ # Интеграция с Qwen-TTS
│       └── custom_voice/   # Управление голосами
├── src/                   # Vue.js frontend
│   ├── App.vue           # Главный компонент
│   ├── main.js           # Инициализация
│   └── stores/           # Pinia store
├── index.html             # HTML шаблон
├── package.json           # Node.js зависимости
├── vite.config.js         # Vite конфигурация
└── python_bridge.py       # Python скрипт для Qwen-TTS
```

## 🎯 Основные команды

| Команда | Описание |
|---------|----------|
| `npm run dev` | Запуск разработки (frontend) |
| `npm run tauri:dev` | Запуск Tauri приложения в режиме разработки |
| `npm run build` | Сборка приложения для продакшена |
| `npm run tauri:build` | Сборка нативного приложения |

## 📤 Экспорт аудио

Приложение поддерживает экспорт в различные форматы:

- **MP3** - основной формат (рекомендуется)
- **WAV** - без потерь качества
- Другие форматы через FFmpeg при наличии

## 🔧 Настройки модели

Модель Qwen3-TTS загружается автоматически при первом запуске. Приложения не требует предварительной загрузки (~1-2 GB).

### Ускорение на GPU

Для ускорения синтеза установите переменную окружения:

```bash
# Windows
set CUDA_VISIBLE_DEVICES=0

# Linux/macOS
export CUDA_VISIBLE_DEVICES=0
```

## 🐛 Решение проблем

### FFmpeg не найден

Установите FFmpeg и добавьте в PATH:

```bash
# Windows
# Скачать с https://ffmpeg.org/download.html
# Добавить папку ffmpeg.exe в системный PATH

# Linux
sudo apt install ffmpeg

# macOS
brew install ffmpeg
```

### CUDA не доступен

Приложение автоматически переключится на CPU режим. Синтез будет медленнее, но всё равно работать.

## 📝 Лицензия

MIT License

## 🤝 Вклад

Вносит вклад приветствуется! Создайте issue или PR.

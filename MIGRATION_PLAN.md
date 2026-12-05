# Архитектура и история миграции

Проект переведён с исходного Python-приложения на **Tauri 2 + Rust + Vue 3**.

## Текущая архитектура

```
Vue 3 (src/)
  │  @tauri-apps/api invoke + plugin-dialog
  ▼
Rust / Tauri 2 (src-tauri/src/)
  │  commands.rs
  ├── audio_engine      — проверка форматов, FFmpeg-нормализация в 24 kHz mono WAV
  ├── voice_synthesis   — запуск python_bridge.py и разбор JSON-ответа
  └── custom_voice      — голосовые профили в app data directory
  ▼
Python (src-tauri/python_bridge.py)
  │  Qwen3TTSModel.from_pretrained(...)
  ▼
Qwen3-TTS (CUDA или CPU)
```

## Ключевые решения

- Tauri 2 и официальные плагины (`tauri-plugin-dialog`), без PyO3 и `ffmpeg-sys`.
- Python вызывается отдельным процессом. Интерпретатор можно задать через
  `CUSTOM_VOICE_TTS_PYTHON`.
- Аудио нормализуется Rust-частью через `ffmpeg`, Python-мост получает готовый WAV.
- Результат синтеза и профили хранятся в системных директориях приложения
  (`app_cache_dir` и `app_data_dir`), а не в текущей рабочей директории.
- Готовый WAV передаётся во frontend бинарно через `tauri::ipc::Response`.

## Основные команды Tauri

| Команда | Назначение |
|---|---|
| `get_supported_formats` | Список поддерживаемых аудиоформатов |
| `validate_files` | Проверка аудио и референсного текста |
| `synthesize` | Нормализация аудио и запуск Python-моста |
| `read_audio` | Чтение WAV для воспроизведения в webview |
| `save_project` / `load_projects` / `delete_project` | Управление профилями |
| `export_audio` | Копирование WAV или конвертация через FFmpeg |

## Сборка

```bash
npm install
npm run tauri:dev
npm run tauri:build
```

GitHub Actions собирает Windows, macOS и Linux и публикует артефакты по тегам `v*`.

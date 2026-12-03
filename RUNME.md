# 🚀 Запуск Custom Voice TTS

## Шаг 1: Установка зависимостей

```bash
# Установить Node.js зависимости
npm install

# Проверить Python окружение (перейти в src-tauri)
cd src-tauri
python python_bridge.py --help
```

## Шаг 2: Запуск приложения

### Режим разработки (рекомендуется для тестирования)

```bash
npm run tauri:dev
```

Приложение запустится на порту `http://localhost:5173`

### Сборка для продакшена

```bash
# Сборка Windows
npm run tauri:build -- --target x86_64-pc-windows-msvc

# Сборка macOS
npm run tauri:build -- --target aarch64-apple-darwin

# Сборка Linux  
npm run tauri:build -- --target x86_64-unknown-linux-gnu
```

## Шаг 3: Использование приложения

1. Откройте приложение
2. Введите текст для синтеза
3. Выберите референсный аудио файл (.wav, .mp3, etc.)
4. Введите текст, который был в референсном аудио
5. Нажмите "Generate Voice"
6. Подождите завершения синтеза (зависит от GPU/CPU)
7. Воспроизведите результат или экспортируйте в MP3/WAV

## ⚙️ Требования

- **Windows**: FFmpeg установлен в PATH
- **GPU** (опционально): NVIDIA CUDA для ускорения
- **Python 3.9+** с torch, torchaudio, qwen-tts, soundfile

## 🐛 Отладка

```bash
# Проверить FFmpeg
ffmpeg -version

# Проверить Python окружение
python -c "import torch; print(torch.cuda.is_available())"

# Сборка без hot reload для продакшена
npm run tauri:build
```

## 📚 Дополнительная информация

Полная документация в `README.md`

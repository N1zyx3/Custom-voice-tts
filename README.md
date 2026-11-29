# Custom Voice TTS

Приложение для синтеза речи с кастомными голосами.

## Структура проекта

```
├── src/                  # Исходный код приложения (Tauri)
├── src-tauri/            # Tauri backend (Rust)
├── index.html            # HTML шаблон фронтенда
├── package.json          # Зависимости Node.js
└── vite.config.js        # Конфигурация Vite
```

## Установка

1. Установите Node.js (v18+) и Rust
2. `npm install`

## Сборка

```bash
# Разработка
npm run dev

# Сборка для продакшена
npm run build

# Tauri команды
npm run tauri dev        # Запуск в разработке
npm run tauri build      # Сборка приложения
```

## Примечание

Python код сохранён в ветке `python` для будущих экспериментов.

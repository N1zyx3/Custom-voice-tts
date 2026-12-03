# Contributing to Custom Voice TTS

Thank you for your interest in contributing! This guide will help you get started.

## How to Contribute

### 1. Report Bugs

Use the [Bug Report](.github/ISSUE_TEMPLATE/bug-report.yml) template to report bugs.

### 2. Suggest Features

Use the [Feature Request](.github/ISSUE_TEMPLATE/feature-request.yml) template to suggest new features.

### 3. Submit Pull Requests

1. Fork the repository
2. Create a feature branch: `git checkout -b feature/amazing-feature`
3. Commit your changes: `git commit -m 'Add some amazing feature'`
4. Push to the branch: `git push origin feature/amazing-feature`
5. Submit a pull request

## Development Setup

### Requirements

- Node.js v18+
- Rust toolchain
- Python 3.9+ with dependencies:
  ```bash
  pip install torch torchaudio qwen-tts soundfile
  ```
- FFmpeg in PATH

### Installation

```bash
npm install
```

### Development

```bash
# Run development server
npm run tauri:dev

# Build for production
npm run tauri:build
```

## Code Style

### Rust Code

- Follow [Rust Style Guide](https://rust-lang.github.io/api-guidelines/)
- Use `cargo fmt` for formatting
- Use `cargo clippy` for linting

### JavaScript/TypeScript

- Use ESLint for linting
- Use Prettier for formatting

## Testing

```bash
# Run tests
npm test

# Run Rust tests
cd src-tauri && cargo test
```

## Questions?

Feel free to open an issue or ask in the [Issues](https://github.com/N1zyx3/Custom-voice-tts/issues) tab.

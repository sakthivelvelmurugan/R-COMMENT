# R-Comment — AI Code Commenter

A lightweight, fast desktop application that automatically generates meaningful comments for your source code using AI. Built with **Rust** and powered by **egui** for a modern, responsive user interface.

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](./LICENSE)
[![Rust](https://img.shields.io/badge/language-Rust-orange.svg)](https://www.rust-lang.org)

## 🌟 Features

- **Multi-language Support** — Python, JavaScript, TypeScript, Rust, Java, C++, C, Go, C#, Ruby, Kotlin, Swift
- **AI-Powered Comments** — Uses GPT-4o via OpenRouter for high-quality code analysis
- **Responsive UI** — Non-blocking async operations keep the interface smooth
- **Secure API Management** — Safe API key input with show/hide toggle
- **Modern GUI** — Built with [egui](https://github.com/emilk/egui) for a clean, native experience
- **Dark Mode Support** — Toggle between light and dark themes

## 📋 Prerequisites

- **Rust** 1.70+ ([Install Rust](https://rustup.rs/))
- **OpenRouter API Key** ([Get one free](https://openrouter.ai))

## 🚀 Quick Start

### 1. Clone & Navigate
```bash
git clone https://github.com/yourusername/r-comment.git
cd r-comment
```

### 2. Build the Project
```bash
cargo build --release
```

### 3. Run the Application
```bash
cargo run --release
```

Or for development:
```bash
cargo run
```

## 📖 Usage Guide

1. **Launch** the application
2. **Configure API Key** — Paste your OpenRouter API key in the settings dialog
3. **Select Language** — Choose your source code's programming language from the dropdown
4. **Paste Code** — Paste your source code in the input panel
5. **Generate Comments** — Click "Generate Comments" button
6. **Copy Output** — The commented code appears in the output panel, ready to copy

### Features

- **API Key Dialog** — Securely enter and update your OpenRouter API key
- **Language Selection** — 12+ programming languages supported
- **Real-time Processing** — Non-blocking async API calls with loading indicators
- **Error Handling** — Clear error messages for API issues, empty inputs, or missing keys
- **Status Indicators** — Loading, success, and error states

## 🏗️ Project Structure

```
r-comment/
├── src/
│   ├── main.rs          # Application entry point & window setup
│   ├── app.rs           # Main GUI logic & state management
│   ├── api.rs           # OpenRouter API integration
│   ├── model.rs         # Data structures for API requests/responses
│   └── config.rs        # Configuration & API key storage
├── assets/
│   └── rc.jpg           # Application icon
├── Cargo.toml           # Project manifest
└── README.md            # This file
```

## 🔧 Technical Details

### Architecture

- **Frontend**: egui (Immediate Mode GUI)
- **Backend**: Reqwest (async HTTP client)
- **Threading**: Rust std::thread for non-blocking operations
- **Serialization**: Serde + serde_json for API communication

### Dependencies

| Crate | Version | Purpose |
|-------|---------|---------|
| `eframe` | 0.27 | Native GUI framework |
| `egui` | 0.27 | Immediate mode UI library |
| `reqwest` | 0.12 | Async HTTP client |
| `serde` | 1.0 | Serialization framework |
| `serde_json` | 1.0 | JSON handling |
| `image` | 0.25 | Image processing (icons) |
| `dirs` | 5.0 | Platform directories |

## 🔐 Security

- API keys are stored securely in the system's configuration directory
- All API calls use HTTPS with bearer token authentication
- No API keys are logged or displayed in the console

## 🐛 Troubleshooting

### API Connection Issues
- Verify your OpenRouter API key is valid
- Check your internet connection
- Ensure the OpenRouter service is accessible

### Icon Not Loading
- Ensure `assets/rc.jpg` exists in the project directory
- The app will show a warning but continue functioning

### Build Issues
- Update Rust: `rustup update`
- Clean build: `cargo clean && cargo build`

## 📝 License

This project is licensed under the MIT License — see [LICENSE](./LICENSE) for details.

## 🤝 Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## 📧 Support

For issues, questions, or suggestions, please open an [issue](https://github.com/yourusername/r-comment/issues) on GitHub.

---

**Made with ❤️ using Rust**
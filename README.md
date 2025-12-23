# SpaceBar

> A free, open-source Windows alternative to Berri - your always-on-top workspace companion

![License](https://img.shields.io/badge/license-GPL%203.0-blue.svg)
![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11-blue)
![Status](https://img.shields.io/badge/status-in%20development-orange)

## What is SpaceBar?

SpaceBar is a floating workspace strip for Windows that keeps your essential tools one keyboard shortcut away:

- 📝 **Notes & Folders** - Quick-access notes organized your way
- 📋 **Clipboard History** - Never lose what you copied
- 🌐 **Mini Browser** - Pin websites in always-on-top windows
- ⌨️ **Global Hotkeys** - Access everything without context switching
- 🔒 **Privacy Mode** - Hide your workspace when screen sharing

## Why SpaceBar?

**vs Berri:**
- ✅ Free and open-source (GPL 3.0, OpenCore model)
- ✅ Windows-native (Tauri + Rust)
- ✅ Privacy-first (100% local, no cloud required)
- ✅ Plugin-ready architecture
- ✅ Highly configurable

## Features

### Core (MVP)

- **PowerStrip** - Floating toolbar, dockable to any screen edge
- **Global Hotkeys** - System-wide shortcuts (customizable)
- **Clipboard Manager** - Text and image history with search
- **Notes** - Rich text notes with folders and shortcuts
- **Mini Browser** - Quick website windows (WebView2)
- **Privacy Mode** - Toggle visibility for screen sharing
- **System Tray** - Minimize to tray, quick access menu

### Planned

- Plugin system for community extensions
- Cloud sync (optional)
- AI assistant integration
- Mobile companion app

## Installation

### Prerequisites

- Windows 10 21H2+ or Windows 11
- WebView2 (usually pre-installed)

### Download

> 🚧 **In Development** - Releases coming soon

## Development

### Tech Stack

- **Frontend**: React + TypeScript + Vite
- **Backend**: Rust + Tauri 2.x
- **Database**: SQLite (via sqlx)
- **UI**: Custom CSS with Fluent Design hints
- **Testing**: Vitest + Playwright

### Setup

```bash
# Clone the repository
git clone https://github.com/Zendevve/SpaceBar.git
cd spacebar

# Install dependencies
npm install

# Run in development mode
npm run tauri dev

# Build for production
npm run tauri build
```

### Project Structure

```
openberry/
├── src/              # React frontend
├── src-tauri/        # Rust backend
├── docs/             # Documentation
│   ├── Features/     # Feature specifications
│   ├── ADR/          # Architecture decisions
│   ├── Testing/      # Test strategy
│   └── Development/  # Setup guides
├── AGENTS.md         # AI coding rules (MCAF)
└── README.md         # You are here
```

### Commands

```bash
npm run tauri dev     # Development server
npm run tauri build   # Production build
npm test              # Run tests
npm run format        # Format code
npm run lint          # Lint code
cargo fmt             # Format Rust code
cargo clippy          # Lint Rust code
```

## Architecture

OpenBerry follows the [MCAF framework](https://mcaf.managed-code.com/) for AI-assisted development:

- **Context** - All docs, code, and tests in the repository
- **Verification** - Integration tests with real dependencies (no mocks)
- **Instructions** - `AGENTS.md` defines AI behavior and learning

### Key Decisions

- [ADR-001](docs/ADR/ADR-001-technology-stack.md) - Why Tauri 2.x
- [ADR-002](docs/ADR/ADR-002-database-choice.md) - Why SQLite
- [ADR-003](docs/ADR/ADR-003-ui-framework.md) - Why React + TypeScript

## Contributing

We welcome contributions! See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

### Development Workflow

1. Read the feature spec in `docs/Features/`
2. Review relevant ADRs
3. Write tests first
4. Implement the feature
5. Run all tests and linters
6. Submit PR with tests passing

## Testing

OpenBerry uses real dependencies in tests (MCAF principle):

- **Integration tests** - Real SQLite, real clipboard, real windows
- **UI tests** - Playwright with real WebView2
- **No mocks** - For internal systems (only for external APIs)

Run tests:

```bash
npm test                    # All tests
npm test -- --watch        # Watch mode
npm test -- --coverage     # With coverage
```

## License

**OpenCore Licensing Model**

SpaceBar uses GPL 3.0 with the OpenCore model:

✅ **Source Code**: Free and open to everyone
- Clone, modify, build from source
- Use for personal or commercial purposes
- All derivative works must be GPL 3.0

💰 **Pre-Built Binaries**: Require payment or sponsorship
- Official `.exe` installers and ready-to-use builds
- Support the project to get convenient pre-built releases
- Sponsors get early access and priority support

**Why OpenCore?**
- Sustainable open-source development
- Source remains free forever (GPL 3.0)
- Users choose: build yourself (free) or support the project (convenient)

See [LICENSE](LICENSE) for full details.

## Roadmap

- [x] Project setup and documentation
- [ ] MVP Core Features
  - [ ] PowerStrip UI
  - [ ] Global Hotkeys
  - [ ] System Tray
  - [ ] Basic Settings
- [ ] MVP Phase 2
  - [ ] Clipboard Manager
  - [ ] Notes & Folders
  - [ ] Mini Browser
  - [ ] Privacy Mode
- [ ] Polish & Release
  - [ ] Installer (NSIS)
  - [ ] Auto-updates
  - [ ] Documentation site
  - [ ] v1.0.0 release

## Credits

Inspired by [Berri](https://www.berri.in/) for macOS

Built with:
- [Tauri](https://tauri.app/)
- [React](https://react.dev/)
- [Rust](https://www.rust-lang.org/)

## Support

- 📖 [Documentation](docs/)
- 🐛 [Issue Tracker](https://github.com/Zendevve/SpaceBar/issues)
- 💬 [Discussions](https://github.com/Zendevve/SpaceBar/discussions)

---

Made with ❤️ for the Windows community

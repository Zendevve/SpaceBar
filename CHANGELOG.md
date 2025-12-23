# OpenBerry - Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Initial project setup with Tauri 2.x + React + TypeScript
- MCAF-compliant documentation structure (docs/, AGENTS.md, README.md)
- PowerStrip feature specification
- ADR-001: Technology Stack decision
- SQLite database schema (config, clipboard_history, folders, notes, quick_websites)
- Database module with connection pool and integration tests
- PowerStrip React component with glassmorphism UI
- Project structure and build configuration (package.json, Cargo.toml, Vite config)
- Placeholder modules for clipboard, notes, websites, hotkeys, tray, window management

### Changed
- N/A

### Fixed
- N/A

### Security
- N/A

---

## Release Strategy

OpenBerry follows semantic versioning:
- **Major** (1.0.0): Breaking API changes
- **Minor** (0.1.0): New features, backwards compatible
- **Patch** (0.0.1): Bug fixes, backwards compatible

### Release Process

1. Update version in `package.json` and `src-tauri/Cargo.toml`
2. Update this CHANGELOG with version number and date
3. Commit: `git commit -m "Release vX.Y.Z"`
4. Tag: `git tag -a vX.Y.Z -m "Release vX.Y.Z"`
5. Build release: `npm run tauri build`
6. Push: `git push && git push --tags`
7. Create GitHub release with installer attachments

---

## Version History

_No releases yet_

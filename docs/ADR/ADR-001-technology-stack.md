# ADR-001: Technology Stack

**Status**: Accepted
**Date**: 2025-12-23
**Owner**: Development Team
**Related Features**: All features
**Supersedes**: N/A
**Superseded by**: N/A

---

## Context

OpenBerry is a new Windows application inspired by Berri (macOS). We need to choose a technology stack that:

1. **Windows-native performance** - Fast startup, low memory usage, responsive UI
2. **Web technologies for UI** - Rapid development, modern styling, component reusability
3. **System integration** - Global hotkeys, clipboard access, system tray, always-on-top windows
4. **Local-first** - SQLite for data persistence, no cloud dependency
5. **Open-source friendly** - Permissive licenses, active community
6. **MCAF compliance** - Easy to write integration tests with real dependencies

**Constraints**:
- Must support Windows 10 21H2+ and Windows 11
- Must be free and open-source
- Target audience: developers, power users (comfortable with some setup)

---

## Decision

**Core Stack**:
- **Desktop Framework**: Tauri 2.x
- **Frontend**: React 18 + TypeScript + Vite
- **Backend**: Rust
- **Database**: SQLite (via sqlx)
- **State Management**: Zustand

**Key Stack Details**:

| Component | Choice | Version |
|---|---|---|
| Desktop Framework | Tauri | 2.x |
| Frontend Framework | React | 18.x |
| Language (Frontend) | TypeScript | 5.x |
| Build Tool | Vite | 5.x |
| Language (Backend) | Rust | 1.80+ |
| Database | SQLite | 3.x |
| DB Driver | sqlx | 0.8+ |
| State Management | Zustand | 4.x |
| System Integrations | Tauri plugins | global-shortcut, tray-icon |
| Clipboard | arboard | 3.x |

---

## Alternatives Considered

### Option A: Electron

**Pros**:
- Mature ecosystem, huge community
- JavaScript/TypeScript for both frontend and backend
- Rich plugin ecosystem
- Well-documented

**Cons**:
- Large bundle size (~150MB+)
- High memory usage (~200MB idle)
- Slower startup time
- Security concerns (Node.js integration in renderer)

**Rejected because**: Memory and bundle size too high for a background utility app. Tauri offers better performance.

---

### Option B: WPF (.NET)

**Pros**:
- Native Windows framework
- Excellent performance
- Deep OS integration
- C# is productive

**Cons**:
- Steeper learning curve for UI (XAML)
- Smaller talent pool (vs. React)
- Less modern UI/UX patterns
- Testing UI is harder

**Rejected because**: Harder to achieve modern, polished UI quickly. React ecosystem has better component libraries and CSS tooling.

---

### Option C: Flutter Desktop

**Pros**:
- Modern, reactive UI framework
- Single codebase for Windows/macOS/Linux
- Fast rendering (Skia)

**Cons**:
- Desktop support still maturing
- Dart language has smaller ecosystem
- System integration (tray, global hotkeys) requires plugins
- Harder to integrate with native Windows APIs

**Rejected because**: Less mature for desktop compared to Tauri. Smaller community for Windows-specific issues.

---

### Database Alternatives

#### rusqlite (Rejected)

**Pros**:
- Pure Rust
- Simple API

**Cons**:
- Runtime query errors (only caught when query runs)
- No compile-time type safety

**Why sqlx chosen**:
- Compile-time checked queries (catches SQL errors at build time)
- Better for MCAF (prevents runtime DB errors in production)
- Async-first (fits Tauri's async architecture)

#### PostgreSQL (Rejected)

**Pros**:
- More powerful features
- Better concurrency

**Cons**:
- Requires separate server process (violates MCAF "real dependencies in tests" for local app)
- Overkill for single-user app
- Harder for users to set up

**Why SQLite chosen**:
- Embedded (no server)
- Single file (easy backups)
- Perfect for local-first apps

---

## Consequences

### Positive

- **Fast and Small**: Tauri apps are ~10-20MB (vs. Electron's 150MB+), use less memory
- **Modern UI**: React + CSS gives us polished, modern interfaces quickly
- **Type Safety**: TypeScript (frontend) and Rust (backend) catch errors at compile time
- **MCAF Compliance**: Easy to write integration tests with real SQLite DB, real clipboard, real windows
- **Cross-Platform Potential**: Tauri supports macOS/Linux (future expansion possible)
- **Security**: Rust's memory safety + Tauri's security model (no XSS from IPC)
- **Community**: Active Tauri community, tons of React resources

### Negative / Risks

- **Tauri 2.x is Young**: Tauri 2 launched in 2024, may have breaking changes or bugs
  - **Mitigation**: Pin versions, contribute fixes upstream, fallback to Tauri 1.x if needed
- **Rust Learning Curve**: Team must learn Rust (if not familiar)
  - **Mitigation**: Rust is explicit and safe, errors are clear. Use Clippy for best practices.
- **WebView2 Dependency**: Requires WebView2 on Windows (usually pre-installed on Win11, needs bootstrap on Win10)
  - **Mitigation**: Include WebView2 bootstrapper in installer
- **Plugin Ecosystem Smaller than Electron**: Fewer plugins available
  - **Mitigation**: Core plugins (global-shortcut, tray) are official Tauri plugins. Write custom integrations in Rust as needed.

---

## Impact

### Code

**Affected modules**: All modules (project-wide decision)

**New boundaries**:
- **Frontend** (`src/`): React components, TypeScript, Zustand store
- **Backend** (`src-tauri/src/`): Rust modules (database, clipboard, notes, etc.)
- **IPC**: Tauri commands bridge frontend ↔ backend
- **Database**: `src-tauri/src/database/` - SQLite schema, migrations, queries

**Responsibilities**:
- **Frontend**: UI, user interactions, state management (Zustand), call Tauri commands
- **Backend**: Business logic, DB operations, system integrations (clipboard, hotkeys, tray), emit events
- **Tauri Commands**: API between frontend and backend (async, typed)

### Data / Configuration

**Data model**:
- SQLite database in user data directory (e.g., `%APPDATA%/OpenBerry/openberry.db`)
- Config stored in DB (`config` table)
- No external config files (except Tauri's `tauri.conf.json`)

**Backwards compatibility**:
- N/A (new project)

### Documentation

**Feature docs to create**:
- All feature docs will reference this ADR for stack decisions
- [PowerStrip](../Features/powerstrip.md)
- [Clipboard Manager](../Features/clipboard-manager.md)
- [Notes](../Features/notes.md)
- [Mini Browser](../Features/mini-browser.md)

**Testing docs**:
- [ADR-003: Testing Strategy](ADR-003-testing-strategy.md) - Will detail how to test Tauri + React + SQLite

**Architecture docs**:
- Document in `docs/Architecture/system-overview.md`:
  - Tauri architecture (main process, webview)
  - IPC flow (frontend → Tauri commands → Rust backend)
  - Database layer

**Notes for AGENTS.md**:
- Commands: `npm run tauri dev`, `npm run tauri build`, `npm test`, `cargo fmt`, `cargo clippy`
- Rust rules: No `unwrap()` in production, use `Result<T, E>`
- TypeScript rules: No `any`, prefer interfaces for props

---

## Verification

### Objectives

- Prove that Tauri 2 + React + Rust + SQLite stack can:
  - Build successfully on Windows 10/11
  - Run with acceptable performance (<2s startup, <100MB memory)
  - Integrate with Windows (system tray, global hotkeys, always-on-top windows)
  - Persist data in SQLite
  - Pass integration tests with real DB

### Test Environment

- **Environment**: Local Windows 10/11 dev machine
- **Tools**: Node.js 20+, Rust 1.80+, Visual Studio Build Tools (for Rust compilation)
- **Dependencies**: SQLite (embedded in app, no separate install)

### Test Commands

```bash
npm install                 # Install dependencies
npm run tauri dev          # Run in dev mode
npm run tauri build        # Build production bundle
cargo test                 # Run Rust integration tests
cargo clippy               # Lint Rust code
npm run lint               # Lint TypeScript code
```

### Tests to Write

| ID | Scenario | Level | Expected Result | Command |
|---|---|---|---|---|
| TST-001 | Build Tauri app | Build | `.exe` created in `src-tauri/target/release/` | `npm run tauri build` |
| TST-002 | Run app | Manual | App window opens, no crashes | `npm run tauri dev` |
| TST-003 | SQLite init | Integration (Rust) | Schema created, tables exist | `cargo test test_db_init` |
| TST-004 | Tauri command call | Integration (Rust) | Frontend can call Rust command, get response | `cargo test test_tauri_command` |
| TST-005 | Global hotkey | Manual | Press `Ctrl+Alt+B`, app responds | Run dev, test manually |
| TST-006 | System tray | Manual | Tray icon appears, menu works | Run dev, check taskbar tray |

### Acceptance Criteria

- [x] Tauri project builds successfully
- [ ] App starts in <2 seconds
- [ ] Memory usage <100MB idle
- [ ] SQLite database created on first run
- [ ] Global hotkey registered and functional
- [ ] System tray icon appears
- [ ] All Clippy/ESLint warnings resolved

---

## Rollout and Migration

- **Migration**: N/A (new project)
- **Rollback**: N/A (not deployed yet)

---

## References

- [Tauri 2.x Documentation](https://v2.tauri.app/)
- [React Documentation](https://react.dev/)
- [sqlx Documentation](https://github.com/launchbadge/sqlx)
- [Zustand Documentation](https://github.com/pmndrs/zustand)
- [MCAF Framework](https://mcaf.managed-code.com/)
- [Berri (macOS)](https://www.berri.in/)

---

## Related ADRs

- [ADR-002: Database Choice](ADR-002-database-choice.md) (deep dive on SQLite + sqlx)
- [ADR-003: Testing Strategy](ADR-003-testing-strategy.md) (MCAF-compliant tests)

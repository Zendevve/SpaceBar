# AGENTS.md

OpenBerry — Tauri 2.x + React + TypeScript + Rust

Follows [MCAF](https://mcaf.managed-code.com/)

---

## Conversations (Self-Learning)

Learn the user's habits, preferences, and working style. Extract rules from conversations, save to "## Rules to follow", and generate code according to the user's personal rules.

**Update requirement (core mechanism):**

Before doing ANY task, evaluate the latest user message.
If you detect a new rule, correction, preference, or change → update `AGENTS.md` first.
Only after updating the file you may produce the task output.
If no new rule is detected → do not update the file.

**When to extract rules:**

- prohibition words (never, don't, stop, avoid) or similar → add NEVER rule
- requirement words (always, must, make sure, should) or similar → add ALWAYS rule
- memory words (remember, keep in mind, note that) or similar → add rule
- process words (the process is, the workflow is, we do it like) or similar → add to workflow
- future words (from now on, going forward) or similar → add permanent rule

**Preferences → add to Preferences section:**

- positive (I like, I prefer, this is better) or similar → Likes
- negative (I don't like, I hate, this is bad) or similar → Dislikes
- comparison (prefer X over Y, use X instead of Y) or similar → preference rule

**Corrections → update or add rule:**

- error indication (this is wrong, incorrect, broken) or similar → fix and add rule
- repetition frustration (don't do this again, you ignored, you missed) or similar → emphatic rule
- manual fixes by user → extract what changed and why

**Strong signal (add IMMEDIATELY):**

- swearing, frustration, anger, sarcasm → critical rule
- ALL CAPS, excessive punctuation (!!!, ???) → high priority
- same mistake twice → permanent emphatic rule
- user undoes your changes → understand why, prevent

**Ignore (do NOT add):**

- temporary scope (only for now, just this time, for this task) or similar
- one-off exceptions
- context-specific instructions for current task only

**Rule format:**

- One instruction per bullet
- Tie to category (Testing, Code, Docs, etc.)
- Capture WHY, not just what
- Remove obsolete rules when superseded

---

## Rules to follow (Mandatory, no exceptions)

### Commands

- build: `npm run tauri build`
- dev: `npm run tauri dev`
- test: `npm test`
- format: `cargo fmt && npm run format`
- lint: `cargo clippy && npm run lint`

### Task Delivery (ALL TASKS)

- Read assignment, inspect code and docs before planning
- Write multi-step plan before implementation
- Implement code and tests together
- Run tests in layers: new → related suite → broader regressions
- After all tests pass: run format, then build
- Summarize changes and test results before marking complete
- Always run required builds and tests yourself; do not ask the user to execute them

### Documentation (ALL TASKS)

- All docs live in `docs/`
- Update feature docs when behaviour changes
- Update ADRs when architecture changes
- Templates: `docs/templates/ADR-Template.md`, `docs/templates/Feature-Template.md`
- Link docs to code, ADRs to features, tests to specs

### Testing (ALL TASKS)

- Every behaviour change needs sufficient automated tests; one is the minimum, not the target
- Each public API (Tauri command) has at least one integration test
- Integration tests must exercise real flows end-to-end via IPC
- Prefer integration tests over unit tests
- No mocks for internal systems (DB, clipboard, window manager) — use real instances
- Mocks only for external third-party systems (when unavoidable)
- Never delete or weaken a test to make it pass
- Each test verifies a real flow, not just calls a function — tests without meaningful assertions are forbidden
- Check code coverage to find gaps, not to chase a number

### Autonomy

- Start work immediately — no permission seeking
- Questions only for architecture blockers not covered by ADR
- Report only when task is complete

### Code Style

**Rust:**
- Follow `rustfmt` defaults
- Use `clippy` warnings as hard rules
- Error handling: `Result<T, E>` with proper error types, no unwrap in production paths
- Async: tokio runtime for I/O, channels for cross-thread communication
- Database: use `sqlx` with compile-time checked queries

**TypeScript/React:**
- ESLint + Prettier configurations in repo
- Functional components with hooks
- No `any` types except for truly dynamic external data
- Props interfaces for all components
- Use Zustand for state management

**Tauri-specific:**
- All Tauri commands return `Result<T, String>` for consistent error handling
- Commands grouped by feature module (clipboard, notes, settings, etc.)
- State shared via Tauri's managed state pattern
- Events for real-time updates (clipboard changes, settings updates)

### Critical (NEVER violate)

- Never commit secrets, keys, connection strings
- Never mock internal systems (DB, clipboard, windows) in integration tests
- Never skip tests to make PR green
- Never force push to main
- Never approve or merge (human decision)
- Never use `unwrap()` or `expect()` in production Rust code paths

### Boundaries

**Always:**

- Read AGENTS.md and docs before editing code
- Run tests before commit
- Format code before commit

**Ask first:**

- Changing public Tauri command signatures
- Adding new Rust dependencies
- Modifying database schema
- Deleting code files
- Changing global hotkey defaults

---

## Preferences

### Likes

- Clear, descriptive variable names
- Small, focused functions
- Comprehensive error messages
- Inline documentation for complex logic

### Dislikes

- Magic numbers without constants
- Deep nesting (>3 levels)
- Long files (>500 lines)
- Clever code that's hard to understand

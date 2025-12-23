# PowerStrip - Floating Workspace Toolbar

**Status**: Core MVP Feature
**Owner**: Development Team
**Related ADRs**: [ADR-001](../ADR/ADR-001-technology-stack.md), [ADR-004](../ADR/ADR-004-window-management.md)

---

## Purpose

PowerStrip is the main UI component of OpenBerry - a floating, always-on-top toolbar that provides quick access to all workspace tools (Notes, Clipboard, Mini Browser, Settings, Privacy Mode).

**Key Value**: One-click access to all tools without Alt+Tab or minimizing current work.

---

## Business Rules

1. **Always on Top**: PowerStrip must stay above all other windows when visible
2. **Global Toggle**: Must respond to `Ctrl+Alt+B` (default, configurable) even when hidden
3. **Dock Positions**: User can dock to Top, Bottom, Left, or Right of primary monitor
4. **Minimize to Tray**: Closing PowerStrip minimizes to system tray, does not exit app
5. **Privacy Mode**: When enabled, PowerStrip hides completely
6. **Multi-Monitor**: Appears on primary monitor by default (multi-monitor post-MVP)

---

## Main Flow

```mermaid
flowchart TD
    A[User presses Ctrl+Alt+B] --> B{PowerStrip visible?}
    B -->|Yes| C[Hide PowerStrip]
    B -->|No| D[Show PowerStrip]
    D --> E[Position based on dock setting]
    E --> F[Set always-on-top]
    F --> G[PowerStrip visible with buttons]
    G --> H{User clicks button}
    H -->|Notes| I[Open Notes Panel]
    H -->|Clipboard| J[Open Clipboard Popup]
    H -->|Browser| K[Show Quick Websites]
    H -->|Settings| L[Open Settings Window]
    H -->|Privacy| M[Toggle Privacy Mode]
    C --> N[PowerStrip hidden, tray icon shows]
```

---

## UI Mockup

```
  ┌─────────────────────────────────────────┐
  │  📝   📋   🌐   ⚙️   🔒                │  ← PowerStrip (Bottom dock)
  ├─────────────────────────────────────────┤
  │ Notes Clip Browser Settings Privacy    │
  └─────────────────────────────────────────┘
```

**Buttons** (left to right):
- 📝 Notes - Opens Notes Panel
- 📋 Clipboard - Opens Clipboard History
- 🌐 Mini Browser - Shows Quick Websites list
- ⚙️ Settings - Opens Settings window
- 🔒 Privacy Mode - Toggles privacy (icon changes when active)

---

## Edge Cases

### Multi-Monitor
- **MVP**: Appears on primary monitor only
- **Post-MVP**: User can choose monitor, remembers position per monitor

### Screen Resolution Change
- **Behavior**: Re-position PowerStrip to valid screen coordinates
- **Fallback**: If saved position invalid, reset to bottom-center of primary monitor

### Fullscreen Apps
- **MVP**: PowerStrip stays on top (may cover fullscreen content)
- **Post-MVP**: Option to "hide when fullscreen app detected"

### Conflicting Hotkeys
- **Detection**: Tauri global-shortcut plugin will fail silently if hotkey already registered
- **User Feedback**: Settings UI shows warning if hotkey fails to register
- **Mitigation**: Allow user to change hotkey immediately

---

## Test Flows

### Positive Flows

| ID | Test | Input | Expected Result |
|---|---|---|---|
| TF-001 | Show PowerStrip | Press `Ctrl+Alt+B` (hidden) | PowerStrip appears at dock position, always-on-top |
| TF-002 | Hide PowerStrip | Press `Ctrl+Alt+B` (visible) | PowerStrip hides, tray icon remains |
| TF-003 | Click Notes button | PowerStrip visible, click Notes | Notes panel opens |
| TF-004 | Click Clipboard button | PowerStrip visible, click Clipboard | Clipboard popup opens |
| TF-005 | Click Settings button | PowerStrip visible, click Settings | Settings window opens |
| TF-006 | Dock to Top | Settings: Dock = Top, save | PowerStrip repositions to top edge |
| TF-007 | Dock to Left | Settings: Dock = Left, save | PowerStrip repositions to left edge (vertical layout) |
| TF-008 | Tray icon click | PowerStrip hidden, click tray icon | PowerStrip shows |
| TF-009 | Tray menu "Show" | Right-click tray → Show | PowerStrip shows |

### Negative Flows

| ID | Test | Input | Expected Result |
|---|---|---|---|
| TF-010 | Hotkey conflict | Another app uses `Ctrl+Alt+B` | Warning in Settings, prompt to change |
| TF-011 | Invalid dock position | Config manually edited to invalid dock | Fallback to default (bottom) |
| TF-012 | Privacy mode enabled | Press `Ctrl+Alt+B` (privacy on) | PowerStrip does NOT show (privacy enforced) |

### Edge Cases

| ID | Test | Input | Expected Result |
|---|---|---|---|
| TF-013 | Screen resolution change | Change from 1920x1080 → 1366x768 | PowerStrip repositions to valid coordinates |
| TF-014 | First run | Launch app for first time | PowerStrip appears at default dock (bottom-center) |
| TF-015 | Restart with hidden state | Close app with PowerStrip hidden | On restart, PowerStrip hidden, tray icon shows |

---

## Definition of Done

- [ ] PowerStrip window renders with all 5 buttons (Notes, Clipboard, Browser, Settings, Privacy)
- [ ] Global hotkey `Ctrl+Alt+B` toggles PowerStrip visibility
- [ ] Always-on-top behavior works (PowerStrip above other windows)
- [ ] Dock positions work (Top, Bottom, Left, Right) and persist across restarts
- [ ] Clicking each button triggers correct action (opens respective panel/window)
- [ ] System tray icon present with menu (Show, Settings, Quit)
- [ ] Privacy mode hides PowerStrip completely
- [ ] Tauri integration test: `test_powerstrip_toggle` passes
- [ ] Manual test: All positive flows verified on Windows 10/11
- [ ] Clippy and ESLint pass with no warnings

---

## Technical Notes

### Tauri Window Config

```rust
tauri::window::WindowBuilder::new(
    app,
    "powerstrip",
    tauri::WindowUrl::App("index.html".into())
)
.title("OpenBerry")
.decorations(false)  // No title bar
.always_on_top(true)
.resizable(false)
.skip_taskbar(true)
.build()?;
```

### Positioning Logic

- **Bottom**: `x = (screen_width - window_width) / 2`, `y = screen_height - window_height`
- **Top**: `x = (screen_width - window_width) / 2`, `y = 0`
- **Left**: `x = 0`, `y = (screen_height - window_height) / 2`
- **Right**: `x = screen_width - window_width`, `y = (screen_height - window_height) / 2`

### React Component

```tsx
// src/components/PowerStrip/PowerStrip.tsx
export function PowerStrip() {
  const { config } = useStore();
  return (
    <div className={`powerstrip dock-${config.dockPosition}`}>
      <Button icon="📝" label="Notes" onClick={openNotes} />
      <Button icon="📋" label="Clipboard" onClick={openClipboard} />
      <Button icon="🌐" label="Browser" onClick={openBrowser} />
      <Button icon="⚙️" label="Settings" onClick={openSettings} />
      <Button icon="🔒" label="Privacy" onClick={togglePrivacy} />
    </div>
  );
}
```

---

## Dependencies

- `@tauri-apps/api` - Window management
- `@tauri-apps/plugin-global-shortcut` - Global hotkey registration
- Zustand store - Config state (dock position, theme, etc.)

---

## Future Enhancements (Post-MVP)

- [ ] Custom hotkey per button (e.g., `Ctrl+Alt+N` for Notes)
- [ ] Auto-hide after X seconds of inactivity
- [ ] Themes (glass, solid, minimal)
- [ ] Per-monitor positioning for multi-monitor setups
- [ ] Hide when fullscreen app detected
- [ ] Tooltip hints on first run

# AghaBanafshi Browser — Product & Engineering Plan

## Product direction

A polished, lightweight, Windows-first portable browser. The product name and visible app identity are **AghaBanafshi Browser** (short brand: **AB Browser**). The browser should feel modern and premium without relying on heavy visual effects or background services.

## Visual system

- Dark and light themes, plus user-created custom themes.
- Theme tokens: window background, surface, elevated surface, text, muted text, accent, border, tab hover, and toolbar states.
- Presets planned: Midnight, Graphite, Ocean, Forest, Rose, and Paper.
- Custom accent color, wallpaper/background for the New Tab page, compact/comfortable density, and optional transparency.
- Respect Windows reduced-motion settings; animations are short and can be disabled.
- Use local bundled fonts/icons where licensing permits; avoid remote assets for core UI.

## Browser features

### Core navigation
- Multiple tabs, tab close/reopen, duplicate tab, pin tab, mute tab, and tab search.
- Address/search bar with URL detection and configurable search engine.
- Back, forward, reload/stop, home, copy URL, and paste-and-go.
- Keyboard shortcuts and context menus.
- Restore previous session (opt-in) and reopen recently closed tabs.

### Personal workspace
- Bookmarks, folders, bookmark bar, and import/export.
- Browsing history with search and clear controls.
- Download manager with progress, pause/resume where supported, open folder, and safe file handling.
- New Tab dashboard with shortcuts, recent sites, and optional clock/search.
- Per-site permissions and clear controls for cookies, cache, and site data.

### Privacy and safety
- Private window mode with isolated temporary session data.
- Clear browsing data controls.
- HTTPS indicators and permission prompts.
- No telemetry or background network requests by default.
- No bundled ad blocker or extension system in the first milestone; evaluate later with security and performance review.

### Settings
- Theme and accent editor.
- Search engine selection.
- Startup behavior and session restore.
- Downloads location.
- Privacy and site permissions.
- Keyboard shortcut reference.
- About page with **AghaBanafshi Browser** branding and version.

## Performance principles

A rich feature set must not mean a permanently busy browser.

- Keep the native shell small and use the Windows WebView2 engine rather than embedding a second Chromium distribution.
- Create webviews lazily; do not pre-open tabs or pre-render hidden pages.
- Suspend or throttle background tabs when the platform API allows it; discard inactive tabs only with clear user-facing behavior.
- Avoid polling loops, autoplay, animated backgrounds, and unnecessary timers.
- Use local assets and cache theme settings; do not fetch fonts or UI assets at startup.
- Keep the UI responsive and use asynchronous file/database operations.
- Store bookmarks, history, settings, and sessions in a small local SQLite database or compact JSON files; choose SQLite when data volume and concurrent writes justify it.
- Measure idle CPU, memory per tab, startup time, and tab-switch latency on a defined Windows test machine. Do not promise fixed RAM/CPU numbers: websites and WebView2 renderer processes determine much of the usage.

## Portable data layout

```text
AghaBanafshiBrowser/
├── AghaBanafshiBrowser.exe
├── runtime/                 # WebView2 Fixed Version Runtime (release package)
└── UserData/                # created on first launch, kept beside the app
    ├── BrowserData/
    ├── Downloads/
    ├── Themes/
    └── Settings/
```

The app should use a portable user-data directory beside the executable. If the folder is read-only, show a clear error and offer a user-profile fallback rather than silently losing data. Never store secrets in plain text.

## Milestones

1. **Foundation:** branded app shell, portable paths, reliable Windows build, WebView2 runtime detection.
2. **Browser chrome:** address/search bar, navigation controls, first-class tab strip, New Tab page.
3. **Personal features:** bookmarks, history, downloads, session restore, theme editor.
4. **Privacy & polish:** private windows, permissions, data controls, keyboard shortcuts, accessibility.
5. **Portable release:** bundle and validate WebView2 Fixed Version Runtime, package ZIP, test on clean Windows machines.

## Definition of done

A feature is not complete until it works in a Windows build, persists correctly after restart where applicable, has keyboard/accessibility behavior, and does not introduce unnecessary idle CPU work.


## Strict portable-storage rule

**All AghaBanafshi Browser-owned data must stay beside the executable.** For example, when the user runs `D:\\Browser\\AghaBanafshiBrowser.exe`, all writable browser data belongs under `D:\\Browser\\UserData\\`. Do not use Windows AppData, Documents, roaming profiles, or the current working directory for browser-owned data.

- WebView2 profile directory: `UserData/WebView2/` — cookies, cache, local storage, IndexedDB, and website profile data.
- `UserData/Settings/` — preferences and configuration.
- `UserData/Themes/` — custom themes.
- `UserData/History/` — browsing history.
- `UserData/Bookmarks/` — bookmarks and folders.
- `UserData/Sessions/` — session and tab restore data.
- `UserData/Downloads/` — default downloads directory.

Resolve the root from the running executable's parent directory, never from the process working directory. Create required directories on startup. If the portable directory is not writable, show a clear error and stop rather than silently writing profile data to AppData. Private windows must use a separate temporary, non-persistent context and must not write into the normal profile. Cookie and site-data persistence must be verified by closing and reopening the app on Windows.

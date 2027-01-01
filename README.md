# AghaBanafshi Browser

A Windows-first browser project written in Rust.

## Current milestone

The first milestone establishes the native Windows window and web-rendering layer using Tao + Wry (WebView2). It currently opens Google as a minimal browser-engine smoke test; tabs, navigation controls, bookmarks, downloads, and settings are planned for later milestones.

## Portable folder layout

```text
AghaBanafshiBrowser/
├── AghaBanafshiBrowser.exe
└── runtime/
    └── ... WebView2 Fixed Version Runtime files ...
```

The app checks for a sibling `runtime` folder and configures WebView2 to use it. If that folder is absent, WebView2 falls back to the runtime installed on Windows. Therefore, the current CI artifact is an executable build, not yet a self-contained portable package. The fixed-version runtime must be obtained from Microsoft's official WebView2 distribution and packaged in a later release step.

## Build

Requirements:
- Windows 10/11
- Rust stable with the MSVC toolchain
- Microsoft Edge WebView2 Runtime (unless a fixed-version runtime is bundled)

Run:

```powershell
cargo build --release
```

The executable is created at `target/release/aghabanafshi-browser.exe`.

## Roadmap

- [ ] Custom browser toolbar and address bar
- [ ] Back, forward, reload, and home
- [ ] Tabs
- [ ] Bookmarks and history
- [ ] Download manager
- [ ] Settings and search-engine selection
- [ ] Bundle WebView2 Fixed Version Runtime for a self-contained portable release
- [ ] Windows release packaging

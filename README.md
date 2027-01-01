# AghaBanafshi Browser

**A lightweight, customizable, Windows-first portable browser built with Rust.**

The product identity is **AghaBanafshi Browser** (short brand: **AB Browser**).

## Product direction

The goal is a premium-feeling browser with multiple tabs, custom themes, a capable New Tab page, bookmarks, history, downloads, privacy controls, and session restore — while keeping idle background work as close to zero as practical.

## Technology

- Rust native shell: Tao + Wry
- Windows web engine: Microsoft Edge WebView2
- Release target: Windows x64, portable folder/ZIP
- No bundled Chromium copy in the initial architecture

## Portable layout (target)

```text
AghaBanafshiBrowser/
├── AghaBanafshiBrowser.exe
├── runtime/                 # WebView2 Fixed Version Runtime
└── UserData/                # settings, themes, history, bookmarks, downloads
```

The current prototype checks for a sibling `runtime` folder. If it is absent, WebView2 falls back to the runtime installed on Windows. The current CI artifact is therefore an executable build, not yet a self-contained portable package. A later release milestone must bundle and validate the official WebView2 Fixed Version Runtime.

## Performance approach

- Lazy-create tabs; do not pre-open hidden pages.
- Throttle or suspend background tabs where supported.
- Avoid busy polling, autoplay, animated backgrounds, and remote UI assets.
- Keep the native shell small and use WebView2 already designed for Windows.
- Measure real idle CPU, memory per tab, startup, and tab-switch latency. Actual resource use depends heavily on the websites opened; no fixed RAM/CPU guarantee is claimed.

## Build

Requirements:
- Windows 10/11
- Rust stable with the MSVC toolchain
- Microsoft Edge WebView2 Runtime (unless a fixed-version runtime is bundled)

```powershell
cargo build --release
```

The executable is created at `target/release/aghabanafshi-browser.exe`.

## Product plan

See [docs/PRODUCT_PLAN.md](docs/PRODUCT_PLAN.md) for the UI direction, planned features, portable data layout, and performance principles. Default settings are in [config/default.json](config/default.json).

## Milestones

- [x] Rust + Tao/Wry foundation
- [x] Windows x64 CI build workflow
- [x] Product plan and default configuration
- [ ] Branded browser toolbar and address/search bar
- [ ] Multiple tabs and New Tab page
- [ ] Navigation controls and keyboard shortcuts
- [ ] Themes and custom theme editor
- [ ] Bookmarks, history, downloads, and session restore
- [ ] Privacy controls and private windows
- [ ] WebView2 Fixed Version Runtime packaging and clean-machine testing

# AghaBanafshi Browser

A Windows browser shell built with Rust, Tao and Wry/WebView2.

## Current architecture

- The browser pages are native WebView2 child views. Website content is **not** loaded inside HTML iframes.
- Each tab owns an independent WebView2 instance and its own back/forward navigation stack.
- The toolbar communicates with the native Rust host through WebView IPC.
- Google is the default search engine. Bing and DuckDuckGo can be selected in settings.
- Release builds use the Windows GUI subsystem, so no console window is opened.

## Portable profile

Extract the ZIP and run `AghaBanafshiBrowser.exe`. The app creates its profile beside the executable:

```
AghaBanafshiBrowser/
├── AghaBanafshiBrowser.exe
├── runtime/             # optional WebView2 Fixed Runtime
└── UserData/
    ├── WebView2/        # cookies, cache, local storage and site data
    ├── Settings/
    ├── Themes/
    ├── History/
    ├── Bookmarks/
    ├── Sessions/
    └── Downloads/
```

The app does not intentionally fall back to AppData. The folder must be writable. Keep the complete folder together when moving or backing up the browser.

If a `runtime` folder containing Microsoft's WebView2 Fixed Version Runtime is placed beside the EXE, the app uses it. Otherwise Windows needs a compatible Evergreen WebView2 Runtime installed. The GitHub build currently does not redistribute Microsoft's runtime.

## Implemented in this build

- Native WebView2 page views and multiple independent tabs
- Google search by default, with Bing and DuckDuckGo options
- Address bar, direct URL navigation, home, reload, back and forward
- Tab creation, selection and closing
- Bookmarks and a local history list
- Four visual themes
- Ctrl+L, Ctrl+T and Ctrl+W shortcuts
- Portable WebView2 profile beside the executable
- Hidden release console window

## Known gaps — not yet a full replacement for Chrome/Edge

This is an early browser build, not a security-hardened mainstream browser. A production-ready browser still needs tested download management, popup/new-window handling, permission UI, password/autofill management, extension support, crash recovery, full session restore, browser update infrastructure, and extensive security and compatibility testing. Some of these are currently delegated to WebView2 defaults or are not implemented. Do not use this build for sensitive tasks until it has been independently tested.

## Build

Install stable Rust and Microsoft C++ build tools, then run:

```powershell
cargo build --release --target x86_64-pc-windows-msvc
```

GitHub Actions builds Windows x64 and uploads a portable ZIP to the `v1.0.0` release.

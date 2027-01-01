# AghaBanafshi Browser

A lightweight Windows browser shell built with Rust, Tao and Wry/WebView2.

## Portable folder
Extract the release ZIP and run `AghaBanafshiBrowser.exe`. The app creates its profile beside the executable:

```
AghaBanafshiBrowser/
├── AghaBanafshiBrowser.exe
└── UserData/
    ├── WebView2/     # cookies, cache, local storage and site data
    ├── Settings/
    ├── Themes/
    ├── History/
    ├── Bookmarks/
    ├── Sessions/
    └── Downloads/
```

No AppData fallback is configured. The folder must be writable. Keep the complete folder together when moving or backing up the browser. Windows may provide the WebView2 runtime; this release does not bundle Microsoft's Fixed Version Runtime.

## Features
- Four themes: midnight, ocean, forest and light
- Tab strip, create and close tabs
- Address/search bar and quick links
- Bookmarks and history
- Ctrl+L, Ctrl+T and Ctrl+W shortcuts
- Portable WebView2 profile beside the executable

## Known limitations
Page content currently uses an embedded web frame. Websites that prohibit framing through X-Frame-Options or Content-Security-Policy may not display. Back/forward navigation and a native download manager are not implemented. This first release is not a security-hardened replacement for a mainstream browser.

## Build
Install stable Rust and Microsoft C++ build tools, then run `cargo build --release`.
GitHub Actions builds Windows x64 and attaches a portable ZIP to the v1.0.0 release.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{env, fs, path::PathBuf, process::Command};
use tao::{
    dpi::{LogicalPosition, LogicalSize},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    window::{Window, WindowBuilder},
};
use wry::{Rect, WebContext, WebView, WebViewBuilder};

const CHROME_HEIGHT: f64 = 190.0;
const HOME_HTML: &str = r#"<!doctype html><html lang="fa" dir="rtl"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>خانه</title><style>
*{box-sizing:border-box}body{margin:0;min-height:100vh;background:radial-gradient(ellipse at 50% 0,#292044,transparent 58%),#0d1018;color:#f5f4fb;font:15px Segoe UI,Tahoma,sans-serif;display:grid;place-items:center}.wrap{text-align:center;width:min(760px,90vw);padding:50px 20px}.logo{font-size:clamp(28px,5vw,46px);font-weight:850;letter-spacing:-1.5px}.logo b{color:#a88bff}.sub{color:#9699ad;margin:12px 0 34px}.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(125px,1fr));gap:13px;margin-top:28px}.tile{display:block;text-decoration:none;color:#eee;background:#191d2b;border:1px solid #30364a;border-radius:16px;padding:22px 10px;transition:.18s}.tile:hover{transform:translateY(-3px);border-color:#9b7bff;background:#22243a}.tile strong{display:block;font-size:23px;color:#b29cff;margin-bottom:8px}.tile small{color:#a5a7b8}
</style><body><main class="wrap"><div class="logo">AGHA<b>BANAFSHI</b></div><div class="sub">یک فضای ساده و سریع برای وب‌گردی</div><div class="grid"><a class="tile" href="https://www.google.com"><strong>G</strong><small>Google</small></a><a class="tile" href="https://www.youtube.com"><strong>▶</strong><small>YouTube</small></a><a class="tile" href="https://github.com"><strong>⌘</strong><small>GitHub</small></a><a class="tile" href="https://wikipedia.org"><strong>W</strong><small>Wikipedia</small></a></div></main></body></html>"#;

#[derive(Debug)]
enum UserEvent { Command(String) }

struct PortablePaths { runtime: PathBuf, profile: PathBuf, downloads: PathBuf }
impl PortablePaths {
    fn beside_executable() -> Result<Self, Box<dyn std::error::Error>> {
        let root = env::current_exe()?.parent().ok_or("Executable directory not found")?.to_path_buf();
        let user_data = root.join("UserData");
        let profile = user_data.join("WebView2");
        for dir in [
            profile.clone(), user_data.join("Settings"), user_data.join("Themes"),
            user_data.join("History"), user_data.join("Bookmarks"),
            user_data.join("Sessions"), user_data.join("Downloads"),
        ] { fs::create_dir_all(dir)?; }
        Ok(Self { runtime: root.join("runtime"), profile, downloads: user_data.join("Downloads") })
    }
}

fn bounds(width: f64, height: f64, y: f64) -> Rect {
    Rect {
        position: LogicalPosition::new(0.0, y).into(),
        size: LogicalSize::new(width.max(1.0), height.max(1.0)).into(),
    }
}

fn content_bounds(window: &Window) -> Rect {
    let size = window.inner_size().to_logical::<f64>(window.scale_factor());
    bounds(size.width, size.height - CHROME_HEIGHT, CHROME_HEIGHT)
}

fn safe_download_path(downloads: &PathBuf, suggested: &str) -> PathBuf {
    let cleaned: String = suggested.chars()
        .map(|c| if c.is_control() || r#"<>:"/\\|?*"#.contains(c) { '_' } else { c })
        .collect();
    let cleaned_path = PathBuf::from(cleaned);
    let name = cleaned_path.file_name().and_then(|n| n.to_str())
        .filter(|n| !n.is_empty()).unwrap_or("download.bin");
    let original = PathBuf::from(name);
    let stem = original.file_stem().and_then(|s| s.to_str()).unwrap_or("download");
    let ext = original.extension().and_then(|s| s.to_str());
    let mut candidate = downloads.join(name);
    let mut index = 1u32;
    while candidate.exists() {
        let next = match ext {
            Some(ext) => format!("{stem} ({index}).{ext}"),
            None => format!("{stem} ({index})"),
        };
        candidate = downloads.join(next);
        index += 1;
    }
    candidate
}

fn create_tab(
    window: &Window,
    context: &mut WebContext,
    rect: Rect,
    downloads: PathBuf,
    proxy: tao::event_loop::EventLoopProxy<UserEvent>,
) -> Result<WebView, wry::Error> {
    let started_proxy = proxy.clone();
    WebViewBuilder::new_with_web_context(context)
        .with_download_started_handler(move |url, path| {
            let suggested = path.file_name().and_then(|n| n.to_str()).unwrap_or("download.bin");
            let destination = safe_download_path(&downloads, suggested);
            *path = destination.clone();
            let event = serde_json::json!({
                "event": "started", "url": url,
                "path": destination.to_string_lossy().to_string()
            });
            let _ = started_proxy.send_event(UserEvent::Command(format!("__download__{}", event)));
            true
        })
        .with_download_completed_handler(move |url, path, success| {
            let event = serde_json::json!({
                "event": "completed", "url": url,
                "path": path.map(|p| p.to_string_lossy().to_string()),
                "success": success
            });
            let _ = proxy.send_event(UserEvent::Command(format!("__download__{}", event)));
        })
        .with_html(HOME_HTML)
        .with_bounds(rect)
        .build_as_child(window)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let paths = PortablePaths::beside_executable()?;
    if paths.runtime.is_dir() {
        env::set_var("WEBVIEW2_BROWSER_EXECUTABLE_FOLDER", &paths.runtime);
    }

    let mut event_builder = EventLoopBuilder::<UserEvent>::with_user_event();
    let event_loop = event_builder.build();
    let proxy = event_loop.create_proxy();
    let window = WindowBuilder::new()
        .with_title("AghaBanafshi Browser")
        .with_inner_size(LogicalSize::new(1360.0, 900.0))
        .with_min_inner_size(LogicalSize::new(820.0, 560.0))
        .build(&event_loop)?;

    let mut context = WebContext::new(Some(paths.profile));
    let ipc_proxy = proxy.clone();
    let chrome = WebViewBuilder::new_with_web_context(&mut context)
        .with_html(include_str!("../ui/index.html"))
        .with_bounds(bounds(1360.0, CHROME_HEIGHT, 0.0))
        .with_ipc_handler(move |request| {
            let _ = ipc_proxy.send_event(UserEvent::Command(request.body().clone()));
        })
        .build_as_child(&window)?;

    let mut tabs = vec![create_tab(&window, &mut context, content_bounds(&window), paths.downloads.clone(), proxy.clone())?];
    let mut active: usize = 0;
    tabs[0].set_visible(true)?;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::UserEvent(UserEvent::Command(raw)) => {
                if let Some(payload) = raw.strip_prefix("__download__") {
                    let script = format!("window.onNativeDownloadEvent && window.onNativeDownloadEvent({payload})");
                    let _ = chrome.evaluate_script(&script);
                    return;
                }
                let Ok(message) = serde_json::from_str::<serde_json::Value>(&raw) else { return; };
                let kind = message.get("type").and_then(|v| v.as_str()).unwrap_or("");
                match kind {
                    "open_downloads" => { let _ = Command::new("explorer.exe").arg(&paths.downloads).spawn(); }
                    "new" => {
                        if let Ok(view) = create_tab(&window, &mut context, content_bounds(&window), paths.downloads.clone(), proxy.clone()) {
                            for (i, tab) in tabs.iter().enumerate() { let _ = tab.set_visible(false); if i == active { let _ = tab.set_visible(false); } }
                            tabs.push(view);
                            active = tabs.len() - 1;
                            let _ = tabs[active].set_visible(true);
                        }
                    }
                    "navigate" => {
                        if let Some(url) = message.get("url").and_then(|v| v.as_str()) {
                            if let Some(tab) = tabs.get(active) { let _ = tab.load_url(url); let _ = tab.focus(); }
                        }
                    }
                    "back" => if let Some(tab) = tabs.get(active) { let _ = tab.evaluate_script("history.back()"); },
                    "forward" => if let Some(tab) = tabs.get(active) { let _ = tab.evaluate_script("history.forward()"); },
                    "reload" => if let Some(tab) = tabs.get(active) { let _ = tab.evaluate_script("location.reload()"); },
                    "home" => if let Some(tab) = tabs.get(active) { let _ = tab.load_html(HOME_HTML); },
                    "select" => {
                        if let Some(index) = message.get("index").and_then(|v| v.as_u64()) {
                            let next = (index as usize).min(tabs.len().saturating_sub(1));
                            if next != active {
                                if let Some(old) = tabs.get(active) { let _ = old.set_visible(false); }
                                active = next;
                                if let Some(current) = tabs.get(active) { let _ = current.set_visible(true); }
                            }
                        }
                    }
                    "close" => {
                        if tabs.len() > 1 {
                            let index = message.get("index").and_then(|v| v.as_u64()).unwrap_or(active as u64) as usize;
                            if index < tabs.len() {
                                tabs.remove(index);
                                if active > index { active -= 1; } else if active >= tabs.len() { active = tabs.len() - 1; }
                                if let Some(current) = tabs.get(active) { let _ = current.set_visible(true); }
                            }
                        } else if let Some(tab) = tabs.first() { let _ = tab.load_html(HOME_HTML); }
                    }
                    _ => {}
                }
            }
            Event::WindowEvent { event: WindowEvent::Resized(_), .. } => {
                let size = window.inner_size().to_logical::<f64>(window.scale_factor());
                let _ = chrome.set_bounds(bounds(size.width, CHROME_HEIGHT, 0.0));
                let rect = content_bounds(&window);
                for tab in &tabs { let _ = tab.set_bounds(rect); }
            }
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                *control_flow = ControlFlow::Exit;
            }
            _ => {}
        }
    });
}

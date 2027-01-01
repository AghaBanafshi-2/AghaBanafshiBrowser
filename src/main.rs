use std::{env, error::Error, fs, path::PathBuf};
use tao::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::WindowBuilder,
};
use wry::{WebContext, WebViewBuilder};

struct PortablePaths {
    root: PathBuf,
    runtime: PathBuf,
    user_data: PathBuf,
    webview_data: PathBuf,
}

impl PortablePaths {
    fn beside_executable() -> Result<Self, Box<dyn Error>> {
        let exe = env::current_exe()?;
        let root = exe
            .parent()
            .ok_or("Could not locate the executable directory")?
            .to_path_buf();

        let paths = Self {
            runtime: root.join("runtime"),
            user_data: root.join("UserData"),
            webview_data: root.join("UserData").join("WebView2"),
            root,
        };

        // Keep all browser-owned writable data beside the executable.
        for directory in [
            paths.user_data.clone(),
            paths.webview_data.clone(),
            paths.user_data.join("Settings"),
            paths.user_data.join("Themes"),
            paths.user_data.join("History"),
            paths.user_data.join("Bookmarks"),
            paths.user_data.join("Sessions"),
            paths.user_data.join("Downloads"),
        ] {
            fs::create_dir_all(directory)?;
        }

        Ok(paths)
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let paths = PortablePaths::beside_executable()?;

    // Optional bundled WebView2 Fixed Version Runtime.
    if paths.runtime.is_dir() {
        env::set_var("WEBVIEW2_BROWSER_EXECUTABLE_FOLDER", &paths.runtime);
    }

    let event_loop = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title("AghaBanafshi Browser")
        .with_inner_size(tao::dpi::LogicalSize::new(1280.0, 800.0))
        .build(&event_loop)?;

    // WebView2 stores cookies, cache, local storage, and site data in this
    // portable profile directory instead of the user's Windows AppData.
    let mut web_context = WebContext::new(Some(paths.webview_data.clone()));
    let _webview = WebViewBuilder::new_with_web_context(&mut web_context)
        .with_url("https://www.google.com")
        .build(&window)?;

    // Keep the context and its data directory alive for the lifetime of the app.
    let _portable_root = paths.root;
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        if let Event::WindowEvent {
            event: WindowEvent::CloseRequested,
            ..
        } = event
        {
            *control_flow = ControlFlow::Exit;
        }
    });
}

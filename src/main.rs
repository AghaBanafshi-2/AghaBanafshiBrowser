use std::{env, path::PathBuf};
use tao::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::WindowBuilder,
};
use wry::WebViewBuilder;

fn main() -> wry::Result<()> {
    // Portable layout:
    // AghaBanafshiBrowser.exe
    // runtime/   (optional WebView2 Fixed Version Runtime)
    let exe_dir = env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(PathBuf::from));

    if let Some(dir) = exe_dir {
        let runtime = dir.join("runtime");
        if runtime.is_dir() {
            env::set_var("WEBVIEW2_BROWSER_EXECUTABLE_FOLDER", runtime);
        }
    }

    let event_loop = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title("AghaBanafshi Browser")
        .with_inner_size(tao::dpi::LogicalSize::new(1280.0, 800.0))
        .build(&event_loop)
        .expect("Could not create browser window");

    let _webview = WebViewBuilder::new()
        .with_url("https://www.google.com")
        .build(&window)?;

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

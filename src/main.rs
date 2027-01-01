use std::{env, error::Error, fs, path::PathBuf};
use tao::{event::{Event, WindowEvent}, event_loop::{ControlFlow, EventLoop}, window::WindowBuilder};
use wry::{WebContext, WebViewBuilder};

struct PortablePaths { root: PathBuf, runtime: PathBuf, webview_data: PathBuf }
impl PortablePaths {
    fn beside_executable() -> Result<Self, Box<dyn Error>> {
        let root=env::current_exe()?.parent().ok_or("Could not locate executable directory")?.to_path_buf();
        let user_data=root.join("UserData");
        let webview_data=user_data.join("WebView2");
        for folder in [webview_data.clone(),user_data.join("Settings"),user_data.join("Themes"),user_data.join("History"),user_data.join("Bookmarks"),user_data.join("Sessions"),user_data.join("Downloads")] { fs::create_dir_all(folder)?; }
        Ok(Self{runtime:root.join("runtime"),root,webview_data})
    }
}
fn main()->Result<(),Box<dyn Error>>{
    let paths=PortablePaths::beside_executable()?;
    if paths.runtime.is_dir(){env::set_var("WEBVIEW2_BROWSER_EXECUTABLE_FOLDER",&paths.runtime);}
    let event_loop=EventLoop::new();
    let window=WindowBuilder::new().with_title("AghaBanafshi Browser").with_inner_size(tao::dpi::LogicalSize::new(1360.0,860.0)).with_min_inner_size(tao::dpi::LogicalSize::new(900.0,620.0)).build(&event_loop)?;
    let mut web_context=WebContext::new(Some(paths.webview_data.clone()));
    let _webview=WebViewBuilder::new_with_web_context(&mut web_context).with_html(include_str!("../ui/index.html"))?.with_devtools(cfg!(debug_assertions)).build(&window)?;
    let _portable_root=paths.root;
    event_loop.run(move|event,_,control_flow|{*control_flow=ControlFlow::Wait;if let Event::WindowEvent{event:WindowEvent::CloseRequested,..}=event{*control_flow=ControlFlow::Exit;}});
}

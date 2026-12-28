#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use include_dir::{include_dir, Dir};
use percent_encoding::percent_decode_str;
use std::{error::Error, net::SocketAddr, path::PathBuf, thread};
use tiny_http::{Header, Response, Server};
use url::Url;
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy},
    window::{Fullscreen, Window, WindowAttributes},
};
use wry::{WebContext, WebView, WebViewBuilder};
#[cfg(target_os = "windows")]
use wry::WebViewBuilderExtWindows;

static WEB_ROOT: Dir<'_> = include_dir!("$OUT_DIR/webroot");

fn start_local_server() -> Result<String, Box<dyn Error + Send + Sync>> {
    let server = Server::http("127.0.0.1:0")?;
    let address: SocketAddr = server.server_addr().to_ip()
        .ok_or("Local HTTP server did not bind to an IP address")?;
    let base_url = format!("http://127.0.0.1:{}/", address.port());

    thread::Builder::new().name("poker-kloo-local-web".to_string()).spawn(move || {
        for request in server.incoming_requests() {
            let parsed = Url::parse(&format!("http://localhost{}", request.url()));
            let path = parsed.ok()
                .map(|url| percent_decode_str(url.path()).decode_utf8_lossy().into_owned())
                .unwrap_or_else(|| "/".to_string());
            let relative = path.trim_start_matches('/');
            let relative = if relative.is_empty() { "index.html" } else { relative };

            if let Some(file) = WEB_ROOT.get_file(relative) {
                let mime = mime_guess::from_path(relative).first_or_octet_stream();
                let response = Response::from_data(file.contents().to_vec()).with_header(
                    Header::from_bytes("Content-Type", mime.as_ref()).expect("valid Content-Type header"));
                let _ = request.respond(response);
            } else {
                let response = Response::from_string("Not Found").with_status_code(404).with_header(
                    Header::from_bytes("Content-Type", "text/plain; charset=utf-8").expect("valid Content-Type header"));
                let _ = request.respond(response);
            }
        }
    })?;
    Ok(base_url)
}

const INIT_SCRIPT: &str = r##"
(() => {
  const install = () => {
    const host = document.head || document.documentElement;
    if (host && !document.getElementById("pk-rust-window-cleanup")) {
      const style = document.createElement("style");
      style.id = "pk-rust-window-cleanup";
      style.textContent = `
        html, body { margin:0!important; padding:0!important; width:100%!important; height:100%!important; overflow:hidden!important; scrollbar-width:none!important; }
        html::-webkit-scrollbar, body::-webkit-scrollbar, *::-webkit-scrollbar { display:none!important; width:0!important; height:0!important; }
        #root, #stage, #stage.land, #stage.port { outline:none!important; box-shadow:none!important; }
        #stage.land, #stage.port { border:0!important; padding:0!important; }
      `;
      host.appendChild(style);
    }

    const splash = document.getElementById("splash");
    if (!splash) return;
    let button = document.getElementById("sp-fs-btn");
    if (!button) {
      button = document.createElement("div");
      button.id = "sp-fs-btn";
      button.style.cssText = [
        "position:absolute","top:2.2%","right:2.5%",
        "width:clamp(42px,6vh,60px)","height:clamp(42px,6vh,60px)",
        "z-index:950","display:flex","align-items:center",
        "justify-content:center","box-sizing:border-box",
        "background:rgba(15,15,15,.78)",
        "border:2.5px solid rgba(245,215,127,.88)",
        "border-radius:12px","cursor:pointer","pointer-events:auto"
      ].join(";");
      splash.appendChild(button);
    }
    if (button.dataset.pkRustCloseInstalled === "1") return;
    button.dataset.pkRustCloseInstalled = "1";
    const mark = document.createElement("span");
    mark.setAttribute("aria-hidden", "true");
    mark.textContent = "×";
    mark.style.cssText = "font:900 34px/1 Arial,sans-serif;color:#F5D77F;text-shadow:0 1px 3px #000";
    button.replaceChildren(mark);
    button.setAttribute("role", "button");
    button.setAttribute("aria-label", "Закрыть приложение");
    button.title = "Закрыть приложение";
  };

  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", install, {once:true});
  install();
  if (document.documentElement) new MutationObserver(install).observe(document.documentElement, {childList:true,subtree:true});

  document.addEventListener("click", event => {
    const button = event.target && event.target.closest ? event.target.closest("#sp-fs-btn") : null;
    if (!button) return;
    event.preventDefault();
    event.stopPropagation();
    event.stopImmediatePropagation();
    if (window !== window.top) {
      window.top.postMessage({type:"pk-rust-close-app"}, location.origin);
    } else if (window.ipc && typeof window.ipc.postMessage === "function") {
      window.ipc.postMessage("pk-close-app");
    }
  }, true);

  window.addEventListener("message", event => {
    if (window !== window.top || event.origin !== location.origin) return;
    if (!event.data || event.data.type !== "pk-rust-close-app") return;
    if (window.ipc && typeof window.ipc.postMessage === "function") window.ipc.postMessage("pk-close-app");
  });
})();
"##;

#[derive(Debug)]
enum UserEvent { ShowWindow }

struct App {
    window: Option<Window>,
    webview: Option<WebView>,
    web_context: Option<WebContext>,
    origin: String,
    proxy: EventLoopProxy<UserEvent>,
}

impl ApplicationHandler<UserEvent> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() { return; }

        // Match the proven startup sequence used by the working Poker KLOO Rust app:
        // create the hidden window first, then enter borderless fullscreen immediately.
        let attrs: WindowAttributes = Window::default_attributes()
            .with_title("Poker KLOO ALL")
            .with_visible(false)
            .with_inner_size(LogicalSize::new(1440.0, 900.0))
            .with_min_inner_size(LogicalSize::new(960.0, 640.0));

        let window = event_loop.create_window(attrs).expect("failed to create Poker KLOO window");
        window.set_fullscreen(Some(Fullscreen::Borderless(None)));

        let proxy = self.proxy.clone();
        let mut builder = WebViewBuilder::new_with_web_context(
            self.web_context.as_mut().expect("WebView context missing"))
            .with_url(&format!("{}3D/online/index.html", self.origin))
            .with_background_color((0, 0, 0, 255))
            .with_initialization_script_for_main_only(INIT_SCRIPT, false)
            .with_on_page_load_handler(move |event, _url| {
                if matches!(event, wry::PageLoadEvent::Finished) {
                    let _ = proxy.send_event(UserEvent::ShowWindow);
                }
            })
            .with_ipc_handler(|request| {
                if request.body() == "pk-close-app" { std::process::exit(0); }
            });

        #[cfg(target_os = "windows")]
        {
            builder = builder.with_browser_accelerator_keys(false).with_default_context_menus(false);
        }

        let webview = builder.build(&window).expect("failed to create Poker KLOO WebView");
        self.window = Some(window);
        self.webview = Some(webview);
    }

    fn user_event(&mut self, _event_loop: &ActiveEventLoop, event: UserEvent) {
        match event {
            UserEvent::ShowWindow => if let Some(window) = &self.window {
                window.set_visible(true);
                window.focus_window();
            },
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: winit::window::WindowId, event: WindowEvent) {
        if matches!(event, WindowEvent::CloseRequested) { event_loop.exit(); }
    }
}

fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let local_app_data = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from).ok_or("Windows LOCALAPPDATA directory is unavailable")?;
    let webview_data_dir = local_app_data.join("PokerKlooALL").join("WebView2");
    std::fs::create_dir_all(&webview_data_dir)?;
    let web_context = WebContext::new(Some(webview_data_dir));
    let origin = start_local_server()?;
    let event_loop = EventLoop::<UserEvent>::with_user_event().build()?;
    event_loop.set_control_flow(ControlFlow::Wait);
    let proxy = event_loop.create_proxy();
    let mut app = App {
        window: None, webview: None, web_context: Some(web_context), origin, proxy
    };
    event_loop.run_app(&mut app)?;
    Ok(())
}

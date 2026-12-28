use include_dir::{include_dir, Dir};
use percent_encoding::percent_decode_str;
use std::{error::Error, net::SocketAddr, path::PathBuf, thread};
use tao::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    window::{Fullscreen, WindowBuilder},
};
use tiny_http::{Header, Response, Server};
use url::Url;
use wry::{WebContext, WebViewBuilder};

static WEB_ROOT: Dir<'_> = include_dir!("$OUT_DIR/webroot");

fn start_local_server() -> Result<String, Box<dyn Error + Send + Sync>> {
    let server = Server::http("127.0.0.1:0")?;
    let address: SocketAddr = server
        .server_addr()
        .to_ip()
        .ok_or("Local HTTP server did not bind to an IP address")?;
    let base_url = format!("http://127.0.0.1:{}/", address.port());

    thread::Builder::new()
        .name("poker-kloo-local-web".to_string())
        .spawn(move || {
            for request in server.incoming_requests() {
                let parsed = Url::parse(&format!("http://localhost{}", request.url()));
                let path = parsed
                    .ok()
                    .map(|url| percent_decode_str(url.path()).decode_utf8_lossy().into_owned())
                    .unwrap_or_else(|| "/".to_string());

                let relative = path.trim_start_matches('/');
                let relative = if relative.is_empty() { "index.html" } else { relative };

                if let Some(file) = WEB_ROOT.get_file(relative) {
                    let mime = mime_guess::from_path(relative).first_or_octet_stream();
                    let response = Response::from_data(file.contents().to_vec()).with_header(
                        Header::from_bytes("Content-Type", mime.as_ref())
                            .expect("valid Content-Type header"),
                    );
                    let _ = request.respond(response);
                } else {
                    let response = Response::from_string("Not Found")
                        .with_status_code(404)
                        .with_header(
                            Header::from_bytes("Content-Type", "text/plain; charset=utf-8")
                                .expect("valid Content-Type header"),
                        );
                    let _ = request.respond(response);
                }
            }
        })?;

    Ok(base_url)
}

fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let start_url = start_local_server()?;
    let local_app_data = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .ok_or("Windows LOCALAPPDATA directory is unavailable")?;
    let webview_data_dir = local_app_data.join("PokerKlooALL").join("WebView2");
    std::fs::create_dir_all(&webview_data_dir)?;
    let mut web_context = WebContext::new(Some(webview_data_dir));
    let event_loop = EventLoopBuilder::<()>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let window = WindowBuilder::new()
        .with_visible(false)
        .with_title("Poker KLOO ALL")
        .with_decorations(false)
        .with_fullscreen(Some(Fullscreen::Borderless(None)))
        .build(&event_loop)?;

    // Keep the native window hidden until the page has finished loading.
    // This prevents the unpainted WebView surface from flashing white at startup.
    let page_load_proxy = proxy.clone();
    let _webview = WebViewBuilder::with_web_context(&mut web_context)
        .with_background_color((0, 0, 0, 255))
        .with_on_page_load_handler(move |event, _url| {
            if matches!(event, wry::PageLoadEvent::Finished) {
                let _ = page_load_proxy.send_event(());
            }
        })
        .with_initialization_script_for_main_only(
            r##"
            (() => {
              const removeOuterFrame = () => {
                const host = document.head || document.documentElement;
                if (!host || document.getElementById("pk-rust-no-outer-frame")) return;
                const style = document.createElement("style");
                style.id = "pk-rust-no-outer-frame";
                style.textContent = "html,body,#root{margin:0!important;padding:0!important;border:0!important;outline:0!important;background:#000!important}#stage,#stage.land,#stage.port{margin:0!important;border:0!important;padding:0!important;outline:0!important;box-shadow:none!important}";
                host.appendChild(style);
              };

              const install = () => {
                removeOuterFrame();
                const splash = document.getElementById("splash");
                if (!splash) return;

                let button = document.getElementById("sp-fs-btn");
                if (!button) {
                  button = document.createElement("div");
                  button.id = "sp-fs-btn";
                  button.style.cssText = [
                    "position:absolute",
                    "top:2.2%",
                    "right:2.5%",
                    "width:clamp(42px,6vh,60px)",
                    "height:clamp(42px,6vh,60px)",
                    "z-index:950",
                    "display:flex",
                    "align-items:center",
                    "justify-content:center",
                    "box-sizing:border-box",
                    "background:rgba(15,15,15,.78)",
                    "border:2.5px solid rgba(245,215,127,.88)",
                    "border-radius:12px",
                    "cursor:pointer",
                    "pointer-events:auto"
                  ].join(";");
                  splash.appendChild(button);
                }

                // Mark before changing children: otherwise the observer would
                // observe its own innerHTML change and lock the WebView in a loop.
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

              const observe = () => {
                if (!document.documentElement) return;
                const observer = new MutationObserver(install);
                observer.observe(document.documentElement, {
                  childList: true, subtree: true
                });
                install();
              };

              if (document.readyState === "loading") {
                document.addEventListener("DOMContentLoaded", observe, { once: true });
              } else {
                observe();
              }

              document.addEventListener("click", event => {
                const button = event.target && event.target.closest
                  ? event.target.closest("#sp-fs-btn") : null;
                if (!button) return;
                event.preventDefault();
                event.stopPropagation();
                event.stopImmediatePropagation();
                if (window !== window.top) {
                  // Online play is hosted in a same-origin iframe. Relay the
                  // close request to the top-level WebView before using IPC.
                  window.top.postMessage({ type: "pk-rust-close-app" }, location.origin);
                } else if (window.ipc && typeof window.ipc.postMessage === "function") {
                  window.ipc.postMessage("pk-close-app");
                }
              }, true);

              // Only the top-level document talks to native IPC. This makes
              // the online close button reliable even when WebView2 exposes
              // the IPC bridge only in the main frame.
              window.addEventListener("message", event => {
                if (window !== window.top || event.origin !== location.origin) return;
                if (!event.data || event.data.type !== "pk-rust-close-app") return;
                if (window.ipc && typeof window.ipc.postMessage === "function") {
                  window.ipc.postMessage("pk-close-app");
                }
              });
            })();
            "##,
            false,
        )
        .with_ipc_handler(|request| {
            if request.body() == "pk-close-app" {
                std::process::exit(0);
            }
        })
        .with_url(&start_url)
        .build(&window)?;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::UserEvent(()) => {
                // Reassert borderless fullscreen while the window is still hidden;
                // some Windows setups apply the initial fullscreen request only after showing.
                window.set_fullscreen(Some(Fullscreen::Borderless(None)));
                window.set_visible(true);
                window.set_focus();
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => *control_flow = ControlFlow::Exit,
            _ => {}
        }
    });
}

use include_dir::{include_dir, Dir};
use percent_encoding::percent_decode_str;
use std::{error::Error, net::SocketAddr, thread};
use tao::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::{Fullscreen, WindowBuilder},
};
use tiny_http::{Header, Response, Server};
use url::Url;
use wry::WebViewBuilder;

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
    let event_loop = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title("Poker KLOO ALL")
        .with_decorations(false)
        .with_fullscreen(Some(Fullscreen::Borderless(None)))
        .build(&event_loop)?;

    // The splash-screen control replaces the ineffective browser fullscreen button.
    // Its click is handled by the native window and terminates this EXE.
    let _webview = WebViewBuilder::new()
        .with_background_color((0, 0, 0, 255))
        .with_initialization_script_for_main_only(
            r##"
            (() => {
              const install = () => {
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
                if (window.ipc && typeof window.ipc.postMessage === "function") {
                  window.ipc.postMessage("pk-close-app");
                }
              }, true);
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
        if let Event::WindowEvent {
            event: WindowEvent::CloseRequested,
            ..
        } = event
        {
            *control_flow = ControlFlow::Exit;
        }
    });
}

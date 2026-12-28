use include_dir::{include_dir, Dir};
use percent_encoding::percent_decode_str;
use std::{error::Error, net::SocketAddr, thread};
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::WindowBuilder,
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
        .with_inner_size(LogicalSize::new(1280.0, 800.0))
        .with_min_inner_size(LogicalSize::new(800.0, 600.0))
        .build(&event_loop)?;

    let _webview = WebViewBuilder::new()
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

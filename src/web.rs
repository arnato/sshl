use std::borrow::Cow;
use std::path::Path;

use rust_embed::RustEmbed;
use serde::{Deserialize, Serialize};
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoop};
use tao::window::WindowBuilder;
use wry::http::{Method, Request, Response, StatusCode};
use wry::WebViewBuilder;
#[cfg(target_os = "linux")]
use tao::platform::unix::WindowExtUnix;
#[cfg(target_os = "linux")]
use wry::WebViewBuilderExtUnix;

use crate::config::{Config, Host};
use crate::terminal;

#[derive(RustEmbed)]
#[folder = "web/dist/"]
struct Assets;

#[derive(Serialize)]
struct HostsPayload<'a> {
    path: &'a str,
    hosts: &'a [Host],
}

#[derive(Deserialize)]
struct OpenReq {
    alias: String,
}

type Res = Response<Cow<'static, [u8]>>;

fn reply(status: StatusCode, mime: &str, body: impl Into<Cow<'static, [u8]>>) -> Res {
    Response::builder()
        .status(status)
        .header("Content-Type", mime)
        .body(body.into())
        .unwrap()
}

fn json_error(status: StatusCode, msg: &str) -> Res {
    let body = serde_json::json!({ "error": msg }).to_string().into_bytes();
    reply(status, "application/json", body)
}

fn asset(path: &str) -> Res {
    let name = path.trim_start_matches('/');
    let name = if name.is_empty() { "index.html" } else { name };
    // Fallback a index.html per le route lato client (SPA).
    let (name, file) = match Assets::get(name) {
        Some(f) => (name, f),
        None => match Assets::get("index.html") {
            Some(f) => ("index.html", f),
            None => return json_error(StatusCode::NOT_FOUND, "asset non trovato"),
        },
    };
    let mime = mime_for(name);
    reply(StatusCode::OK, mime, file.data.into_owned())
}

fn mime_for(name: &str) -> &'static str {
    match name.rsplit('.').next().unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "ico" => "image/x-icon",
        "woff2" => "font/woff2",
        _ => "application/octet-stream",
    }
}

/// Gestisce una richiesta del frontend. Separata dal webview per poterla testare.
fn handle(cfg: &Config, path_label: &str, req: &Request<Vec<u8>>) -> Res {
    let path = req.uri().path();
    match (req.method(), path) {
        (&Method::GET, "/api/hosts") => {
            let body = serde_json::to_vec(&HostsPayload { path: path_label, hosts: &cfg.hosts })
                .unwrap_or_default();
            reply(StatusCode::OK, "application/json", body)
        }
        (&Method::POST, "/api/open") => {
            let Ok(r) = serde_json::from_slice::<OpenReq>(req.body()) else {
                return json_error(StatusCode::BAD_REQUEST, "richiesta non valida");
            };
            // Si apre solo un alias presente nel config: mai input arbitrario.
            if !cfg.hosts.iter().any(|h| h.alias == r.alias) {
                return json_error(StatusCode::NOT_FOUND, "host sconosciuto");
            }
            match terminal::open_ssh(&r.alias) {
                Ok(()) => reply(StatusCode::OK, "application/json", b"{\"ok\":true}".to_vec()),
                Err(e) => json_error(StatusCode::INTERNAL_SERVER_ERROR, &e),
            }
        }
        (&Method::GET, p) if !p.starts_with("/api/") => asset(p),
        _ => json_error(StatusCode::NOT_FOUND, "non trovato"),
    }
}

pub fn run(cfg: Config, path: &Path) -> ! {
    let label = crate::short_path(&path.to_string_lossy());

    let event_loop = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title("sshl")
        .with_inner_size(LogicalSize::new(1000.0, 640.0))
        .build(&event_loop)
        .expect("impossibile creare la finestra");

    let builder = WebViewBuilder::new()
        .with_custom_protocol("app".into(), move |_id, req| handle(&cfg, &label, &req))
        .with_url("app://localhost/");

    #[cfg(not(target_os = "linux"))]
    let webview = builder.build(&window);
    #[cfg(target_os = "linux")]
    let webview = builder.build_gtk(window.default_vbox().expect("vbox gtk"));
    let _webview = webview.expect("impossibile creare il webview");

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        if let Event::WindowEvent { event: WindowEvent::CloseRequested, .. } = event {
            *control_flow = ControlFlow::Exit;
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> Config {
        Config {
            hosts: vec![Host { alias: "web1".into(), hostname: Some("10.0.0.1".into()), ..Default::default() }],
        }
    }

    fn req(method: Method, uri: &str, body: &str) -> Request<Vec<u8>> {
        Request::builder().method(method).uri(uri).body(body.as_bytes().to_vec()).unwrap()
    }

    #[test]
    fn hosts_endpoint_returns_json() {
        let r = handle(&cfg(), "~/.ssh/config", &req(Method::GET, "app://localhost/api/hosts", ""));
        assert_eq!(r.status(), StatusCode::OK);
        let v: serde_json::Value = serde_json::from_slice(r.body()).unwrap();
        assert_eq!(v["hosts"][0]["alias"], "web1");
        assert_eq!(v["path"], "~/.ssh/config");
    }

    #[test]
    fn open_rejects_unknown_alias() {
        let r = handle(&cfg(), "x", &req(Method::POST, "app://localhost/api/open", r#"{"alias":"evil; calc"}"#));
        assert_eq!(r.status(), StatusCode::NOT_FOUND);
    }

    #[test]
    fn open_rejects_bad_body() {
        let r = handle(&cfg(), "x", &req(Method::POST, "app://localhost/api/open", "not json"));
        assert_eq!(r.status(), StatusCode::BAD_REQUEST);
    }
}

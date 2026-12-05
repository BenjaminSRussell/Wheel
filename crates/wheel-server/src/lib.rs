//! Tiny static file server for the built Decision Wheel.
//!
//! Mirrors what `start-server.js` (live-server `--port=8080 --host=127.0.0.1 --cors`)
//! provided: serve a directory on 127.0.0.1:8080 with permissive CORS. Added:
//! correct MIME types (notably `application/wasm`), `nosniff`, no directory
//! escape, `PORT` / `HOST` environment overrides.

use std::path::{Component, Path, PathBuf};
use tiny_http::{Header, Method, Request, Response, StatusCode};

pub const DEFAULT_PORT: u16 = 8080;
pub const DEFAULT_HOST: &str = "127.0.0.1";

pub fn mime_for(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("html" | "htm") => "text/html; charset=utf-8",
        Some("js" | "mjs") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("json" | "map") => "application/json; charset=utf-8",
        Some("wasm") => "application/wasm",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("ico") => "image/x-icon",
        Some("txt") => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

fn percent_decode(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            let hex = s.get(i + 1..i + 3)?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// Map a request URL to a file under `root`; `None` if it would escape `root`
/// or is malformed. `/` and directories map to `index.html`.
pub fn resolve(root: &Path, url: &str) -> Option<PathBuf> {
    let path_part = url.split(['?', '#']).next().unwrap_or("");
    let decoded = percent_decode(path_part)?;
    if decoded.contains('\0') || decoded.contains('\\') {
        return None;
    }
    let mut out = root.to_path_buf();
    for comp in Path::new(decoded.trim_start_matches('/')).components() {
        match comp {
            Component::Normal(c) => out.push(c),
            Component::CurDir => {}
            _ => return None,
        }
    }
    if out.is_dir() {
        out.push("index.html");
    }
    Some(out)
}

fn header(name: &str, value: &str) -> Header {
    Header::from_bytes(name.as_bytes(), value.as_bytes()).expect("static header is valid")
}

fn with_common_headers<R: std::io::Read>(mut r: Response<R>) -> Response<R> {
    r.add_header(header("Access-Control-Allow-Origin", "*"));
    r.add_header(header("X-Content-Type-Options", "nosniff"));
    r.add_header(header("Cache-Control", "no-cache"));
    r
}

/// Serve one request from `root`.
pub fn handle(root: &Path, req: Request) {
    let head = *req.method() == Method::Head;
    let result = if matches!(req.method(), Method::Get | Method::Head) {
        match resolve(root, req.url()).filter(|p| p.is_file()) {
            Some(p) => match std::fs::read(&p) {
                Ok(bytes) => {
                    let mut r = with_common_headers(Response::from_data(if head {
                        Vec::new()
                    } else {
                        bytes
                    }));
                    r.add_header(header("Content-Type", mime_for(&p)));
                    req.respond(r)
                }
                Err(_) => req.respond(with_common_headers(
                    Response::from_string("not found").with_status_code(StatusCode(404)),
                )),
            },
            None => req.respond(with_common_headers(
                Response::from_string("not found").with_status_code(StatusCode(404)),
            )),
        }
    } else if *req.method() == Method::Options {
        let mut r = with_common_headers(Response::empty(204));
        r.add_header(header("Access-Control-Allow-Methods", "GET, HEAD, OPTIONS"));
        req.respond(r)
    } else {
        req.respond(with_common_headers(
            Response::from_string("method not allowed").with_status_code(StatusCode(405)),
        ))
    };
    if let Err(e) = result {
        eprintln!("response error: {e}");
    }
}

/// Bind and serve forever (one thread per request batch via tiny_http's incoming iterator).
pub fn serve(server: &tiny_http::Server, root: &Path) {
    for req in server.incoming_requests() {
        handle(root, req);
    }
}

/// Parse a port: `None`/empty -> default; invalid -> error message.
pub fn parse_port(v: Option<&str>) -> Result<u16, String> {
    match v.filter(|s| !s.is_empty()) {
        None => Ok(DEFAULT_PORT),
        Some(s) => s.parse::<u16>().map_err(|_| format!("invalid PORT: {s}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mime_types() {
        assert_eq!(mime_for(Path::new("a.wasm")), "application/wasm");
        assert_eq!(
            mime_for(Path::new("a.JS")),
            "text/javascript; charset=utf-8"
        );
        assert_eq!(mime_for(Path::new("a.html")), "text/html; charset=utf-8");
        assert_eq!(mime_for(Path::new("a.bin")), "application/octet-stream");
    }

    #[test]
    fn resolve_blocks_traversal() {
        let root = Path::new("dist");
        assert!(resolve(root, "/../secret").is_none());
        assert!(resolve(root, "/%2e%2e/secret").is_none());
        assert!(resolve(root, "/a/..\\b").is_none());
        assert!(resolve(root, "/%zz").is_none());
        assert_eq!(
            resolve(root, "/pkg/x.wasm?v=1").unwrap(),
            root.join("pkg").join("x.wasm")
        );
    }

    #[test]
    fn port_parsing() {
        assert_eq!(parse_port(None), Ok(8080));
        assert_eq!(parse_port(Some("")), Ok(8080));
        assert_eq!(parse_port(Some("4173")), Ok(4173));
        assert!(parse_port(Some("abc")).is_err());
        assert!(parse_port(Some("99999")).is_err());
    }
}

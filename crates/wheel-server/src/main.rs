//! `wheel-server [DIR]`: serve DIR (default `dist`, or `$WHEEL_DIST`) on
//! `$HOST:$PORT` (default 127.0.0.1:8080).

use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let port = match wheel_server::parse_port(std::env::var("PORT").ok().as_deref()) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("Error: {e}");
            return ExitCode::FAILURE;
        }
    };
    let host = std::env::var("HOST").unwrap_or_else(|_| wheel_server::DEFAULT_HOST.into());
    let root: PathBuf = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("WHEEL_DIST").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("dist"));
    if !root.join("index.html").is_file() {
        eprintln!(
            "Error: {} has no index.html (run `npm run build` first)",
            root.display()
        );
        return ExitCode::FAILURE;
    }
    let server = match tiny_http::Server::http((host.as_str(), port)) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Error: cannot bind {host}:{port}: {e}");
            return ExitCode::FAILURE;
        }
    };
    println!("Serving \"{}\" at http://{host}:{port}", root.display());
    wheel_server::serve(&server, &root);
    ExitCode::SUCCESS
}

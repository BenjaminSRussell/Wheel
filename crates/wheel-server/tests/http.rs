use std::path::PathBuf;
use std::sync::Arc;

fn start() -> (String, PathBuf) {
    let dir = std::env::temp_dir().join(format!("wheel-server-test-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("pkg")).unwrap();
    std::fs::write(dir.join("index.html"), "<h1>hi</h1>").unwrap();
    std::fs::write(dir.join("pkg/a.wasm"), [0u8, 0x61, 0x73, 0x6d]).unwrap();
    let server = Arc::new(tiny_http::Server::http("127.0.0.1:0").unwrap());
    let addr = format!("http://{}", server.server_addr().to_ip().unwrap());
    let (s, d) = (server.clone(), dir.clone());
    std::thread::spawn(move || wheel_server::serve(&s, &d));
    (addr, dir)
}

#[test]
fn serves_files_with_correct_headers() {
    let (base, _dir) = start();
    let r = ureq::get(&format!("{base}/")).call().unwrap();
    assert_eq!(r.header("content-type"), Some("text/html; charset=utf-8"));
    assert_eq!(r.header("access-control-allow-origin"), Some("*"));
    assert_eq!(r.header("x-content-type-options"), Some("nosniff"));
    assert_eq!(r.into_string().unwrap(), "<h1>hi</h1>");

    let w = ureq::get(&format!("{base}/pkg/a.wasm")).call().unwrap();
    assert_eq!(w.header("content-type"), Some("application/wasm"));
}

#[test]
fn missing_and_traversal_are_404() {
    let (base, _dir) = start();
    for p in ["/nope.js", "/%2e%2e/Cargo.toml", "/pkg"] {
        match ureq::get(&format!("{base}{p}")).call() {
            Err(ureq::Error::Status(404, _)) => {}
            other => panic!("{p}: {other:?}"),
        }
    }
}

#[test]
fn post_is_rejected() {
    let (base, _dir) = start();
    assert!(matches!(
        ureq::post(&format!("{base}/")).send_string("x"),
        Err(ureq::Error::Status(405, _))
    ));
}

use crate::json::{parse, Value};
use crate::nucleo::{demo, report};
use std::io::{Read, Write};
use std::net::TcpListener;
pub const PORT: u16 = 12070;
const PAGE: &str = include_str!("../web/page.html");

pub fn route(method: &str, path: &str, body: &str) -> (u16, &'static str, String) {
    match (method, path) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGE.to_string()),
        ("GET", "/api/health") => (200, "application/json",
            "{\"ok\":true,\"agente\":\"ara1207\",\"porta\":12070}".into()),
        ("GET", "/api/demo") => (200, "application/json", demo().to_json()),
        ("POST", "/api/report") => match parse(body).and_then(|v| report(&v)) {
            Ok(v) => (200, "application/json", v.to_json()),
            Err(e) => (400, "application/json",
                Value::Obj([("error".to_string(), Value::Str(e))].into_iter().collect()).to_json()),
        },
        _ => (404, "application/json", "{\"error\":\"not found\"}".into()),
    }
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORT))?;
    println!("ARA 1207 Customer Service Panel at http://127.0.0.1:{PORT}");
    for stream in listener.incoming() {
        let mut s = match stream { Ok(s) => s, Err(_) => continue };
        let mut buf = [0u8; 65536];
        let n = s.read(&mut buf).unwrap_or(0);
        let req = String::from_utf8_lossy(&buf[..n]).to_string();
        let mut parts = req.splitn(2, "\r\n\r\n");
        let head = parts.next().unwrap_or("");
        let body = parts.next().unwrap_or("");
        let mut line = head.split_whitespace();
        let method = line.next().unwrap_or("GET");
        let path = line.next().unwrap_or("/");
        let (code, ctype, payload) = route(method, path, body);
        let status = match code { 200 => "200 OK", 400 => "400 Bad Request", _ => "404 Not Found" };
        let resp = format!("HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}", payload.len());
        let _ = s.write_all(resp.as_bytes());
    }
    Ok(())
}

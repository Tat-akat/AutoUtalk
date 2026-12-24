// HTTP 小工具：响应 / CORS / 读请求体 / URL 解码 / 打开浏览器
use serde_json::{json, Value};
use tiny_http::{Header, Response};

pub(crate) fn cors(extra: Vec<Header>) -> Vec<Header> {
    let mut v = vec![
        Header::from_bytes(&b"Access-Control-Allow-Origin"[..], &b"*"[..]).unwrap(),
        Header::from_bytes(&b"Access-Control-Allow-Headers"[..], &b"*"[..]).unwrap(),
        Header::from_bytes(&b"Access-Control-Allow-Methods"[..], &b"GET, POST, OPTIONS"[..]).unwrap(),
        Header::from_bytes(&b"Access-Control-Allow-Private-Network"[..], &b"true"[..]).unwrap(),
    ];
    v.extend(extra);
    v
}

pub(crate) fn send(req: tiny_http::Request, status: u16, ctype: &str, body: String) {
    let mut resp = Response::from_string(body).with_status_code(status);
    let hs = cors(vec![
        Header::from_bytes(&b"Content-Type"[..], ctype.as_bytes()).unwrap(),
        Header::from_bytes(&b"Cache-Control"[..], &b"no-store"[..]).unwrap(),
    ]);
    for h in hs { resp.add_header(h); }
    let _ = req.respond(resp);
}

pub(crate) fn json_resp(req: tiny_http::Request, v: Value) { send(req, 200, "application/json; charset=utf-8", v.to_string()); }
pub(crate) fn err_resp(req: tiny_http::Request, code: u16, msg: &str) { send(req, code, "application/json; charset=utf-8", json!({ "ok": false, "error": msg }).to_string()); }

pub(crate) fn body_of(req: &mut tiny_http::Request) -> Value {
    let mut s = String::new();
    let _ = req.as_reader().read_to_string(&mut s);
    serde_json::from_str(&s).unwrap_or_else(|_| json!({}))
}

pub(crate) fn s(v: &Value, k: &str) -> String { v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string() }
pub(crate) fn b(v: &Value, k: &str) -> bool { v.get(k).and_then(|x| x.as_bool()).unwrap_or(false) }

pub(crate) fn urldecode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'%' if i + 2 < b.len() => {
                let h = std::str::from_utf8(&b[i + 1..i + 3]).unwrap_or("00");
                out.push(u8::from_str_radix(h, 16).unwrap_or(b'?'));
                i += 3;
            }
            b'+' => { out.push(b' '); i += 1; }
            c => { out.push(c); i += 1; }
        }
    }
    String::from_utf8_lossy(&out).to_string()
}

pub(crate) fn open_browser(url: &str) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        std::process::Command::new("cmd").args(["/C", "start", "", url])
            .creation_flags(0x0800_0000).spawn()?;
    }
    #[cfg(not(windows))]
    { let _ = std::process::Command::new("xdg-open").arg(url).spawn(); }
    Ok(())
}

// 本地控制台（单进程）：一个 http 服务 + 极简页面，多环境（多账号）互不干扰。
mod browser;
mod runner;
mod store;
mod ui;

use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tiny_http::{Header, Method, Response, Server};

fn cors(extra: Vec<Header>) -> Vec<Header> {
    let mut v = vec![
        Header::from_bytes(&b"Access-Control-Allow-Origin"[..], &b"*"[..]).unwrap(),
        Header::from_bytes(&b"Access-Control-Allow-Headers"[..], &b"*"[..]).unwrap(),
        Header::from_bytes(&b"Access-Control-Allow-Methods"[..], &b"GET, POST, OPTIONS"[..]).unwrap(),
        Header::from_bytes(&b"Access-Control-Allow-Private-Network"[..], &b"true"[..]).unwrap(),
    ];
    v.extend(extra);
    v
}

fn send(req: tiny_http::Request, status: u16, ctype: &str, body: String) {
    let mut resp = Response::from_string(body).with_status_code(status);
    let hs = cors(vec![
        Header::from_bytes(&b"Content-Type"[..], ctype.as_bytes()).unwrap(),
        Header::from_bytes(&b"Cache-Control"[..], &b"no-store"[..]).unwrap(),
    ]);
    for h in hs { resp.add_header(h); }
    let _ = req.respond(resp);
}

fn json_resp(req: tiny_http::Request, v: Value) { send(req, 200, "application/json; charset=utf-8", v.to_string()); }
fn err_resp(req: tiny_http::Request, code: u16, msg: &str) { send(req, code, "application/json; charset=utf-8", json!({ "ok": false, "error": msg }).to_string()); }

fn body_of(req: &mut tiny_http::Request) -> Value {
    let mut s = String::new();
    let _ = req.as_reader().read_to_string(&mut s);
    serde_json::from_str(&s).unwrap_or_else(|_| json!({}))
}

fn s(v: &Value, k: &str) -> String { v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string() }
fn b(v: &Value, k: &str) -> bool { v.get(k).and_then(|x| x.as_bool()).unwrap_or(false) }

fn resolve_root() -> PathBuf {
    if let Ok(p) = std::env::var("UTALK_ROOT") { if !p.is_empty() { return PathBuf::from(p); } }
    let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("."));
    let base = exe.parent().map(|p| p.to_path_buf()).unwrap_or_else(|| PathBuf::from("."));
    if base.join("utalk").join("autorun.mjs").exists() { return base; }
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    if cwd.join("utalk").join("autorun.mjs").exists() { return cwd; }
    if cwd.join("autorun.mjs").exists() { return cwd; }
    if let Some(p) = cwd.parent() {
        if p.join("utalk").join("autorun.mjs").exists() { return p.to_path_buf(); }
    }
    base
}

fn main() {
    let mut port: u16 = 8790;
    let args: Vec<String> = std::env::args().collect();
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--port" && i + 1 < args.len() {
            port = args[i + 1].parse().unwrap_or(8790);
            i += 2;
        } else { i += 1; }
    }
    let base = resolve_root();
    let utalk = if base.join("utalk").join("autorun.mjs").exists() { base.join("utalk") } else { base.clone() };
    if !utalk.join("envs").exists() { let _ = std::fs::create_dir_all(utalk.join("envs")); }

    let runs = runner::new_runs();
    let login_busy: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let login_msg: Arc<Mutex<std::collections::HashMap<String, String>>> = Arc::new(Mutex::new(std::collections::HashMap::new()));

    let addr = format!("127.0.0.1:{port}");
    let server = match Server::http(&addr) {
        Ok(s) => s,
        Err(e) => { eprintln!("端口 {port} 起不来: {e}"); std::process::exit(1); }
    };
    println!("Utalk Studio → http://{addr}");
    println!("数据目录: {}", utalk.display());
    let _ = open_browser(&format!("http://{addr}"));

    for mut req in server.incoming_requests() {
        let url = req.url().to_string();
        let path = url.split('?').next().unwrap_or("/").to_string();
        let query: std::collections::HashMap<String, String> = url.split_once('?').map(|(_, q)| {
            q.split('&').filter_map(|kv| kv.split_once('=')).map(|(k, v)| (k.to_string(), urldecode(v))).collect()
        }).unwrap_or_default();
        let method = req.method().clone();

        if method == Method::Options { send(req, 204, "text/plain", String::new()); continue; }

        match (method, path.as_str()) {
            (Method::Get, "/") | (Method::Get, "/index.html") => {
                send(req, 200, "text/html; charset=utf-8", ui::PAGE.to_string());
            }
            (Method::Get, "/api/envs") => {
                json_resp(req, json!({ "ok": true, "envs": store::list(&utalk), "root": utalk.to_string_lossy() }));
            }
            (Method::Post, "/api/envs/create") => {
                let v = body_of(&mut req);
                let name = { let n = s(&v, "name"); if n.is_empty() { "账号".to_string() } else { n } };
                match store::create(&utalk, &name) {
                    Ok(p) => json_resp(req, json!({ "ok": true, "id": p.file_name().and_then(|x| x.to_str()).unwrap_or("").to_string() })),
                    Err(e) => err_resp(req, 500, &e.to_string()),
                }
            }
            (Method::Post, "/api/login") => {
                let v = body_of(&mut req);
                let env = s(&v, "env");
                let dir = store::dir_of(&utalk, &env);
                if !dir.exists() { err_resp(req, 400, "环境不存在"); continue; }
                let busy = login_busy.lock().map(|m| m.contains(&env)).unwrap_or(false);
                if busy { json_resp(req, json!({ "ok": true, "busy": true })); continue; }
                if let Ok(mut m) = login_busy.lock() { m.push(env.clone()); }
                let (lb, lm, e2, d2) = (login_busy.clone(), login_msg.clone(), env.clone(), dir.clone());
                std::thread::spawn(move || {
                    let msg = match browser::login(&d2, 300) {
                        Ok(m) => m,
                        Err(e) => format!("登录失败: {e}"),
                    };
                    if let Ok(mut m) = lm.lock() { m.insert(e2.clone(), msg); }
                    if let Ok(mut m) = lb.lock() { m.retain(|x| x != &e2); }
                });
                json_resp(req, json!({ "ok": true, "busy": true, "msg": "已打开浏览器，请在其中登录" }));
            }
            (Method::Get, "/api/login/status") => {
                let env = query.get("env").cloned().unwrap_or_default();
                let dir = store::dir_of(&utalk, &env);
                let (ok, exp) = browser::env_login_status(&dir);
                let busy = login_busy.lock().map(|m| m.contains(&env)).unwrap_or(false);
                let msg = login_msg.lock().ok().and_then(|m| m.get(&env).cloned()).unwrap_or_default();
                json_resp(req, json!({ "ok": true, "logged": ok, "expire": exp, "busy": busy, "msg": msg }));
            }
            (Method::Post, "/api/run") => {
                let v = body_of(&mut req);
                let env = s(&v, "env");
                let dir = store::dir_of(&utalk, &env);
                if !dir.exists() { err_resp(req, 400, "环境不存在"); continue; }
                let mut a: Vec<String> = Vec::new();
                let groups = s(&v, "groups");
                if !groups.is_empty() { a.push("--groups".into()); a.push(groups); }
                let unit = s(&v, "unit");
                if !unit.is_empty() { a.push("--unit".into()); a.push(unit); }
                if b(&v, "all") { /* 默认就是全部 */ }
                if b(&v, "force") { a.push("--force".into()); }
                if b(&v, "pureOnly") { a.push("--pure-only".into()); }
                if b(&v, "dry") { a.push("--dry".into()); }
                let tts = s(&v, "tts");
                if !tts.is_empty() { a.push("--tts".into()); a.push(tts); }
                match runner::spawn(utalk.clone(), env.clone(), a, runs.clone()) {
                    Ok(_) => json_resp(req, json!({ "ok": true })),
                    Err(e) => err_resp(req, 400, &e),
                }
            }
            (Method::Post, "/api/stop") => {
                let v = body_of(&mut req);
                let env = s(&v, "env");
                match runner::stop(&env, &runs) { Ok(_) => json_resp(req, json!({ "ok": true })), Err(e) => err_resp(req, 400, &e) }
            }
            (Method::Get, "/api/log") => {
                let env = query.get("env").cloned().unwrap_or_default();
                let since: usize = query.get("since").and_then(|s| s.parse().ok()).unwrap_or(0);
                json_resp(req, runner::snapshot(&runs, &env, since));
            }
            (Method::Get, "/api/history") => {
                let env = query.get("env").cloned().unwrap_or_default();
                let dir = store::dir_of(&utalk, &env);
                let mut rows = store::history(&dir);
                rows.reverse();
                json_resp(req, json!({ "ok": true, "rows": rows }));
            }
            (Method::Get, "/api/groups") => {
                let env = query.get("env").cloned().unwrap_or_default();
                let dir = store::dir_of(&utalk, &env);
                let hist = store::history(&dir);
                let done: std::collections::HashMap<String, Value> = hist.iter()
                    .filter_map(|r| r.get("gid").and_then(|g| g.as_str()).map(|g| (g.to_string(), r.get("score").cloned().unwrap_or(Value::Null))))
                    .collect();
                let mut units = Vec::new();
                for u in store::catalog(&dir, &utalk) {
                    let mut nodes = Vec::new();
                    if let Some(ns) = u.get("nodes").and_then(|c| c.as_array()) {
                        for n in ns {
                            let mut groups = Vec::new();
                            if let Some(gs) = n.get("groups").and_then(|c| c.as_array()) {
                                for g in gs {
                                    let gid = g.get("id").and_then(|x| x.as_str()).unwrap_or("").to_string();
                                    if gid.is_empty() { continue; }
                                    groups.push(json!({
                                        "gid": gid,
                                        "name": g.get("name").cloned().unwrap_or(Value::Null),
                                        "tab": g.get("tab").cloned().unwrap_or(Value::Null),
                                        "base": g.get("base").cloned().unwrap_or(Value::Null),
                                        "done": done.contains_key(&gid),
                                        "score": done.get(&gid).cloned().unwrap_or(Value::Null),
                                    }));
                                }
                            }
                            nodes.push(json!({
                                "name": n.get("name").cloned().unwrap_or(Value::Null),
                                "url": n.get("id").cloned().unwrap_or(Value::Null),
                                "groups": groups
                            }));
                        }
                    }
                    units.push(json!({ "id": u.get("id"), "caption": u.get("name").cloned().unwrap_or(Value::Null), "nodes": nodes }));
                }
                json_resp(req, json!({ "ok": true, "units": units }));
            }
            (Method::Get, "/api/ai") => {
                let env = query.get("env").cloned().unwrap_or_default();
                let dir = store::dir_of(&utalk, &env);
                let v = store::ai_load(&dir, &utalk);
                let key = v.get("key").and_then(|s| s.as_str()).unwrap_or("");
                json_resp(req, json!({
                    "ok": true,
                    "base": v.get("base").cloned().unwrap_or(Value::Null),
                    "model": v.get("model").cloned().unwrap_or(Value::Null),
                    "header": v.get("header").cloned().unwrap_or(Value::Null),
                    "hasKey": !key.is_empty(),
                    "keyMask": if key.len() > 8 { format!("{}…{}", &key[..4], &key[key.len()-4..]) } else { String::new() },
                }));
            }
            (Method::Post, "/api/ai") => {
                let v = body_of(&mut req);
                let env = s(&v, "env");
                if env.is_empty() { err_resp(req, 400, "缺少 env"); continue; }
                let dir = store::dir_of(&utalk, &env);
                if !dir.exists() { err_resp(req, 400, "环境不存在"); continue; }
                match store::ai_save(&dir, &v) {
                    Ok(_) => json_resp(req, json!({ "ok": true })),
                    Err(e) => err_resp(req, 500, &e.to_string()),
                }
            }
            (Method::Get, "/api/health") => json_resp(req, json!({ "ok": true, "name": "utalk-studio", "root": utalk.to_string_lossy() })),
            _ => err_resp(req, 404, "not found"),
        }
    }
}

fn urldecode(s: &str) -> String {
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

fn open_browser(url: &str) -> std::io::Result<()> {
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

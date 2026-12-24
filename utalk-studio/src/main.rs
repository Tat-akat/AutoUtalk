// 本地控制台（单进程）：一个 http 服务 + 极简页面，多环境（多账号）互不干扰。
// 结构：main() 起服务 + 看门狗 → serve() 解析请求 → routes/{mod,update,uc}.rs 按域处理 → http.rs 是响应小工具。
mod browser;
mod course;
mod http;
mod routes;
mod runner;
mod store;
mod ui;

use http::*;
use serde_json::json;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tiny_http::{Method, Server};

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// 每个环境的内置浏览器 CDP 端口（env -> port）；窗口关了端口自然失效
static SHELLS: Mutex<Vec<(String, u16)>> = Mutex::new(Vec::new());

fn shell_port(env: &str) -> Option<u16> {
    SHELLS.lock().ok()?.iter().find(|(e, _)| e == env).map(|(_, p)| *p)
}

fn shell_set(env: &str, port: u16) {
    if let Ok(mut m) = SHELLS.lock() {
        m.retain(|(e, _)| e != env);
        m.push((env.to_string(), port));
    }
}

/// 这个目录是不是一套 utalk 脚本（整理后主脚本在 utalk\src\autorun.mjs）
fn has_autorun(dir: &std::path::Path) -> bool { dir.join("src").join("autorun.mjs").exists() }

fn resolve_root() -> PathBuf {
    if let Ok(p) = std::env::var("UTALK_ROOT") { if !p.is_empty() { return PathBuf::from(p); } }
    let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("."));
    let base = exe.parent().map(|p| p.to_path_buf()).unwrap_or_else(|| PathBuf::from("."));
    if has_autorun(&base.join("utalk")) { return base; }
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    if has_autorun(&cwd.join("utalk")) { return cwd; }
    if has_autorun(&cwd) { return cwd; }
    if let Some(p) = cwd.parent() {
        if has_autorun(&p.join("utalk")) { return p.to_path_buf(); }
    }
    base
}


/// 启动日志写文件（utalk\studio.log），超过 400 KB 先删掉重来。
fn logline(logfile: &std::path::Path, msg: &str) {
    use std::io::Write;
    if let Ok(m) = std::fs::metadata(logfile) { if m.len() > 400_000 { let _ = std::fs::remove_file(logfile); } }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(logfile) {
        let _ = writeln!(f, "{} {}", store::now(), msg);
    }
}
/// 总请求数（看门狗用来判断「启动后有没有浏览器来访问过」）。
static REQS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// 自检：裸 TcpStream 请求一次 /api/health（不依赖 curl），返回一行结论供日志用。
fn self_health(port: u16) -> String {
    use std::io::{Read, Write};
    let addr: std::net::SocketAddr = match format!("127.0.0.1:{port}").parse() {
        Ok(a) => a,
        Err(e) => return format!("bad addr: {e}"),
    };
    match std::net::TcpStream::connect_timeout(&addr, std::time::Duration::from_secs(3)) {
        Ok(mut s) => {
            let _ = s.set_read_timeout(Some(std::time::Duration::from_secs(3)));
            let _ = s.write_all(b"GET /api/health HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n");
            let mut buf = [0u8; 512];
            match s.read(&mut buf) {
                Ok(n) if n > 0 => format!("responded: {}", String::from_utf8_lossy(&buf[..n]).lines().next().unwrap_or("").trim()),
                Ok(_) => "connected but empty response".to_string(),
                Err(e) => format!("connected, read error: {e}"),
            }
        }
        Err(e) => format!("connect failed: {e}"),
    }
}

fn main() {
    let mut port: u16 = 8790;
    let mut open = true;
    let args: Vec<String> = std::env::args().collect();
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--port" && i + 1 < args.len() {
            port = args[i + 1].parse().unwrap_or(8790);
            i += 2;
        } else if args[i] == "--no-open" {
            open = false;   // 不自动弹浏览器（脚本 / 冒烟测试用）
            i += 1;
        } else { i += 1; }
    }
    let base = resolve_root();
    let utalk = if has_autorun(&base.join("utalk")) { base.join("utalk") } else { base.clone() };
    if !utalk.join("envs").exists() { let _ = std::fs::create_dir_all(utalk.join("envs")); }

    let runs = runner::new_runs();
    let login_busy: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let login_msg: Arc<Mutex<std::collections::HashMap<String, String>>> = Arc::new(Mutex::new(std::collections::HashMap::new()));

    let addr = format!("127.0.0.1:{port}");
    // 启动日志：更新重启后如果新进程没起来 / 端口被占，这里会有记录（utalk\studio.log）
    let logfile = utalk.join("studio.log");
    let logit = |msg: &str| logline(&logfile, msg);
    logit(&format!("boot v{VERSION} pid={} port={port} utalk={}", std::process::id(), utalk.display()));
    // 旧进程刚退出时端口/句柄可能还没完全释放：最多重试 40 次（约 20 秒），每次失败都记日志
    let mut srv = None;
    for attempt in 1..=40u32 {
        match Server::http(&addr) {
            Ok(s) => { srv = Some(s); break; }
            Err(e) => { logit(&format!("bind {addr} failed ({attempt}/40): {e}")); std::thread::sleep(std::time::Duration::from_millis(500)); }
        }
    }
    let mut server = match srv {
        Some(s) => s,
        None => { logit(&format!("bind {addr} failed after 40 tries, exit")); eprintln!("端口 {port} 起不来"); std::process::exit(1); }
    };
    let t_listen = std::time::Instant::now();
    logit(&format!("listening {addr}, open={open}"));
    println!("Utalk Studio → http://{addr}");
    println!("数据目录: {}", utalk.display());
    let url0 = format!("http://{addr}");
    if open {
        match open_browser(&url0) {
            Ok(_) => logit(&format!("open_browser {url0} ok")),
            Err(e) => logit(&format!("open_browser {url0} err: {e}")),
        }
    }

    // 看门狗：正常浏览器 1 秒内就会来请求。15 秒一条请求都没有 → 记下自检结果并再开一次浏览器（兜底）。
    // --no-open 时不弹浏览器，也就不需要看门狗。
    if open {
        let lf = logfile.clone(); let url1 = url0.clone();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_secs(15));
            let n = REQS.load(std::sync::atomic::Ordering::Relaxed);
            if n == 0 {
                logline(&lf, &format!("watchdog: 0 requests in 15s; self-probe {} ; reopening browser", self_health(port)));
                let _ = open_browser(&url1);
                logline(&lf, &format!("watchdog: reopened {url1}"));
            } else {
                logline(&lf, &format!("watchdog: ok, {n} requests in 15s"));
            }
        });
    }

    // 主循环：用 recv() 而不是 incoming_requests()。tiny_http 的 accept 线程遇到 accept 错误会直接退出，
    // incoming_requests() 随之结束（for 结束 → main 返回 → 进程静默退出，端口还占着）。这里拿到 Err 就重建监听器。
    loop {
        let req = match server.recv() {
            Ok(r) => r,
            Err(e) => {
                logit(&format!("server recv error: {e} — rebuilding listener"));
                drop(server);
                let mut again = None;
                for attempt in 1..=40u32 {
                    match Server::http(&addr) {
                        Ok(s) => { again = Some(s); break; }
                        Err(e2) => { logit(&format!("rebind {addr} failed ({attempt}/40): {e2}")); std::thread::sleep(std::time::Duration::from_millis(500)); }
                    }
                }
                match again {
                    Some(s) => { server = s; logit(&format!("rebound {addr}")); continue; }
                    None => { logit("rebind failed after 40 tries, exit"); std::process::exit(1); }
                }
            }
        };
        let n = REQS.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
        let m0 = req.method().as_str().to_string();
        let utalk2 = utalk.clone(); let runs2 = runs.clone(); let lb2 = login_busy.clone(); let lm2 = login_msg.clone();
        let base2 = base.clone();
        let path0 = req.url().to_string();
        if n <= 3 {
            logit(&format!("req#{n} {m0} {path0} +{}ms", t_listen.elapsed().as_millis()));
        }
        std::thread::spawn(move || {
            let t0 = std::time::Instant::now();
            serve(req, utalk2.clone(), runs2, lb2, lm2, port, base2);
            let ms = t0.elapsed().as_millis();
            if ms > 2500 {
                use std::io::Write;
                if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(utalk2.join("studio-slow.log")) {
                    let _ = writeln!(f, "{} {} {}ms", store::now(), path0, ms);
                }
            }
        });
    }
}

fn serve(req: tiny_http::Request, utalk: PathBuf, runs: runner::Runs, login_busy: Arc<Mutex<Vec<String>>>, login_msg: Arc<Mutex<std::collections::HashMap<String, String>>>, port: u16, base: PathBuf) {
    let url = req.url().to_string();
    let path = url.split('?').next().unwrap_or("/").to_string();
    let query: std::collections::HashMap<String, String> = url.split_once('?').map(|(_, q)| {
        q.split('&').filter_map(|kv| kv.split_once('=')).map(|(k, v)| (k.to_string(), urldecode(v))).collect()
    }).unwrap_or_default();
    let method = req.method().clone();

    if method == Method::Options { send(req, 204, "text/plain", String::new()); return; }

    // 依次交给各域；哪块接住就直接响应，没接住的请求原样退回来
    let req = match routes::route(req, method.clone(), path.clone(), query.clone(), utalk.clone(), runs.clone(), login_busy.clone(), login_msg.clone(), port, base.clone()) { Ok(()) => return, Err(r) => r };
    let req = match routes::update::route(req, method.clone(), path.clone(), query.clone(), utalk.clone(), runs.clone(), login_busy.clone(), login_msg.clone(), port, base.clone()) { Ok(()) => return, Err(r) => r };
    let req = match routes::uc::route(req, method.clone(), path.clone(), query.clone(), utalk.clone(), runs.clone(), login_busy.clone(), login_msg.clone(), port, base.clone()) { Ok(()) => return, Err(r) => r };

    match (method, path.as_str()) {
        (Method::Get, "/api/health") => json_resp(req, json!({ "ok": true, "name": "utalk-studio", "version": VERSION, "root": utalk.to_string_lossy() })),
        _ => err_resp(req, 404, "not found"),
    }
}

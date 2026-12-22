// 本地控制台（单进程）：一个 http 服务 + 极简页面，多环境（多账号）互不干扰。
mod browser;
mod course;
mod runner;
mod store;
mod ui;

use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tiny_http::{Header, Method, Response, Server};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const REPO: &str = "Tat-akat/AutoUtalk";

// 更新进度：/api/update/apply 立刻返回，后台线程推进度，前端轮询 /api/update/status
#[derive(Clone, Default)]
struct UpdState {
    busy: bool,
    stage: String,
    pct: f64,
    got: u64,
    total: u64,
    error: String,
    tag: String,
}
static UPD: Mutex<Option<UpdState>> = Mutex::new(None);

fn upd_get() -> UpdState {
    UPD.lock().ok().and_then(|m| m.clone()).unwrap_or_default()
}
fn upd_set(f: impl FnOnce(&mut UpdState)) {
    if let Ok(mut g) = UPD.lock() {
        let mut st = g.clone().unwrap_or_default();
        f(&mut st);
        *g = Some(st);
    }
}
fn mb(n: u64) -> f64 { n as f64 / 1_048_576.0 }

/// GitHub Release 资产下载的镜像前缀（空串 = 直连 GitHub）。更新前会并发测速，取最快的一个。
const GH_MIRRORS: &[(&str, &str)] = &[
    ("", "GitHub 直连"),
    ("https://gh-proxy.org/", "gh-proxy.org"),
    ("https://gh-proxy.com/", "gh-proxy.com"),
    ("https://ghfast.top/", "ghfast.top"),
    ("https://ghproxy.net/", "ghproxy.net"),
    ("https://mirror.ghproxy.com/", "mirror.ghproxy"),
    ("https://github.moeyy.xyz/", "moeyy.xyz"),
    ("https://gh.llkk.cc/", "gh.llkk.cc"),
    ("https://ghproxy.cc/", "ghproxy.cc"),
    ("https://gh-proxy.net/", "gh-proxy.net"),
];

/// 测一个下载源：用 HTTP Range 取前 128 KB（最多等 6 秒），返回 (可用 URL, 名称, 速度 B/s)，测不通速度记 0。
fn probe_mirror(asset: &str, prefix: &str, name: &str) -> (String, String, f64) {
    let u = format!("{}{}", prefix, asset);
    let out = std::process::Command::new("curl.exe")
        .args(["-sSL", "--ssl-no-revoke", "--max-time", "6", "-r", "0-131071", "-o", "NUL",
            "-w", "%{http_code} %{speed_download} %{size_download}",
            "-H", "User-Agent: AutoUtalk", &u])
        .output();
    let mut speed = 0.0f64;
    if let Ok(o) = out {
        let txt = String::from_utf8_lossy(&o.stdout).to_string();
        let p: Vec<&str> = txt.split_whitespace().collect();
        if p.len() >= 3 {
            let code = p[0].parse::<u32>().unwrap_or(0);
            let sp = p[1].parse::<f64>().unwrap_or(0.0);
            let sz = p[2].parse::<u64>().unwrap_or(0);
            // 200/206 且真的拿到了数据才算可用（错误页通常只有几 KB）
            if (code == 200 || code == 206) && sz >= 16_384 && sp > 0.0 { speed = sp; }
        }
    }
    (u, name.to_string(), speed)
}

fn head_size(url: &str) -> u64 {
    let out = std::process::Command::new("curl.exe")
        .args(["-sSIL", "--ssl-no-revoke", "--max-time", "25", url]).output();
    let mut total = 0u64;
    if let Ok(o) = out {
        for line in String::from_utf8_lossy(&o.stdout).lines() {
            let l = line.to_ascii_lowercase();
            if let Some(v) = l.strip_prefix("content-length:") {
                if let Ok(n) = v.trim().parse::<u64>() { total = n; }
            }
        }
    }
    total
}

fn find_app_root(dir: &std::path::Path) -> Option<PathBuf> {
    if dir.join("utalk-studio.exe").exists() { return Some(dir.to_path_buf()); }
    std::fs::read_dir(dir).ok()?
        .flatten()
        .map(|e| e.path())
        .find(|p| p.join("utalk-studio.exe").exists())
}

fn ver_gt(a: &str, b: &str) -> bool {
    let pa: Vec<i64> = a.trim_start_matches('v').split('.').map(|x| x.parse().unwrap_or(0)).collect();
    let pb: Vec<i64> = b.trim_start_matches('v').split('.').map(|x| x.parse().unwrap_or(0)).collect();
    for i in 0..pa.len().max(pb.len()) {
        let x = *pa.get(i).unwrap_or(&0);
        let y = *pb.get(i).unwrap_or(&0);
        if x != y { return x > y; }
    }
    false
}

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

// ---------- U校园（视听说教程）----------
// 脚本在 <utalk>/ucampus/scripts/，每个账号环境的会话与产物在 <env>/ucampus/
fn uc_root(utalk: &std::path::Path) -> PathBuf { utalk.join("ucampus") }
fn uc_home(utalk: &std::path::Path, env: &str) -> PathBuf { store::dir_of(utalk, env).join("ucampus") }
fn uc_key(env: &str) -> String { format!("uc:{env}") }
fn node_of(dir: &std::path::Path) -> String {
    if let Ok(p) = std::env::var("UTALK_NODE") { if !p.is_empty() { return p; } }
    let bundled = dir.join("runtime").join("node.exe");
    if bundled.exists() { return bundled.to_string_lossy().to_string(); }
    "node".to_string()
}
fn uc_session(home: &std::path::Path) -> Value {
    std::fs::read_to_string(home.join("session.json")).ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .unwrap_or_else(|| json!({}))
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
    logit(&format!("listening {addr}, opening browser"));
    println!("Utalk Studio → http://{addr}");
    println!("数据目录: {}", utalk.display());
    let url0 = format!("http://{addr}");
    match open_browser(&url0) {
        Ok(_) => logit(&format!("open_browser {url0} ok")),
        Err(e) => logit(&format!("open_browser {url0} err: {e}")),
    }

    // 看门狗：正常浏览器 1 秒内就会来请求。15 秒一条请求都没有 → 记下自检结果并再开一次浏览器（兜底）。
    {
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

fn serve(mut req: tiny_http::Request, utalk: PathBuf, runs: runner::Runs, login_busy: Arc<Mutex<Vec<String>>>, login_msg: Arc<Mutex<std::collections::HashMap<String, String>>>, port: u16, base: PathBuf) {
        let url = req.url().to_string();
        let path = url.split('?').next().unwrap_or("/").to_string();
        let query: std::collections::HashMap<String, String> = url.split_once('?').map(|(_, q)| {
            q.split('&').filter_map(|kv| kv.split_once('=')).map(|(k, v)| (k.to_string(), urldecode(v))).collect()
        }).unwrap_or_default();
        let method = req.method().clone();

        if method == Method::Options { send(req, 204, "text/plain", String::new()); return; }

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
                if !dir.exists() { err_resp(req, 400, "环境不存在"); return; }
                let busy = login_busy.lock().map(|m| m.contains(&env)).unwrap_or(false);
                if busy { json_resp(req, json!({ "ok": true, "busy": true })); return; }
                if let Ok(mut m) = login_busy.lock() { m.push(env.clone()); }
                let (lb, lm, e2, d2) = (login_busy.clone(), login_msg.clone(), env.clone(), dir.clone());
                std::thread::spawn(move || {
                    if let Ok(mut m) = lm.lock() { m.insert(e2.clone(), "正在启动浏览器…".into()); }
                    let rep_lm = lm.clone();
                    let rep_env = e2.clone();
                    let report = move |msg: &str| {
                        if let Ok(mut m) = rep_lm.lock() { m.insert(rep_env.clone(), msg.to_string()); }
                    };
                    let msg = match browser::login(&d2, 600, &report) {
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
                let ck = store::cookies(&dir);
                let open_id = ck.get("openId").and_then(|v| v.as_str()).unwrap_or("").to_string();
                let user_id = ck.get("userId").cloned().unwrap_or(Value::Null);
                // 是否已抓过 Utalk 自己的会话（切课程页链接要用）；没有时界面提示点「抓取登录态」
                let has_utalk = ck.pointer("/utalk.unipus.cn/UTalkSession").and_then(|v| v.as_str()).map(|s| !s.is_empty()).unwrap_or(false);
                // 新版（v2）：有 ticket 或 v2UserToken 就算抓过
                let has_v2 = ck.pointer("/utalk.unipus.cn/ticket").and_then(|v| v.as_str()).map(|s| !s.is_empty()).unwrap_or(false)
                    || ck.get("v2UserToken").and_then(|v| v.as_str()).map(|s| !s.is_empty()).unwrap_or(false);
                json_resp(req, json!({ "ok": true, "logged": ok, "expire": exp, "busy": busy, "msg": msg, "openId": open_id, "userId": user_id, "utalk": has_utalk, "v2": has_v2, "plat": course::plat_of(&dir) }));
            }
            (Method::Post, "/api/run") => {
                let v = body_of(&mut req);
                let env = s(&v, "env");
                let dir = store::dir_of(&utalk, &env);
                if !dir.exists() { err_resp(req, 400, "环境不存在"); return; }
                // 未登录就直接给可执行的提示，不要把 ENOENT 丢进日志
                let ckf = dir.join("cookies.json");
                if !ckf.exists() {
                    err_resp(req, 400, "这个环境还没有登录（找不到 cookies.json）。步骤：① 点顶部「打开内置浏览器」，在弹出的窗口里登录 Utalk；② 回主界面点「抓取登录态」，顶栏变绿「已登录 · uid …」；③ 再点「跑选中」。每个账号环境要各登录一次。");
                    return;
                }
                let has_csrf = std::fs::read_to_string(&ckf).ok()
                    .and_then(|t| serde_json::from_str::<Value>(&t).ok())
                    .map(|v| v.get("ucontent.unipus.cn").and_then(|d| d.get("csrftoken")).and_then(|s| s.as_str()).map(|s| !s.is_empty()).unwrap_or(false))
                    .unwrap_or(false);
                // 新版（v2）登录没有 ucontent 的 csrftoken：有 ticket 或 v2UserToken 也放行
                let has_v2 = std::fs::read_to_string(&ckf).ok()
                    .and_then(|t| serde_json::from_str::<Value>(&t).ok())
                    .map(|v| v.pointer("/utalk.unipus.cn/ticket").and_then(|s| s.as_str()).map(|s| !s.is_empty()).unwrap_or(false)
                        || v.get("v2UserToken").and_then(|s| s.as_str()).map(|s| !s.is_empty()).unwrap_or(false))
                    .unwrap_or(false);
                if !has_csrf && !has_v2 {
                    err_resp(req, 400, "cookies.json 不完整（没有 ucontent.unipus.cn 的 csrftoken）—— 在内置浏览器里重新登录后点一次「抓取登录态」。");
                    return;
                }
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
                let mut rows = store::history_filled(&dir);
                rows.reverse();
                json_resp(req, json!({ "ok": true, "rows": rows }));
            }
            (Method::Get, "/api/groups") => {
                let env = query.get("env").cloned().unwrap_or_default();
                let dir = store::dir_of(&utalk, &env);
                let hist = store::history_filled(&dir);
                let done: std::collections::HashMap<String, Value> = hist.iter()
                    .filter_map(|r| r.get("gid").and_then(|g| g.as_str()).map(|g| (g.to_string(), r.get("score").cloned().unwrap_or(Value::Null))))
                    .collect();
                let mut units = Vec::new();
                for u in course::ensure(&dir, &utalk) {
                    let mut nodes = Vec::new();
                    if let Some(ns) = u.get("nodes").and_then(|c| c.as_array()) {
                        for n in ns {
                            let mut groups = Vec::new();
                            if let Some(gs) = n.get("groups").and_then(|c| c.as_array()) {
                                for g in gs {
                                    let gid = g.get("id").and_then(|x| x.as_str()).unwrap_or("").to_string();
                                    // 空 id 的组直接跳过（以前这里是 return，会把整个请求挂死、不回任何响应）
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
            // 内置浏览器：app 模式窗口，负责登录 / 选课 / 选课时；应用只读它“在看什么”
            (Method::Post, "/api/shell") => {
                let v = body_of(&mut req);
                let env = s(&v, "env");
                let dir = store::dir_of(&utalk, &env);
                if !dir.exists() { err_resp(req, 400, "环境不存在"); return; }
                // 未指定地址时按平台打开对应入口：老版 Utalk / Utalk v2（新版）/ U校园
                let url = if s(&v, "url").is_empty() {
                    match course::plat_of(&dir).as_str() {
                        "utalk2" => "https://utalk.unipus.cn/v2/pc".to_string(),
                        "uc" => "https://ucloud.unipus.cn/portal/sso/login".to_string(),
                        _ => "https://utalk.unipus.cn".to_string(),
                    }
                } else { s(&v, "url") };
                match browser::open_shell(&dir, &url) {
                    Ok(port) => { shell_set(&env, port); json_resp(req, json!({ "ok": true, "port": port })) }
                    Err(e) => err_resp(req, 400, &e),
                }
            }
            (Method::Post, "/api/shell/harvest") => {
                let v = body_of(&mut req);
                let env = s(&v, "env");
                let dir = store::dir_of(&utalk, &env);
                if !dir.exists() { err_resp(req, 400, "环境不存在"); return; }
                let port = match shell_port(&env) { Some(p) => p, None => { err_resp(req, 400, "请先打开内置浏览器并在里面登录"); return; } };
                match browser::harvest(&dir, port) {
                    Ok(msg) => json_resp(req, json!({ "ok": true, "msg": msg })),
                    Err(e) => err_resp(req, 400, &e),
                }
            }
            // 内置浏览器没有地址栏：应用界面把当前网址显示出来，并允许改地址「前往」/ 复制
            (Method::Post, "/api/shell/nav") => {
                let v = body_of(&mut req);
                let env = s(&v, "env");
                let port = match shell_port(&env) { Some(p) => p, None => { err_resp(req, 400, "请先打开内置浏览器"); return; } };
                let url = s(&v, "url");
                let new_tab = v.get("newTab").and_then(|x| x.as_bool()).unwrap_or(false);
                let r = if new_tab { browser::shell_new_tab(port, &url) } else { browser::shell_nav(port, &url) };
                match r {
                    Ok(u) => json_resp(req, json!({ "ok": true, "url": u })),
                    Err(e) => err_resp(req, 400, &e),
                }
            }
            (Method::Get, "/api/shell") => {
                let env = query.get("env").cloned().unwrap_or_default();
                let port = shell_port(&env);
                if port.is_none() {
                    json_resp(req, json!({ "ok": true, "open": false, "pages": [] }));
                    return;
                }
                let port = port.unwrap();
                let pages = browser::shell_pages(port);
                let mut pick = Value::Null;
                for p in &pages {
                    let u = p.get("url").and_then(|x| x.as_str()).unwrap_or("");
                    if u.contains("courseware/") { pick = p.clone(); break; }
                    if pick.is_null() && u.contains("unipus") { pick = p.clone(); }
                }
                let pu = pick.get("url").and_then(|x| x.as_str()).unwrap_or("").to_string();
                let (cid, class_id) = course::parse_url(&pu);
                let tut = course::query_num(&pu, "tutorialId=");
                let assign = course::assignment_id(&pu);
                let dir = store::dir_of(&utalk, &env);
                json_resp(req, json!({
                    "ok": true, "open": !pages.is_empty(), "port": port,
                    "pages": pages, "url": pu, "title": pick.get("title").cloned().unwrap_or(Value::Null),
                    "courseId": cid, "classId": class_id, "tutorialId": tut, "assignmentId": assign,
                    "plat": course::plat_of(&dir),
                }));
            }
            // 切换当前账号的 Utalk 平台版本（utalk 老版 | utalk2 新版）
            (Method::Post, "/api/plat") => {
                let v = body_of(&mut req);
                let env = s(&v, "env");
                let dir = store::dir_of(&utalk, &env);
                if !dir.exists() { err_resp(req, 400, "环境不存在"); return; }
                let p = s(&v, "plat");
                if p != "utalk" && p != "utalk2" { err_resp(req, 400, "plat 只能是 utalk 或 utalk2"); return; }
                match course::set_plat(&dir, &p) {
                    Ok(_) => json_resp(req, json!({ "ok": true, "plat": p })),
                    Err(e) => err_resp(req, 400, &e.to_string()),
                }
            }
            (Method::Get, "/api/course") => {
                let env = query.get("env").cloned().unwrap_or_default();
                let dir = store::dir_of(&utalk, &env);
                let (cid, class_id) = course::course_of(&dir);
                let cfg = course::config(&dir);
                json_resp(req, json!({
                    "ok": true,
                    "courseId": cid,
                    "classId": class_id,
                    "name": cfg.get("courseName").cloned().unwrap_or(Value::Null),
                    "plat": course::plat_of(&dir),
                }));
            }
            (Method::Post, "/api/course") => {                let v = body_of(&mut req);
                let env = s(&v, "env");
                let dir = store::dir_of(&utalk, &env);
                if !dir.exists() { err_resp(req, 400, "环境不存在"); return; }
                let input = s(&v, "url");
                if input.trim().is_empty() { err_resp(req, 400, "请粘贴课程或课时链接"); return; }
                let (mut cid, mut class_id) = course::parse_url(&input);
                // 也允许直接粘贴 course-v1:... 或纯数字 classId
                if cid.is_empty() && input.trim().starts_with("course-v1:") { cid = input.trim().to_string(); }
                if class_id.is_empty() && input.trim().chars().all(|c| c.is_ascii_digit()) && !input.trim().is_empty() {
                    class_id = input.trim().to_string();
                }
                if cid.is_empty() && class_id.is_empty() && course::assignment_id(&input).is_empty() && !course::is_v2_url(&input) {
                    err_resp(req, 400, "链接里没找到 course-v1:… / tutorialId=… / cid=…；请在浏览器里打开该课程的任意一个课时，再复制地址栏整条链接");
                    return;
                }
                // 新版（Utalk v2）：链接来自 utalk.unipus.cn/v2/pc（taskView/<assignmentId>/…、course-detail/<cid>/<assignmentId>/…）
                // 或 _utalk2_default 播放页（#/course-v1:…/courseware/…）
                let v2 = s(&v, "plat") == "utalk2" || course::is_v2_url(&input) || course::plat_of(&dir) == "utalk2";
                if v2 {
                    let assign = course::assignment_id(&input);
                    let direct = input.contains("_utalk2_default") && !cid.is_empty();
                    let try_once = |dir: &std::path::Path| -> Result<(Vec<Value>, String, String), String> {
                        if direct {
                            let (u, n) = course::fetch_v2(dir, &cid, &class_id)?;
                            return Ok((u, n, cid.clone()));
                        }
                        if !assign.is_empty() {
                            let (c, _n0) = course::resolve_v2(dir, &assign)?;
                            let (u, n) = course::fetch_v2(dir, &c, &class_id)?;
                            return Ok((u, n, c));
                        }
                        if !cid.is_empty() {
                            let (u, n) = course::fetch_v2(dir, &cid, &class_id)?;
                            return Ok((u, n, cid.clone()));
                        }
                        Err("这是 Utalk v2（新版）的链接，但里面没有 course-v1:… 课程 ID 或 assignmentId（/taskView/<数字>）。请在内置浏览器里进到课程详情或课时页，再复制地址栏整条链接".to_string())
                    };
                    let mut r = try_once(&dir);
                    if r.is_err() {
                        if let Some(p) = shell_port(&env) {
                            if browser::harvest(&dir, p).is_ok() { r = try_once(&dir); }
                        }
                    }
                    match r {
                        Ok((units, name, c)) => {
                            let _ = course::set_plat(&dir, "utalk2");
                            let _ = course::set_course(&dir, &c, &class_id, &name);
                            json_resp(req, json!({ "ok": true, "courseId": c, "classId": class_id, "name": name, "units": units.len(), "plat": "utalk2" }));
                        }
                        Err(e) => err_resp(req, 400, &e),
                    }
                    return;
                }
                // Utalk 课程页链接（tutorialId=…&classId=…）：用 Utalk 的课程信息接口换出真正的 courseId
                let tut = course::query_num(&input, "tutorialId=");
                if cid.is_empty() && !tut.is_empty() {
                    let curr = course::query_num(&input, "curriculaId=");
                    let mut res = course::resolve_utalk(&dir, &tut, &curr, &class_id);
                    if res.is_err() {
                        // 内置浏览器开着就顺手从它抓一次登录态（用户刚在窗口里登录过，不必手动点「抓取登录态」）
                        if let Some(p) = shell_port(&env) {
                            if browser::harvest(&dir, p).is_ok() {
                                res = course::resolve_utalk(&dir, &tut, &curr, &class_id);
                            }
                        }
                    }
                    match res {
                        Ok((c, _n)) => { cid = c; }
                        Err(e) => { err_resp(req, 400, &e); return; }
                    }
                }
                if cid.is_empty() {
                    // 只有 classId、没有课程 ID：不能默默沿用旧课程（那样会“切换成功”却还是旧目录、旧名字）
                    let (c0, k0) = course::course_of(&dir);
                    if class_id.is_empty() { cid = c0; }
                    else if class_id == k0 { cid = c0; }
                    else {
                        err_resp(req, 400, "这个链接里只有 classId，没有课程 ID（course-v1:…）。请在 Utalk 课程页（地址含 tutorialId=…）整条复制过来，或进入某个课时、复制播放器地址栏的链接");
                        return;
                    }
                }
                if class_id.is_empty() {
                    let (_c0, k0) = course::course_of(&dir);
                    class_id = k0;
                }
                match course::fetch(&dir, &cid, &class_id) {
                    Ok((units, name)) => {
                        let _ = course::set_course(&dir, &cid, &class_id, &name);
                        json_resp(req, json!({ "ok": true, "courseId": cid, "classId": class_id, "name": name, "units": units.len() }));
                    }
                    Err(e) => err_resp(req, 400, &e),
                }
            }
            (Method::Get, "/api/update/check") => {
                let out = std::process::Command::new("curl.exe")
                    .args(["-sSL", "--ssl-no-revoke", "--max-time", "25", "-H", "Accept: application/vnd.github+json",
                        "-H", "User-Agent: AutoUtalk", &format!("https://api.github.com/repos/{REPO}/releases/latest")])
                    .output();
                match out {
                    Ok(o) if o.status.success() => {
                        let body = String::from_utf8_lossy(&o.stdout).to_string();
                        match serde_json::from_str::<Value>(&body) {
                            Ok(v) => {
                                let tag = v.get("tag_name").and_then(|s| s.as_str()).unwrap_or("").to_string();
                                let latest = tag.trim_start_matches('v').to_string();
                                let asset = v.get("assets").and_then(|a| a.as_array()).and_then(|a| {
                                    a.iter().find(|x| x.get("name").and_then(|n| n.as_str()).unwrap_or("").ends_with(".zip"))
                                        .cloned()
                                });
                                json_resp(req, json!({
                                    "ok": true,
                                    "current": VERSION,
                                    "latest": latest,
                                    "tag": tag,
                                    "newer": !latest.is_empty() && ver_gt(&latest, VERSION),
                                    "notes": v.get("body").and_then(|s| s.as_str()).unwrap_or("").chars().take(1200).collect::<String>(),
                                    "url": asset.as_ref().and_then(|a| a.get("browser_download_url")).cloned().unwrap_or(Value::Null),
                                    "size": asset.as_ref().and_then(|a| a.get("size")).cloned().unwrap_or(Value::Null),
                                    "page": v.get("html_url").cloned().unwrap_or(Value::Null),
                                }));
                            }
                            Err(e) => err_resp(req, 502, &format!("GitHub 返回无法解析: {e}")),
                        }
                    }
                    Ok(o) => err_resp(req, 502, &format!("查更新失败: {}", String::from_utf8_lossy(&o.stderr).chars().take(200).collect::<String>())),
                    Err(e) => err_resp(req, 500, &format!("调用 curl 失败: {e}")),
                }
            }
            (Method::Post, "/api/update/apply") => {
                let v = body_of(&mut req);
                let url = s(&v, "url");
                let tag = { let t = s(&v, "tag"); if t.is_empty() { "latest".to_string() } else { t } };
                if !url.starts_with("https://") { err_resp(req, 400, "缺少下载地址"); return; }
                if upd_get().busy { json_resp(req, json!({ "ok": true, "busy": true, "msg": "已经在更新中" })); return; }
                let upd = base.join("updates");
                let _ = std::fs::create_dir_all(&upd);
                let base2 = base.clone();
                let port2 = port;
                let tag2 = tag.clone();
                upd_set(|s| { *s = UpdState { busy: true, stage: "正在连接 GitHub…".into(), tag: tag2.clone(), ..Default::default() }; });
                std::thread::spawn(move || {
                    // 1) 选源：并发测速（Range 取前 256 KB），按速度从快到慢依次尝试
                    upd_set(|s| { s.stage = "正在比较各个下载源的速度…".into(); });
                    let mut cands: Vec<(String, String, f64)> = GH_MIRRORS.iter().map(|(pre, name)| {
                        let asset = url.clone();
                        let pre = pre.to_string();
                        let name = name.to_string();
                        std::thread::spawn(move || probe_mirror(&asset, &pre, &name))
                    }).filter_map(|h| h.join().ok()).collect();
                    cands.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal));
                    let ok_list: Vec<(String, String, f64)> = cands.iter().filter(|c| c.2 > 0.0).cloned().collect();
                    let pick_name = ok_list.first().map(|c| c.1.clone()).unwrap_or_else(|| "GitHub 直连".into());
                    let pick_speed = ok_list.first().map(|c| c.2).unwrap_or(0.0);
                    let mut trial: Vec<(String, String, f64)> = if ok_list.is_empty() {
                        vec![(url.clone(), "GitHub 直连".to_string(), 0.0)]
                    } else {
                        let mut v = ok_list.clone();
                        if !v.iter().any(|c| c.1 == "GitHub 直连") { v.push((url.clone(), "GitHub 直连".into(), 0.0)); }
                        v
                    };
                    trial.truncate(5);
                    let zip = upd.join(format!("{}.zip", tag2));
                    let _ = std::fs::remove_file(&zip);
                    let mut total = 0u64;
                    let mut size = 0u64;
                    let mut from = String::new();
                    for (idx, (murl, mname, _sp)) in trial.iter().enumerate() {
                        let _ = std::fs::remove_file(&zip);
                        if total == 0 { total = head_size(murl); if total == 0 { total = head_size(&url); } }
                        let head = if idx == 0 && pick_speed > 0.0 {
                            format!("测速：{} 最快（{:.0} KB/s）", pick_name, pick_speed / 1024.0)
                        } else { String::from("下载源") };
                        upd_set(|s| { s.total = total; s.got = 0; s.pct = 0.0; s.stage = format!("{}，正在从 {} 下载…", head, mname); });
                        let child = std::process::Command::new("curl.exe")
                            .args(["-sSL", "--ssl-no-revoke", "--retry", "2", "--retry-delay", "2", "--max-time", "1800",
                                "-H", "User-Agent: AutoUtalk", "-o", &zip.to_string_lossy(), murl])
                            .spawn();
                        let mut child = match child {
                            Ok(c) => c,
                            Err(e) => { upd_set(|s| { s.busy = false; s.error = format!("启动下载失败: {e}"); s.stage = "失败".into(); }); return; }
                        };
                        loop {
                            if let Ok(Some(_)) = child.try_wait() { break; }
                            std::thread::sleep(std::time::Duration::from_millis(400));
                            let got = std::fs::metadata(&zip).map(|m| m.len()).unwrap_or(0);
                            upd_set(|s| {
                                s.got = got;
                                s.pct = if total > 0 { (got as f64 / total as f64 * 100.0).min(100.0) } else { 0.0 };
                                s.stage = if total > 0 {
                                    format!("{} · 正在下载 {:.1} / {:.1} MB（{:.0}%）", mname, mb(got), mb(total), s.pct)
                                } else {
                                    format!("{} · 正在下载 {:.1} MB", mname, mb(got))
                                };
                            });
                        }
                        size = std::fs::metadata(&zip).map(|m| m.len()).unwrap_or(0);
                        if size >= 1_000_000 { from = mname.clone(); break; }
                        size = 0;
                    }
                    if size < 1_000_000 {
                        upd_set(|s| { s.busy = false; s.error = "所有下载源都失败了（网络中断或被墙/代理拦截）".into(); s.stage = "失败".into(); });
                        return;
                    }
                    // 2) 解压到独立 staging（zip 是 dist 内容，可能无顶层目录）
                    upd_set(|s| { s.stage = format!("已从 {} 下载完成（{:.1} MB），正在校验…", from, mb(size)); s.pct = 100.0; });
                    let stage_dir = upd.join(format!("{}-{}", tag2, std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)));
                    let _ = std::fs::remove_dir_all(&stage_dir);
                    let _ = std::fs::create_dir_all(&stage_dir);
                    upd_set(|s| { s.stage = "正在解压…".into(); });
                    let ex = std::process::Command::new("tar.exe")
                        .args(["-xf", &zip.to_string_lossy(), "-C", &stage_dir.to_string_lossy()]).output();
                    if ex.is_err() {
                        upd_set(|s| { s.busy = false; s.error = "解压失败（没有 tar.exe？）".into(); s.stage = "失败".into(); });
                        return;
                    }
                    let root = match find_app_root(&stage_dir) {
                        Some(r) => r,
                        None => { upd_set(|s| { s.busy = false; s.error = "压缩包里找不到 utalk-studio.exe".into(); s.stage = "失败".into(); }); return; }
                    };
                    let new_exe = root.join("utalk-studio.exe");
                    let exe_ok = std::fs::metadata(&new_exe).map(|m| m.len() > 500_000).unwrap_or(false);
                    let script_ok = root.join("utalk").join("autorun.mjs").exists() || base2.join("utalk").join("autorun.mjs").exists();
                    if !exe_ok || !script_ok {
                        upd_set(|s| { s.busy = false; s.error = "新版本文件不完整（exe 或 utalk 脚本缺失）".into(); s.stage = "失败".into(); });
                        return;
                    }
                    // 3) 写升级脚本：等旧进程退出 → 备份 → 覆盖 → 启动 → 记日志
                    let bat = upd.join("apply.bat");
                    let log = upd.join("apply.log");
                    let script = format!(
                        "@echo off\r\nchcp 65001 >nul\r\nset LOG=\"{log}\"\r\necho [%date% %time%] apply {tag} start (old pid {pid}, port {port}) >> %LOG%\r\nset /a tries=0\r\n:wait\r\ntasklist /FI \"PID eq {pid}\" /NH 2>nul | find /I \"utalk-studio.exe\" >nul\r\nif errorlevel 1 goto go\r\nset /a tries+=1\r\nif %tries% GEQ 90 goto go\r\nping -n 2 127.0.0.1 >nul\r\ngoto wait\r\n:go\r\necho [%date% %time%] old process gone after %tries%s >> %LOG%\r\nif exist \"{dst}\\utalk-studio.exe\" copy /Y \"{dst}\\utalk-studio.exe\" \"{dst}\\utalk-studio.exe.bak\" >> %LOG% 2>&1\r\nxcopy /E /I /Y \"{src}\\*\" \"{dst}\\\" >> %LOG% 2>&1\r\nif errorlevel 1 (\r\n  echo [%date% %time%] xcopy FAILED >> %LOG%\r\n  start \"\" /D \"{dst}\" \"{dst}\\utalk-studio.exe\" --port {port}\r\n  exit /b 1\r\n)\r\necho [%date% %time%] xcopy ok >> %LOG%\r\nstart \"\" /D \"{dst}\" \"{dst}\\utalk-studio.exe\" --port {port}\r\necho [%date% %time%] started new version >> %LOG%\r\nset /a hc=0\r\n:health\r\ncurl.exe -s -f -m 2 -o nul http://127.0.0.1:{port}/api/health\r\nif not errorlevel 1 goto hok\r\nset /a hc+=1\r\nif %hc% GEQ 30 goto hbad\r\nping -n 2 127.0.0.1 >nul\r\ngoto health\r\n:hok\r\necho [%date% %time%] health ok (after %hc%s) >> %LOG%\r\ngoto done\r\n:hbad\r\necho [%date% %time%] health FAILED (new exe not answering after 30s) >> %LOG%\r\n:done\r\ndel \"%~f0\"\r\nexit\r\n",
                        log = log.display(), tag = tag2, pid = std::process::id(), src = root.display(), dst = base2.display(), port = port2);
                    if std::fs::write(&bat, script).is_err() {
                        upd_set(|s| { s.busy = false; s.error = "写升级脚本失败（目录可能只读）".into(); s.stage = "失败".into(); });
                        return;
                    }
                    // 记录待确认版本，重启后前端用它确认"真的更新了"
                    let _ = std::fs::write(upd.join("pending.json"), json!({ "tag": tag2, "version": tag2.trim_start_matches('v'), "from": VERSION }).to_string());
                    upd_set(|s| { s.stage = "正在重启应用…".into(); s.pct = 100.0; });
                    // 在隐藏的 cmd 里直接跑 apply.bat（不用 start /MIN，避免 cmd /K 窗口在脚本跑完后残留）
                    let bat_s = bat.to_string_lossy().to_string();
                    {
                        use std::os::windows::process::CommandExt;
                        let _ = std::process::Command::new("cmd")
                            .args(["/C", &bat_s])
                            .stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null())
                            .creation_flags(0x0800_0000)
                            .spawn();
                    }
                    std::thread::sleep(std::time::Duration::from_millis(500));
                    std::process::exit(0);
                });
                json_resp(req, json!({ "ok": true, "busy": true, "msg": "开始下载更新" }));
                return;
            }
            (Method::Post, "/api/update/pending/clear") => {
                let _ = std::fs::remove_file(base.join("updates").join("pending.json"));
                json_resp(req, json!({ "ok": true }));
            }
            (Method::Get, "/api/update/status") => {
                let st = upd_get();
                let pend = std::fs::read_to_string(base.join("updates").join("pending.json")).ok()
                    .and_then(|t| serde_json::from_str::<Value>(&t).ok());
                json_resp(req, json!({
                    "ok": true,
                    "version": VERSION,
                    "busy": st.busy,
                    "stage": st.stage,
                    "pct": st.pct,
                    "got": st.got,
                    "total": st.total,
                    "error": st.error,
                    "tag": st.tag,
                    "pending": pend,
                }));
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
                if env.is_empty() { err_resp(req, 400, "缺少 env"); return; }
                let dir = store::dir_of(&utalk, &env);
                if !dir.exists() { err_resp(req, 400, "环境不存在"); return; }
                match store::ai_save(&dir, &v) {
                    Ok(_) => json_resp(req, json!({ "ok": true })),
                    Err(e) => err_resp(req, 500, &e.to_string()),
                }
            }
            (Method::Get, "/api/tts") => {
                let env = query.get("env").cloned().unwrap_or_default();
                let dir = store::dir_of(&utalk, &env);
                let v = store::tts_load(&dir, &utalk);
                let prov = v.get("provider").and_then(|s| s.as_str()).unwrap_or("sapi").to_string();
                let mimo = v.get("mimo").cloned().unwrap_or(Value::Null);
                let sapi = v.get("sapi").cloned().unwrap_or(Value::Null);
                let oai = v.get("openai").cloned().unwrap_or(Value::Null);
                let key = mimo.get("key").and_then(|s| s.as_str()).unwrap_or("");
                let okey = oai.get("key").and_then(|s| s.as_str()).unwrap_or("");
                let voice = mimo.get("voice").and_then(|s| s.as_str()).unwrap_or("");
                let clone = voice.ends_with(".mp3") || voice.ends_with(".wav") || voice.ends_with(".MP3") || voice.ends_with(".WAV");
                let sample = if clone { store::sample_check(voice).unwrap_or_else(|e| format!("!{}", e)) } else { String::new() };
                json_resp(req, json!({
                    "ok": true,
                    "provider": prov,
                    "sapi": sapi,
                    "mimo": {
                        "base": mimo.get("base").cloned().unwrap_or(Value::Null),
                        "model": mimo.get("model").cloned().unwrap_or(Value::Null),
                        "voice": mimo.get("voice").cloned().unwrap_or(Value::Null),
                        "style": mimo.get("style").cloned().unwrap_or(Value::Null),
                        "hasKey": !key.is_empty() || std::env::var("XIAOMI_API_KEY").is_ok(),
                        "keyMask": if key.len() > 8 { format!("{}…{}", &key[..4], &key[key.len()-4..]) } else { String::new() },
                    },
                    "openai": {
                        "base": oai.get("base").cloned().unwrap_or(Value::Null),
                        "model": oai.get("model").cloned().unwrap_or(Value::Null),
                        "voice": oai.get("voice").cloned().unwrap_or(Value::Null),
                        "hasKey": !okey.is_empty(),
                        "keyMask": if okey.len() > 8 { format!("{}…{}", &okey[..4], &okey[okey.len()-4..]) } else { String::new() },
                    },
                    "clone": clone,
                    "sample": sample,
                }));
            }
            (Method::Post, "/api/tts") => {
                let v = body_of(&mut req);
                let env = s(&v, "env");
                if env.is_empty() { err_resp(req, 400, "缺少 env"); return; }
                let dir = store::dir_of(&utalk, &env);
                if !dir.exists() { err_resp(req, 400, "环境不存在"); return; }
                // 选了克隆样本就先体检，别等到跑课才炸
                if let Some(path) = v.get("mimo").and_then(|m| m.get("voice")).and_then(|x| x.as_str()) {
                    if path.ends_with(".mp3") || path.ends_with(".wav") || path.ends_with(".MP3") || path.ends_with(".WAV") {
                        if let Err(e) = store::sample_check(path) { err_resp(req, 400, &e); return; }
                    }
                }
                // voiceclone 模型必须给样本路径，否则跑课时必然报 Unknown voice
                if let Some(m) = v.get("mimo") {
                    let model = m.get("model").and_then(|x| x.as_str()).unwrap_or("");
                    let voice = m.get("voice").and_then(|x| x.as_str()).unwrap_or("");
                    if model.contains("voiceclone") && !(voice.ends_with(".mp3") || voice.ends_with(".wav") || voice.ends_with(".MP3") || voice.ends_with(".WAV") || voice.starts_with("data:")) {
                        err_resp(req, 400, "voiceclone 需要样本音频：把「音色」填成 .wav / .mp3 的完整路径（10–30 秒干净人声，≤10 MB）");
                        return;
                    }
                }
                match store::tts_save(&dir, &v) {
                    Ok(_) => json_resp(req, json!({ "ok": true })),
                    Err(e) => err_resp(req, 500, &e.to_string()),
                }
            }
            // ---------- U校园（视听说教程）----------
            (Method::Get, "/api/uc/status") => {
                let env = query.get("env").cloned().unwrap_or_default();
                let home = uc_home(&utalk, &env);
                let sess = uc_session(&home);
                let exp = sess.get("exp").and_then(|v| v.as_i64()).unwrap_or(0);
                let has_jwt = sess.get("jwt").and_then(|v| v.as_str()).map(|s| !s.is_empty()).unwrap_or(false);
                let key = uc_key(&env);
                let busy = login_busy.lock().map(|m| m.contains(&key)).unwrap_or(false);
                let msg = login_msg.lock().ok().and_then(|m| m.get(&key).cloned()).unwrap_or_default();
                json_resp(req, json!({
                    "ok": true,
                    "logged": has_jwt && exp * 1000 > store::now() * 1000,
                    "expire": exp,
                    "user": sess.get("user").cloned().unwrap_or(Value::Null),
                    "openId": sess.get("openId").cloned().unwrap_or(Value::Null),
                    "busy": busy,
                    "msg": msg,
                    "hasScripts": uc_root(&utalk).join("scripts").join("uc_run.mjs").exists(),
                    "home": home.to_string_lossy(),
                }));
            }
            (Method::Post, "/api/uc/login") => {
                let v = body_of(&mut req);
                let env = s(&v, "env");
                let dir = store::dir_of(&utalk, &env);
                if !dir.exists() { err_resp(req, 400, "环境不存在"); return; }
                let script = uc_root(&utalk).join("scripts").join("uc_login.mjs");
                if !script.exists() { err_resp(req, 400, "找不到 uc_login.mjs（utalk\\ucampus\\scripts）—— 重新打包一次"); return; }
                let key = uc_key(&env);
                let busy = login_busy.lock().map(|m| m.contains(&key)).unwrap_or(false);
                if busy { json_resp(req, json!({ "ok": true, "busy": true, "msg": "已经在登录中" })); return; }
                if let Ok(mut m) = login_busy.lock() { m.push(key.clone()); }
                let (lb, lm, k2, home, node, script2, cwd2) = (login_busy.clone(), login_msg.clone(), key.clone(), uc_home(&utalk, &env), node_of(&utalk), script.clone(), uc_root(&utalk));
                let (user, pass) = (s(&v, "user"), s(&v, "pass"));
                std::thread::spawn(move || {
                    if let Ok(mut m) = lm.lock() { m.insert(k2.clone(), "正在打开浏览器，请在窗口里登录 U校园…".into()); }
                    let mut cmd = std::process::Command::new(node);
                    cmd.arg(&script2).arg("--home").arg(&home).arg("--timeout").arg("300");
                    if !user.is_empty() && !pass.is_empty() { cmd.arg("--user").arg(&user).arg("--pass").arg(&pass); }
                    cmd.current_dir(&cwd2);
                    let out = cmd.output();
                    let msg = match out {
                        Ok(o) => {
                            let so = String::from_utf8_lossy(&o.stdout).to_string();
                            let se = String::from_utf8_lossy(&o.stderr).to_string();
                            let tail = so.lines().rev().find(|l| l.contains("账号：") || l.contains("会话已保存"))
                                .or_else(|| so.lines().last()).unwrap_or("").to_string();
                            if o.status.success() { if tail.is_empty() { "登录完成".to_string() } else { tail } }
                            else { format!("登录失败：{}", se.lines().last().unwrap_or("未知错误")) }
                        }
                        Err(e) => format!("启动 node 失败：{e}"),
                    };
                    if let Ok(mut m) = lm.lock() { m.insert(k2.clone(), msg); }
                    if let Ok(mut m) = lb.lock() { m.retain(|x| x != &k2); }
                });
                json_resp(req, json!({ "ok": true, "busy": true, "msg": "已打开浏览器，请在里面登录 U校园（填了账号密码会自动登录）" }));
            }
            // 从已经开着的内置浏览器里抓 U校园 会话（登录在内置浏览器里完成后点一下）
            (Method::Post, "/api/uc/harvest") => {
                let v = body_of(&mut req);
                let env = s(&v, "env");
                let home = uc_home(&utalk, &env);
                let port = match shell_port(&env) { Some(p) => p, None => { err_resp(req, 400, "请先点「打开内置浏览器」并在窗口里登录 U校园"); return; } };
                let script = uc_root(&utalk).join("scripts").join("uc_login.mjs");
                if !script.exists() { err_resp(req, 400, "找不到 uc_login.mjs（utalk\\ucampus\\scripts）—— 重新打包一次"); return; }
                let mut cmd = std::process::Command::new(node_of(&utalk));
                cmd.arg(&script).arg("--home").arg(&home).arg("--timeout").arg("20").arg("--attach").arg("--port").arg(port.to_string()).arg("--no-open")
                    .current_dir(uc_root(&utalk));
                match cmd.output() {
                    Ok(o) => {
                        let so = String::from_utf8_lossy(&o.stdout).to_string();
                        let se = String::from_utf8_lossy(&o.stderr).to_string();
                        if o.status.success() {
                            let tail = so.lines().rev().find(|l| l.contains("账号：") || l.contains("会话已保存")).unwrap_or("登录完成").to_string();
                            json_resp(req, json!({ "ok": true, "msg": tail }))
                        } else {
                            err_resp(req, 400, &format!("抓取失败：{}", se.lines().last().unwrap_or("浏览器里还没登录 U校园")));
                        }
                    }
                    Err(e) => err_resp(req, 500, &format!("启动 node 失败：{e}")),
                }
            }
            (Method::Get, "/api/uc/plan") => {
                let env = query.get("env").cloned().unwrap_or_default();
                let home = uc_home(&utalk, &env);
                let script = uc_root(&utalk).join("scripts").join("uc_run.mjs");
                if !script.exists() { err_resp(req, 400, "找不到 uc_run.mjs（utalk\\ucampus\\scripts）—— 重新打包一次"); return; }
                if !home.join("session.json").exists() { err_resp(req, 400, "这个账号环境还没登录 U校园：先在上面点「登录 U校园」。"); return; }
                let out_dir = home.join("out");
                let mut cmd = std::process::Command::new(node_of(&utalk));
                cmd.arg(&script).arg("--plan-json").arg("--home").arg(&home).arg("--out").arg(&out_dir)
                    .current_dir(uc_root(&utalk));
                match cmd.output() {
                    Ok(o) => {
                        let so = String::from_utf8_lossy(&o.stdout).to_string();
                        let line = so.lines().rev().find(|l| l.trim_start().starts_with('{')).unwrap_or("");
                        match serde_json::from_str::<Value>(line) {
                            Ok(v) => json_resp(req, v),
                            Err(_) => err_resp(req, 400, &format!("拉目录失败：{}", String::from_utf8_lossy(&o.stderr).lines().last().unwrap_or("没有输出"))),
                        }
                    }
                    Err(e) => err_resp(req, 500, &format!("启动 node 失败：{e}")),
                }
            }
            (Method::Post, "/api/uc/run") => {
                let v = body_of(&mut req);
                let env = s(&v, "env");
                let home = uc_home(&utalk, &env);
                if !store::dir_of(&utalk, &env).exists() { err_resp(req, 400, "环境不存在"); return; }
                if !home.join("session.json").exists() {
                    err_resp(req, 400, "这个账号环境还没登录 U校园：先在上面点「登录 U校园」，登录完成后再跑。");
                    return;
                }
                let script = uc_root(&utalk).join("scripts").join("uc_run.mjs");
                if !script.exists() { err_resp(req, 400, "找不到 uc_run.mjs（utalk\\ucampus\\scripts）—— 重新打包一次"); return; }
                let mut a: Vec<String> = vec!["--home".into(), home.to_string_lossy().to_string(), "--out".into(), home.join("out").to_string_lossy().to_string()];
                let groups = s(&v, "groups");
                if !groups.is_empty() { a.push("--groups".into()); a.push(groups); }
                let unit = s(&v, "unit");
                if !unit.is_empty() { a.push("--unit".into()); a.push(unit); }
                let only = s(&v, "only");
                if !only.is_empty() { a.push("--only".into()); a.push(only); }
                if b(&v, "force") { a.push("--force".into()); }
                if b(&v, "dry") { a.push("--dry".into()); }
                let delay = v.get("delay").and_then(|x| x.as_i64()).unwrap_or(12);
                a.push("--delay".into()); a.push(delay.to_string());
                let job = runner::Job {
                    key: uc_key(&env),
                    script,
                    cwd: uc_root(&utalk),
                    args: a,
                    envs: vec![
                        ("UC_HOME".into(), home.to_string_lossy().to_string()),
                        ("UC_OUT".into(), home.join("out").to_string_lossy().to_string()),
                    ],
                    home: None,
                };
                match runner::spawn_job(job, runs.clone()) {
                    Ok(_) => json_resp(req, json!({ "ok": true })),
                    Err(e) => err_resp(req, 400, &e),
                }
            }
            (Method::Post, "/api/uc/stop") => {
                let v = body_of(&mut req);
                let env = s(&v, "env");
                match runner::stop(&uc_key(&env), &runs) { Ok(_) => json_resp(req, json!({ "ok": true })), Err(e) => err_resp(req, 400, &e) }
            }
            (Method::Get, "/api/uc/log") => {
                let env = query.get("env").cloned().unwrap_or_default();
                let since: usize = query.get("since").and_then(|s| s.parse().ok()).unwrap_or(0);
                json_resp(req, runner::snapshot(&runs, &uc_key(&env), since));
            }
            (Method::Post, "/api/uc/video") => {
                let v = body_of(&mut req);
                let env = s(&v, "env");
                let home = uc_home(&utalk, &env);
                if !store::dir_of(&utalk, &env).exists() { err_resp(req, 400, "环境不存在"); return; }
                if !home.join("session.json").exists() {
                    err_resp(req, 400, "这个账号环境还没登录 U校园：先在上面点「登录 U校园」。");
                    return;
                }
                let script = uc_root(&utalk).join("scripts").join("uc_video.mjs");
                if !script.exists() { err_resp(req, 400, "找不到 uc_video.mjs（utalk\\ucampus\\scripts）—— 重新打包一次"); return; }
                let mut a: Vec<String> = vec!["--home".into(), home.to_string_lossy().to_string()];
                let rate = v.get("rate").and_then(|x| x.as_i64()).unwrap_or(2);
                a.push("--rate".into()); a.push(rate.to_string());
                let groups = s(&v, "groups");
                if !groups.is_empty() { a.push("--groups".into()); a.push(groups); }
                let unit = s(&v, "unit");
                if !unit.is_empty() { a.push("--unit".into()); a.push(unit); }
                if b(&v, "force") { a.push("--force".into()); }
                let (user, pass) = (s(&v, "user"), s(&v, "pass"));
                if !user.is_empty() && !pass.is_empty() { a.push("--user".into()); a.push(user); a.push("--pass".into()); a.push(pass); }
                let job = runner::Job {
                    key: format!("ucv:{env}"),
                    script,
                    cwd: uc_root(&utalk),
                    args: a,
                    envs: vec![("UC_HOME".into(), home.to_string_lossy().to_string())],
                    home: None,
                };
                match runner::spawn_job(job, runs.clone()) {
                    Ok(_) => json_resp(req, json!({ "ok": true })),
                    Err(e) => err_resp(req, 400, &e),
                }
            }
            (Method::Post, "/api/uc/video/stop") => {
                let v = body_of(&mut req);
                let env = s(&v, "env");
                match runner::stop(&format!("ucv:{env}"), &runs) { Ok(_) => json_resp(req, json!({ "ok": true })), Err(e) => err_resp(req, 400, &e) }
            }
            (Method::Get, "/api/uc/video/log") => {
                let env = query.get("env").cloned().unwrap_or_default();
                let since: usize = query.get("since").and_then(|s| s.parse().ok()).unwrap_or(0);
                json_resp(req, runner::snapshot(&runs, &format!("ucv:{env}"), since));
            }
            (Method::Get, "/api/uc/answers") => {
                let env = query.get("env").cloned().unwrap_or_default();
                let out_dir = uc_home(&utalk, &env).join("out");
                let md = std::fs::read_to_string(out_dir.join("answers.md")).unwrap_or_default();
                let result = std::fs::read_to_string(out_dir.join("result.json")).ok()
                    .and_then(|t| serde_json::from_str::<Value>(&t).ok()).unwrap_or(Value::Null);
                if md.is_empty() { err_resp(req, 400, "还没有答案库：先跑一次。"); return; }
                json_resp(req, json!({ "ok": true, "md": md, "result": result, "dir": out_dir.to_string_lossy() }));
            }
            (Method::Get, "/api/health") => json_resp(req, json!({ "ok": true, "name": "utalk-studio", "version": VERSION, "root": utalk.to_string_lossy() })),
            _ => err_resp(req, 404, "not found"),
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

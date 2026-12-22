// 登录：起一个只属于该环境的浏览器（Edge/Chrome，独立 user-data-dir），用户手动登录，
// 应用通过 CDP（浏览器级 target，现代 Chrome/Edge 只认这条路）抓 cookie → 写 cookies.json
// ＋ 自签 jwtToke ＋ 换出 openId/userId。
use base64::Engine;
use serde_json::{json, Value};
use std::io::Write;
use std::net::TcpListener;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::Duration;

const HOST: &str = "https://ucontent.unipus.cn";
const START_URL: &str = "https://utalk.unipus.cn";
const JWT_SECRET: &str = "a824b379f126b8b7aa5e33dee83fb0a05aa7462c";

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0").ok()
        .and_then(|l| l.local_addr().ok())
        .map(|a| a.port())
        .unwrap_or(9400)
}

fn browser_cmd() -> String {
    if let Ok(lp) = std::env::var("UTALK_BROWSER_ENGINE") {
        if lp == "lightpanda" {
            return std::env::var("UTALK_LIGHTPANDA").unwrap_or_else(|_| "lightpanda".into());
        }
    }
    // 1) 明确的 Chromium 内核浏览器（app 模式 + CDP 都要它）
    let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
    let mut cands: Vec<String> = vec![
        "C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe".into(),
        "C:\\Program Files\\Microsoft\\Edge\\Application\\msedge.exe".into(),
        "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe".into(),
        "C:\\Program Files (x86)\\Google\\Chrome\\Application\\chrome.exe".into(),
        format!("{local}\\Google\\Chrome\\Application\\chrome.exe"),
        format!("{local}\\Microsoft\\Edge\\Application\\msedge.exe"),
        format!("{local}\\Chromium\\Application\\chrome.exe"),
        "C:\\Program Files\\BraveSoftware\\Brave-Browser\\Application\\brave.exe".into(),
        "C:\\Program Files\\Vivaldi\\Application\\vivaldi.exe".into(),
    ];
    for c in &cands {
        if Path::new(c).exists() { return c.clone(); }
    }
    // 2) 用户默认浏览器的可执行文件（注册表 UrlAssociations → ProgId → shell\open\command）
    if let Some(exe) = default_browser_exe() {
        cands.insert(0, exe.clone());
        return exe;
    }
    // 3) 交给系统解析
    "msedge".to_string()
}

fn is_chromium(path: &str) -> bool {
    let p = path.to_ascii_lowercase();
    ["msedge.exe", "chrome.exe", "brave.exe", "vivaldi.exe", "chromium.exe", "opera.exe", "yandex.exe", "browser.exe"]
        .iter().any(|k| p.contains(k))
}

/// ProgId 里的厂商名（ChromeHTML / MSEdgeHTM / YandexHTML / BraveHTML / VivaldiHTM / ChromiumHTM）
fn prog_is_chromium(prog: &str) -> bool {
    let p = prog.to_ascii_lowercase();
    ["chromehtml", "msedgehtm", "msedge", "yandexhtml", "bravehtml", "vivaldi", "chromiumhtm", "operastable", "operahtml"]
        .iter().any(|k| p.contains(k))
}

fn reg_query(args: &[&str]) -> Option<String> {
    let out = Command::new("reg").args(args).output().ok()?;
    if !out.status.success() { return None; }
    Some(String::from_utf8_lossy(&out.stdout).to_string())
}

/// 读「默认浏览器」的可执行文件路径（只认 Chromium 内核；Firefox 之类返回 None）
pub fn default_browser_exe() -> Option<String> {
    let q = reg_query(&[
        "query",
        "HKCU\\Software\\Microsoft\\Windows\\Shell\\Associations\\UrlAssociations\\https\\UserChoice",
        "/v", "ProgId",
    ])?;
    let prog = q.split_whitespace().last()?.trim().to_string();
    if prog.is_empty() { return None; }
    let cmd = reg_query(&["query", &format!("HKCR\\{prog}\\shell\\open\\command"), "/ve"])?;
    // 值形如:  C:\...\chrome.exe" -- "%1"
    let line = cmd.lines().find(|l| l.contains(".exe"))?.to_string();
    let start = line.find(|c: char| c == '"' || c.is_ascii_alphabetic())?;
    let rest = &line[start..];
    let exe = if let Some(stripped) = rest.strip_prefix('"') {
        stripped.split('"').next()?.to_string()
    } else {
        rest.split(".exe").next().map(|s| format!("{s}.exe"))?
    };
    let exe = exe.trim().to_string();
    if Path::new(&exe).exists() && (is_chromium(&exe) || prog_is_chromium(&prog)) { Some(exe) } else { None }
}

fn b64url(b: &[u8]) -> String { base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(b) }

/// 起浏览器：直接 spawn（独立 profile，窗口与 Studio 无父子依赖）。
/// 注：在受限令牌/沙盒里跑 Studio 时 Chromium 渲染进程会起不来（窗口在、页面空白），
/// 这是运行环境限制（同一份 exe 在交互桌面下正常）；正常双击启动不受影响。
fn spawn_browser(exe: &str, args: &[String], _dir: &Path) -> Result<(), String> {
    Command::new(exe).args(args)
        .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("启动内置浏览器失败({exe}): {e}"))
}

/// 内置浏览器：以 app 模式开一个无地址栏的 Edge 窗口，指向 Utalk。
/// 用户在这个窗口里登录、选课、选课时，应用通过它的 CDP /json/list 读出当前 URL，
/// 从而自动识别课程/课时（URL 里带 course-v1:… 与 cid=…）。
pub fn open_shell(env_dir: &Path, url: &str) -> Result<u16, String> {
    std::fs::create_dir_all(env_dir.join(".browser")).map_err(|e| e.to_string())?;
    let port_file = env_dir.join(".shell-port");
    // 同一环境重复点开：沿用已经在跑的那个窗口（Edge 同一 profile 不会再开新端口）
    if let Ok(txt) = std::fs::read_to_string(&port_file) {
        if let Ok(p) = txt.trim().parse::<u16>() {
            if ureq::get(&format!("http://127.0.0.1:{p}/json/version")).timeout(Duration::from_millis(900)).call().is_ok() {
                return Ok(p);
            }
        }
    }
    let port = free_port();
    let exe = browser_cmd();
    if !Path::new(&exe).exists() && !is_chromium(&exe) {
        return Err(format!(
            "这台电脑上没找到 Chromium 内核浏览器（Edge / Chrome / Brave / Vivaldi）。默认浏览器是 Firefox 也用不了 app 模式。请装一个 Edge 或 Chrome，或把默认浏览器设为它们。当前解析到：{exe}"
        ));
    }
    let mut args = vec![
        format!("--app={url}"),
        format!("--remote-debugging-port={port}"),
        format!("--user-data-dir={}", env_dir.join(".browser").to_string_lossy()),
        "--remote-allow-origins=*".into(),
        "--no-first-run".into(),
        "--no-default-browser-check".into(),
        "--disable-features=Translate,msEdgeSplitScreen".into(),
        // 课时页会调 getWorkerMedia 初始化录音机；自动放行 + 假设备，避免系统级 "Permission denied by system" 弹窗
        "--use-fake-ui-for-media-stream".into(),
        "--use-fake-device-for-media-stream".into(),
        "--autoplay-policy=no-user-gesture-required".into(),
        "--disable-notifications".into(),
    ];
    // 排障开关：设了 UTALK_SHELL_LOG=<文件路径> 就让浏览器把日志写到那里（平常不写）
    if let Ok(lp) = std::env::var("UTALK_SHELL_LOG") {
        if !lp.is_empty() {
            args.push("--enable-logging".into());
            args.push("--v=1".into());
            args.push(format!("--log-file={lp}"));
        }
    }
    spawn_browser(&exe, &args, env_dir)?;
    // 等端口起来，最多 12 秒
    for _ in 0..40 {
        if let Ok(resp) = ureq::get(&format!("http://127.0.0.1:{port}/json/version")).timeout(Duration::from_millis(800)).call() {
            if resp.status() == 200 {
                let _ = std::fs::write(&port_file, port.to_string());
                return Ok(port);
            }
        }
        sleep(Duration::from_millis(300));
    }
    Err("内置浏览器没起来：可能已有一个窗口占着这个账号的浏览器目录，先把它关掉再点一次".into())
}

/// 读内置浏览器当前页面列表（优先 Utalk 页面），返回 (url, title)
pub fn shell_pages(port: u16) -> Vec<Value> {
    let mut out = Vec::new();
    let txt = match ureq::get(&format!("http://127.0.0.1:{port}/json/list")).timeout(Duration::from_secs(3)).call() {
        Ok(r) => r.into_string().unwrap_or_default(),
        Err(_) => return out,
    };
    if let Ok(Value::Array(arr)) = serde_json::from_str::<Value>(&txt) {
        for t in arr {
            if t.get("type").and_then(|x| x.as_str()) != Some("page") { continue; }
            let url = t.get("url").and_then(|x| x.as_str()).unwrap_or("").to_string();
            if url.starts_with("devtools") { continue; }
            out.push(json!({ "url": url, "title": t.get("title").cloned().unwrap_or(Value::Null) }));
        }
    }
    out
}

/// 浏览器级调试地址（现代 Edge/Chrome 的页面 target 直连不回包，必须走浏览器级 + attach）
fn browser_ws(port: u16) -> Result<String, String> {
    let ver = ureq::get(&format!("http://127.0.0.1:{port}/json/version"))
        .timeout(Duration::from_secs(3)).call()
        .map_err(|e| format!("内置浏览器没响应：{e}"))?
        .into_string().map_err(|e| e.to_string())?;
    serde_json::from_str::<Value>(&ver).ok()
        .and_then(|v| v.get("webSocketDebuggerUrl").and_then(|s| s.as_str()).map(|s| s.to_string()))
        .ok_or_else(|| "拿不到内置浏览器的调试地址".to_string())
}

/// 挑一个要操作的页面 target：优先课时页 / unipus 页面，其次任意 http 页面
fn shell_target(port: u16) -> Option<String> {
    let txt = ureq::get(&format!("http://127.0.0.1:{port}/json/list"))
        .timeout(Duration::from_secs(3)).call().ok()?.into_string().ok()?;
    let arr = match serde_json::from_str::<Value>(&txt) { Ok(Value::Array(a)) => a, _ => return None };
    let mut best: Option<(i32, String)> = None;
    for t in arr {
        if t.get("type").and_then(|x| x.as_str()) != Some("page") { continue; }
        let url = t.get("url").and_then(|x| x.as_str()).unwrap_or("");
        if url.starts_with("devtools") || url.starts_with("chrome-extension") { continue; }
        let id = t.get("id").and_then(|x| x.as_str()).unwrap_or("");
        if id.is_empty() { continue; }
        let score = if url.contains("courseware/") { 3 } else if url.contains("unipus") { 2 } else if url.starts_with("http") { 1 } else { 0 };
        if best.as_ref().map(|(s, _)| score > *s).unwrap_or(true) { best = Some((score, id.to_string())); }
    }
    best.map(|(_, id)| id)
}

/// 地址栏「前往」：把用户输入的地址补成完整 URL；只放行 http/https
pub fn normalize_nav_url(raw: &str) -> Result<String, String> {
    let t = raw.trim();
    if t.is_empty() { return Err("请输入网址".into()); }
    let low = t.to_ascii_lowercase();
    if low.starts_with("javascript:") || low.starts_with("data:") || low.starts_with("file:") {
        return Err("只支持 http / https 网址".into());
    }
    let full = if low.starts_with("http://") || low.starts_with("https://") { t.to_string() } else { format!("https://{t}") };
    if !full.to_ascii_lowercase().starts_with("https://") && !full.to_ascii_lowercase().starts_with("http://") {
        return Err("只支持 http / https 网址".into());
    }
    Ok(full)
}

/// 在内置浏览器窗口里导航当前页面（内置窗口是 --app 模式，没有地址栏，靠应用界面输入地址）
/// 返回导航后的目标 URL。
pub fn shell_nav(port: u16, url: &str) -> Result<String, String> {
    let target = normalize_nav_url(url)?;
    let ws = browser_ws(port)?;
    let tid = shell_target(port).ok_or_else(|| "内置浏览器里没有可操作的页面".to_string())?;
    let mut cdp = Cdp::connect(&ws)?;
    let att = cdp.call("Target.attachToTarget", json!({ "targetId": tid, "flatten": true }), None)?;
    let sess = att.get("sessionId").and_then(|s| s.as_str()).unwrap_or("").to_string();
    if sess.is_empty() { return Err("附着到内置浏览器页面失败".into()); }
    cdp.call("Page.navigate", json!({ "url": target }), Some(&sess))?;
    Ok(target)
}

/// 在内置浏览器窗口里开一个新标签页（保留当前页面）
pub fn shell_new_tab(port: u16, url: &str) -> Result<String, String> {
    let target = normalize_nav_url(url)?;
    let ws = browser_ws(port)?;
    let mut cdp = Cdp::connect(&ws)?;
    cdp.call("Target.createTarget", json!({ "url": target }), None)?;
    Ok(target)
}

fn mint_jwt(open_id: &str) -> String {
    use hmac::{Hmac, Mac};
    use sha2::Sha256;
    let head = b64url(br#"{"typ":"JWT","alg":"HS256"}"#);
    let exp = (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)) + 31_536_000_000;
    let body = b64url(serde_json::to_string(&json!({
        "open_id": open_id, "name": "", "email": "", "administrator": false,
        "exp": exp, "iss": "c4f772063dcfa98e9c50", "aud": "edx.unipus.cn"
    })).unwrap_or_default().as_bytes());
    let signing = format!("{head}.{body}");
    let mut mac = <Hmac<Sha256> as Mac>::new_from_slice(JWT_SECRET.as_bytes()).expect("hmac");
    mac.update(signing.as_bytes());
    let sig = mac.finalize().into_bytes();
    format!("{signing}.{}", b64url(&sig[..]))
}

/// 一条常驻的浏览器级 CDP 连接：现代 Edge/Chrome 的页面 target 直接连会连上但不回消息，
/// 必须走 Target.createTarget + Target.attachToTarget(flatten) 拿到 sessionId 再发页面命令。
struct Cdp {
    ws: tungstenite::WebSocket<tungstenite::stream::MaybeTlsStream<std::net::TcpStream>>,
    id: i64,
}

impl Cdp {
    fn connect(url: &str) -> Result<Self, String> {
        let (ws, _) = tungstenite::connect(url).map_err(|e| format!("CDP 连接失败: {e}"))?;
        // 关键：给底层 socket 设读超时，否则 read() 可能永久阻塞（浏览器崩了也醒不过来）
        match ws.get_ref() {
            tungstenite::stream::MaybeTlsStream::Plain(s) => {
                let _ = s.set_read_timeout(Some(Duration::from_millis(1200)));
                let _ = s.set_write_timeout(Some(Duration::from_secs(5)));
            }
            _ => {}
        }
        Ok(Cdp { ws, id: 0 })
    }

    fn call(&mut self, method: &str, params: Value, session: Option<&str>) -> Result<Value, String> {
        self.id += 1;
        let my = self.id;
        let mut msg = json!({ "id": my, "method": method, "params": params });
        if let Some(s) = session { msg["sessionId"] = json!(s); }
        self.ws.send(tungstenite::Message::Text(msg.to_string())).map_err(|e| format!("CDP 发送失败: {e}"))?;
        let deadline = std::time::Instant::now() + Duration::from_secs(20);
        loop {
            if std::time::Instant::now() > deadline { return Err(format!("CDP {method} 超时")); }
            match self.ws.read() {
                Ok(tungstenite::Message::Text(t)) => {
                    if let Ok(v) = serde_json::from_str::<Value>(&t) {
                        if v.get("id").and_then(|i| i.as_i64()) == Some(my) {
                            if let Some(err) = v.get("error") { return Err(format!("CDP {method}: {err}")); }
                            return Ok(v.get("result").cloned().unwrap_or(Value::Null));
                        }
                    }
                }
                Ok(tungstenite::Message::Close(_)) => return Err("CDP 连接被关闭".into()),
                Ok(_) => {}
                Err(tungstenite::Error::Io(e))
                    if e.kind() == std::io::ErrorKind::WouldBlock
                        || e.kind() == std::io::ErrorKind::TimedOut => { /* 读到超时，继续等 */ }
                Err(e) => return Err(format!("CDP 读失败: {e}")),
            }
        }
    }
}

fn cookie_array(v: &Value) -> &[Value] {
    v.get("cookies").and_then(|c| c.as_array()).map(|a| a.as_slice()).unwrap_or(&[])
}

/// 同名 cookie 可能同时存在于 ucontent.unipus.cn / utalk.unipus.cn / .unipus.cn，
/// 直接按名字覆盖会拿到错域的值（典型：csrftoken 拿了 utalk 的，导致 /auth/api/user 401）。
/// 这里按"哪个域更权威"排序后再写。
fn cookie_rank(name: &str, dom: &str) -> i32 {
    let d = dom.trim_start_matches('.');
    let own = matches!(name, "sessionid" | "csrftoken" | "ucontent" | "UTalkSession");
    if own {
        if d == "ucontent.unipus.cn" { 3 } else if d == "unipus.cn" { 2 } else { 1 }
    } else if name == "jwt" || name.starts_with("SSO") || name.starts_with('Y') || name.starts_with("AFsyu") {
        if d == "unipus.cn" { 3 } else if d == "ucontent.unipus.cn" { 2 } else { 1 }
    } else {
        1
    }
}

fn cookie_map(cookies: &[Value]) -> serde_json::Map<String, Value> {
    let mut out = serde_json::Map::new();
    let mut rank: std::collections::HashMap<String, i32> = std::collections::HashMap::new();
    for c in cookies {
        let dom = c.get("domain").and_then(|d| d.as_str()).unwrap_or("");
        if !dom.trim_start_matches('.').ends_with("unipus.cn") { continue; }
        let name = c.get("name").and_then(|s| s.as_str()).unwrap_or("");
        let val = c.get("value").and_then(|s| s.as_str()).unwrap_or("");
        if name.is_empty() { continue; }
        let r = cookie_rank(name, dom);
        if rank.get(name).map(|old| r < *old).unwrap_or(false) { continue; }
        rank.insert(name.to_string(), r);
        out.insert(name.to_string(), json!(val));
    }
    out
}

/// 登录失败时把现场写进 env，方便排查（不写 key 之类敏感值）
fn dump_debug(env_dir: &Path, flat: &serde_json::Map<String, Value>, status: u16, body: &str) {
    let names: Vec<&String> = flat.keys().collect();
    let has = |k: &str| flat.get(k).and_then(|v| v.as_str()).map(|v| !v.is_empty()).unwrap_or(false);
    let dbg = json!({
        "at": super::store::now(),
        "status": status,
        "body": body.chars().take(400).collect::<String>(),
        "cookieNames": names,
        "hasJwt": has("jwt"),
        "hasSessionid": has("sessionid"),
        "hasCsrftoken": has("csrftoken"),
        "hasUcontent": has("ucontent"),
    });
    let _ = std::fs::write(env_dir.join("login-debug.json"), serde_json::to_string_pretty(&dbg).unwrap_or_default());
}

/// 阻塞式登录，返回给人看的说明。调用方应放到独立线程里跑。
pub fn login(env_dir: &Path, timeout_secs: u64, report: &dyn Fn(&str)) -> Result<String, String> {
    std::fs::create_dir_all(env_dir.join(".browser")).map_err(|e| e.to_string())?;
    let port = free_port();
    let exe = browser_cmd();
    let lightpanda = std::env::var("UTALK_BROWSER_ENGINE").map(|v| v == "lightpanda").unwrap_or(false);
    // 新平台（Utalk v2）登录入口是 /v2/pc（会自动跳 SSO）
    let start_url = if super::course::plat_of(env_dir) == "utalk2" { "https://utalk.unipus.cn/v2/pc" } else { START_URL };

    let mut args: Vec<String> = Vec::new();
    if lightpanda {
        args.push("serve".into());
        args.push("--host=127.0.0.1".into());
        args.push(format!("--port={port}"));
    } else {
        args.push(format!("--remote-debugging-port={port}"));
        args.push(format!("--user-data-dir={}", env_dir.join(".browser").to_string_lossy()));
        args.push("--remote-allow-origins=*".into());
        args.push("--no-first-run".into());
        args.push("--no-default-browser-check".into());
        args.push("--new-window".into());
        args.push(start_url.into());
    }
    let mut child = Command::new(&exe).args(&args)
        .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("启动浏览器失败({exe}): {e}"))?;
    println!("[login] browser pid={} cdp=127.0.0.1:{port}", child.id());
    report("浏览器已打开，请在弹出的窗口里完成登录");

    // 等 /json/version，拿浏览器级 WS 地址
    let mut browser_ws = String::new();
    for _ in 0..100 {
        if let Ok(resp) = ureq::get(&format!("http://127.0.0.1:{port}/json/version")).timeout(Duration::from_secs(3)).call() {
            if let Ok(body) = resp.into_string() {
                if let Ok(v) = serde_json::from_str::<Value>(&body) {
                    if let Some(w) = v.get("webSocketDebuggerUrl").and_then(|s| s.as_str()) {
                        browser_ws = w.to_string();
                        break;
                    }
                }
            }
        }
        sleep(Duration::from_millis(300));
    }
    if browser_ws.is_empty() {
        let _ = child.kill();
        return Err("浏览器 CDP 没起来（端口没响应）".into());
    }

    let mut cdp = Cdp::connect(&browser_ws)?;
    // 自己开一个标签页并附着（页面 target 直连在 Edge 158 上收不到回包）
    let target = cdp.call("Target.createTarget", json!({ "url": start_url }), None)
        .map_err(|e| { let _ = child.kill(); format!("开标签页失败: {e}") })?;
    let target_id = target.get("targetId").and_then(|s| s.as_str()).unwrap_or("").to_string();
    let mut session = String::new();
    if !target_id.is_empty() {
        if let Ok(att) = cdp.call("Target.attachToTarget", json!({ "targetId": target_id, "flatten": true }), None) {
            session = att.get("sessionId").and_then(|s| s.as_str()).unwrap_or("").to_string();
        }
    }
    if !session.is_empty() {
        let _ = cdp.call("Page.enable", json!({}), Some(&session));
        let _ = cdp.call("Network.enable", json!({}), Some(&session));
        let _ = cdp.call("Page.navigate", json!({ "url": start_url }), Some(&session));
    }

    // 轮询浏览器级 cookie（Storage.getCookies 不依赖页面 target）
    let is_v2 = super::course::plat_of(env_dir) == "utalk2";
    let mut flat = serde_json::Map::new();
    let t0 = std::time::Instant::now();
    let deadline = t0 + Duration::from_secs(timeout_secs);
    let mut ticks: u32 = 0;
    let mut errs: u32 = 0;
    while std::time::Instant::now() < deadline {
        // 浏览器窗口被关掉/崩了就立刻报错，别在这儿空转（用户看到的"一直等待登录"就是这个）
        if let Ok(Some(st)) = child.try_wait() {
            return Err(format!("浏览器已关闭（退出码 {:?}），登录没有完成", st.code()));
        }
        match cdp.call("Storage.getCookies", json!({}), None) {
            Ok(v) => { flat = cookie_map(cookie_array(&v)); errs = 0; }
            Err(e) => {
                errs += 1;
                if let Ok(nc) = Cdp::connect(&browser_ws) {
                    cdp = nc;
                    report("CDP 连接已重建，继续等待登录");
                    sleep(Duration::from_millis(500));
                    continue;
                }
                if errs <= 3 { report(&format!("读取 cookie 出错：{e}")); }
                if errs > 8 { return Err(format!("CDP 反复断开，登录中断：{e}")); }
            }
        }
        if is_v2 {
            // 新版：SSO 回来后先有 jwt，跳到 /v2/pc 才种下 ticket —— 两个都齐了才算登录完成
            if flat.contains_key("jwt") && flat.contains_key("ticket") { break; }
        } else {
            if flat.contains_key("jwt") { break; }
            if flat.contains_key("sessionid") && flat.contains_key("csrftoken") { break; }
        }
        ticks += 1;
        if ticks % 4 == 0 {
            report(&format!("等待登录…已等 {} 秒（当前 {} 个 cookie）", t0.elapsed().as_secs(), flat.len()));
        }
        sleep(Duration::from_millis(1500));
    }
    if !(flat.contains_key("jwt") || flat.contains_key("UTalkSession")) {
        let _ = child.kill();
        return Err(format!("等不到登录态（{} 秒超时，只看到 {} 个 cookie）", timeout_secs, flat.len()));
    }

    report(if is_v2 { "已检测到登录 cookie，正在补播放器会话（新版会话可选）" } else { "已检测到登录 cookie，正在补播放器会话" });
    // 平台现在要求浏览器自己走一遍统一认证才下发 ucontent 的会话 cookie，服务端直连拿不到，见 handshake
    // 新版（v2）的播放页本来就不用 ucontent 的 sessionid/csrftoken，握手失败不算错
    if let Err(e) = handshake(&mut cdp, &mut flat) {
        if !is_v2 { let _ = child.kill(); return Err(e); }
    }

    let msg = persist(env_dir, &mut flat);
    let _ = child.kill();
    msg
}

const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

/// ucontent 的会话入口：会 302 到 /cas-auth/login/ → SSO，认证通过后回跳并下发 sessionid / csrftoken / ucontent
const HANDSHAKE_URL: &str = "https://ucontent.unipus.cn/login?next=/course/api/user";

/// 补 ucontent 的 sessionid / csrftoken / ucontent。
/// 平台改版后这三个 cookie 只能由浏览器自己走一遍统一认证（/login → /cas-auth/login → SSO → 回跳）才下发：
/// 服务端直连 /auth/api/user 只会被 302 到内网域名 lms-backend（本机 DNS 解析不了），播放器页又是纯静态页。
/// 所以开一个后台标签页访问握手入口，等 cookie 落进同一个 profile 后关掉它 ——
/// 不动用户正在看的窗口，也不加载播放器页（不会触发录音机权限弹窗）。
fn handshake(cdp: &mut Cdp, flat: &mut serde_json::Map<String, Value>) -> Result<(), String> {
    fn has(flat: &serde_json::Map<String, Value>, k: &str) -> bool {
        flat.get(k).and_then(|v| v.as_str()).map(|s| !s.is_empty()).unwrap_or(false)
    }
    let target = cdp.call("Target.createTarget", json!({ "url": HANDSHAKE_URL, "background": true }), None)
        .map_err(|e| format!("打开后台标签页失败：{e}"))?;
    let tid = target.get("targetId").and_then(|s| s.as_str()).unwrap_or("").to_string();
    let mut ok = false;
    for _ in 0..20 {
        sleep(Duration::from_millis(1000));
        if let Ok(v) = cdp.call("Storage.getCookies", json!({}), None) {
            for (k, val) in cookie_map(cookie_array(&v)) { flat.insert(k, val); }
        }
        if has(flat, "sessionid") && has(flat, "csrftoken") { ok = true; break; }
    }
    if !tid.is_empty() { let _ = cdp.call("Target.closeTarget", json!({ "targetId": tid }), None); }
    if ok { return Ok(()); }
    Err("没拿到 ucontent 的会话（sessionid / csrftoken）：内置浏览器里的登录可能已过期，重新登录后再点一次「已登录，抓取登录态」".into())
}

/// 从 SSO 的 jwt cookie（RS256，payload 里有 openId）解出 openId —— 新版（v2）登录下 /auth/api/user 拿到的是 302，
/// 只能用 jwt payload 兜底
fn jwt_open_id(jwt: &str) -> String {
    let part = match jwt.split('.').nth(1) { Some(p) => p, None => return String::new() };
    let raw = base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(part.trim_end_matches('=').as_bytes()).ok()
        .or_else(|| base64::engine::general_purpose::URL_SAFE.decode(part.as_bytes()).ok());
    let v: Value = raw.and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(Value::Null);
    v.get("openId").or_else(|| v.get("open_id")).and_then(|s| s.as_str()).unwrap_or("").to_string()
}

/// Utalk v2：用 utalk.unipus.cn 的 ticket cookie 换 account/login 的 userToken（24h），再问 jgy 拿学生角色 id。
/// 返回 (userToken, roleId, appUserId, ssoId)；拿不到就都是空。
fn v2_tokens_from_ticket(flat: &serde_json::Map<String, Value>) -> (String, String, i64, String) {
    let ticket = flat.get("ticket").and_then(|v| v.as_str()).unwrap_or("").to_string();
    if ticket.is_empty() { return (String::new(), String::new(), 0, String::new()); }
    let hdr = flat.iter().map(|(k, v)| format!("{}={}", k, v.as_str().unwrap_or(""))).collect::<Vec<_>>().join("; ");
    let resp = ureq::post("https://utalk.unipus.cn/apiv2/app/account/login")
        .timeout(Duration::from_secs(20))
        .set("Content-Type", "application/json;charset=utf8")
        .set("uni-ticket", &ticket)
        .set("uni-service", "https://utalk.unipus.cn/v2/pc")
        .set("Cookie", &hdr)
        .set("Origin", "https://utalk.unipus.cn")
        .set("Referer", "https://utalk.unipus.cn/v2/pc/login")
        .set("User-Agent", UA)
        .send_string("{}");
    let text = match resp { Ok(r) => r.into_string().unwrap_or_default(), Err(_) => return (String::new(), String::new(), 0, String::new()) };
    let v: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    if v.get("code").and_then(|c| c.as_i64()).unwrap_or(-1) != 0 { return (String::new(), String::new(), 0, String::new()); }
    let rs = v.get("rs").cloned().unwrap_or(Value::Null);
    let tok = rs.get("userToken").and_then(|s| s.as_str()).unwrap_or("").to_string();
    let uid = rs.get("appUserId").and_then(|s| s.as_str()).and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
    let sso = rs.get("ssoId").and_then(|s| s.as_str()).unwrap_or("").to_string();
    let mut role = String::new();
    if !tok.is_empty() {
        if let Ok(r) = ureq::get("https://jgy.unipus.cn/tm/common/getRoleAndMenuList")
            .timeout(Duration::from_secs(15))
            .set("user-token", &tok).set("role-id", "null").set("app-id", "6")
            .set("uni-ticket", "null").set("check-session", "true")
            .set("Origin", "https://utalk.unipus.cn").set("Referer", "https://utalk.unipus.cn/")
            .set("User-Agent", UA).call() {
            if let Ok(b) = r.into_string() {
                if let Ok(j) = serde_json::from_str::<Value>(&b) {
                    if let Some(id) = j.pointer("/value/roleList/0/id") {
                        role = id.as_str().map(|s| s.to_string()).unwrap_or_else(|| id.to_string());
                    }
                }
            }
        }
    }
    (tok, role, uid, sso)
}

/// 把 CDP 读到的 cookie 落成 cookies.json，并换出 openId/userId
fn persist(env_dir: &Path, flat: &mut serde_json::Map<String, Value>) -> Result<String, String> {
    fn get(flat: &serde_json::Map<String, Value>, k: &str) -> String { flat.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string() }
    let mut open_id = String::new();
    let mut user_id: i64 = 0;
    let mut last_status: u16 = 0;
    let mut last_body = String::new();
    for attempt in 0..4 {
        let hdr = flat.iter().map(|(k, v)| format!("{}={}", k, v.as_str().unwrap_or(""))).collect::<Vec<_>>().join("; ");
        let resp = ureq::get(&format!("{HOST}/auth/api/user"))
            .timeout(Duration::from_secs(20))
            .set("Cookie", &hdr)
            .set("X-CSRFTOKEN", &get(flat, "csrftoken"))
            .set("uni-client-ver", "12040")
            .set("Content-type", "application/json")
            .set("Accept", "application/json, text/plain, */*")
            .set("X-Requested-With", "XMLHttpRequest")
            .set("Referer", &format!("{HOST}/_utalk_default/pc.html?cid=<REDACTED_CLASSID>"))
            .set("Origin", HOST)
            .set("User-Agent", UA)
            .call();
        let (st, body, set_cookies) = match resp {
            Ok(r) => {
                let sc: Vec<String> = r.all("set-cookie").into_iter().map(|s| s.to_string()).collect();
                (r.status(), r.into_string().unwrap_or_default(), sc)
            }
            Err(ureq::Error::Status(code, r)) => {
                let sc: Vec<String> = r.all("set-cookie").into_iter().map(|s| s.to_string()).collect();
                (code, r.into_string().unwrap_or_default(), sc)
            }
            Err(e) => (0, e.to_string(), Vec::new()),
        };
        // 服务端可能在响应里补 sessionid / csrftoken，收下后再试
        for c in set_cookies {
            if let Some(nv) = c.split(';').next() {
                if let Some((k, v)) = nv.split_once('=') {
                    let (k, v) = (k.trim(), v.trim());
                    if !k.is_empty() && !v.is_empty() { flat.insert(k.to_string(), json!(v)); }
                }
            }
        }
        last_status = st;
        last_body = body.clone();
        if let Ok(v) = serde_json::from_str::<Value>(&body) {
            open_id = v.get("open_id").and_then(|s| s.as_str()).unwrap_or("").to_string();
            user_id = v.get("user_id").and_then(|n| n.as_i64()).unwrap_or(0);
        }
        if !open_id.is_empty() { break; }
        let _ = attempt;
        sleep(Duration::from_secs(2));
    }

    // v2（新版）登录走 SSO：/auth/api/user 在 v2 下会被 302 到内网 lms-backend（拿不到 openId），
    // openId 改从 SSO 的 jwt payload 解出来；有 utalk 的 ticket 就顺手换一份 v2 的 userToken / 角色 id 存进来。
    if open_id.is_empty() { open_id = jwt_open_id(&get(flat, "jwt")); }
    let (v2_token, v2_role, v2_uid, v2_sso) = v2_tokens_from_ticket(flat);
    if open_id.is_empty() && !v2_sso.is_empty() { open_id = v2_sso; }
    if user_id <= 0 && v2_uid > 0 { user_id = v2_uid; }

    let out = json!({
        "ucontent.unipus.cn": {
            "sessionid": get(flat, "sessionid"),
            "csrftoken": get(flat, "csrftoken"),
            "ucontent": get(flat, "ucontent"),
        },
        ".unipus.cn": {
            "jwt": get(flat, "jwt"),
            "Y1vJ4IdorMglXdNk": get(flat, "Y1vJ4IdorMglXdNk"),
            "SSOExpireTime": get(flat, "SSOExpireTime"),
            "AFsyuFERGolRTTwfegrggT": get(flat, "AFsyuFERGolRTTwfegrggT"),
        },
        // Utalk 课程页链接要用的会话（/api/stu/tutorial/content 认这个 cookie）
        // v2（新版）：ticket 是 /apiv2/app/account/login 的凭据，UTalk2ForUserInfo 是 v2 前端读的用户信息
        "utalk.unipus.cn": {
            "UTalkSession": get(flat, "UTalkSession"),
            "ticket": get(flat, "ticket"),
            "UTalk2ForUserInfo": get(flat, "UTalk2ForUserInfo"),
            "JSESSIONID": get(flat, "JSESSIONID"),
        },
        "jwtToke": mint_jwt(&open_id),
        "openId": open_id,
        "userId": if user_id > 0 { json!(user_id) } else { Value::Null },
        "v2UserToken": v2_token,
        "v2RoleId": v2_role,
        "v2UserId": v2_uid,
        "savedAt": super::store::now(),
    });
    let mut f = std::fs::File::create(env_dir.join("cookies.json")).map_err(|e| e.to_string())?;
    f.write_all(serde_json::to_string_pretty(&out).unwrap_or_default().as_bytes()).map_err(|e| e.to_string())?;

    if open_id.is_empty() {
        dump_debug(env_dir, flat, last_status, &last_body);
        let why = if !flat.contains_key("jwt") {
            "没拿到 SSO 的 jwt cookie——窗口里可能只登了 Utalk 首页，没走完统一认证"
        } else if !flat.contains_key("sessionid") || !flat.contains_key("csrftoken") {
            "拿到了 jwt，但缺 ucontent 的 sessionid / csrftoken"
        } else {
            "cookie 看起来齐了，但 /auth/api/user 仍拒绝（可能是 csrftoken 域不对或会话已过期）"
        };
        Ok(format!("cookie 已保存，但没能换到 open_id：{why}。已在环境目录写 login-debug.json，点一次『登录 / 重登』可再试。"))
    } else {
        Ok(format!("登录成功：openId={} userId={}", open_id, user_id))
    }
}

/// 从已经开着的内置浏览器里"收割"登录态（用户在那个窗口里自己登录完）
pub fn harvest(env_dir: &Path, port: u16) -> Result<String, String> {
    let ver = ureq::get(&format!("http://127.0.0.1:{port}/json/version"))
        .timeout(Duration::from_secs(5)).call().map_err(|e| format!("内置浏览器没响应: {e}"))?;
    let body = ver.into_string().map_err(|e| e.to_string())?;
    let ws_url = serde_json::from_str::<Value>(&body).ok()
        .and_then(|v| v.get("webSocketDebuggerUrl").and_then(|s| s.as_str()).map(|s| s.to_string()))
        .ok_or("拿不到内置浏览器的 CDP 地址")?;
    let mut cdp = Cdp::connect(&ws_url)?;

    let is_v2 = super::course::plat_of(env_dir) == "utalk2";
    let mut flat = serde_json::Map::new();
    for i in 0..20 {
        if let Ok(v) = cdp.call("Storage.getCookies", json!({}), None) {
            flat = cookie_map(cookie_array(&v));
        }
        if is_v2 {
            if flat.contains_key("jwt") && flat.contains_key("ticket") { break; }
        } else {
            if flat.contains_key("jwt") { break; }
            if flat.contains_key("sessionid") && flat.contains_key("csrftoken") { break; }
        }
        if i == 19 { return Err("内置浏览器里还没登录（没看到 jwt cookie）：先在窗口里登进去再点这里".into()); }
        sleep(Duration::from_millis(600));
    }
    if !(flat.contains_key("sessionid") && flat.contains_key("csrftoken")) {
        // 老版必须补 ucontent 的会话（握手）；新版（v2）根本没有这些 cookie，握手失败不算错
        if let Err(e) = handshake(&mut cdp, &mut flat) {
            if !is_v2 { return Err(e); }
        }
    }
    let msg = persist(env_dir, &mut flat)?;
    let oid = super::store::cookies(env_dir).get("openId").and_then(|v| v.as_str()).unwrap_or("").to_string();
    if oid.is_empty() { return Err(msg); }
    Ok(msg)
}


pub fn env_login_status(env_dir: &Path) -> (bool, i64) {
    let ck = super::store::cookies(env_dir);
    let expire = ck.pointer("/.unipus.cn/SSOExpireTime").and_then(|v| v.as_str())
        .and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
    // 光有 jwtToke 不算登录：缺 ucontent 的 csrftoken 时跑课会被拒，界面必须回到「抓取登录态」那一步
    let has_session = ck.pointer("/ucontent.unipus.cn/csrftoken").and_then(|v| v.as_str())
        .map(|s| !s.is_empty()).unwrap_or(false);
    // 新版（v2）登录没有 ucontent 的 csrftoken：有 utalk 的 ticket 或 v2UserToken 也算登录
    let has_v2 = ck.pointer("/utalk.unipus.cn/ticket").and_then(|v| v.as_str()).map(|s| !s.is_empty()).unwrap_or(false)
        || ck.get("v2UserToken").and_then(|v| v.as_str()).map(|s| !s.is_empty()).unwrap_or(false);
    (ck.get("jwtToke").is_some() && (has_session || has_v2) && expire > super::store::now(), expire)
}

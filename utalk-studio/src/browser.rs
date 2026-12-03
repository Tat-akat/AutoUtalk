// 登录：起一个只属于该环境的浏览器（Edge/Chrome，独立 user-data-dir），用户手动登录，
// 应用用 CDP 抓 cookie → 写 cookies.json（按域分组）＋ 自签 jwtToke ＋ 换出 openId/userId。
// 支持 --browser lightpanda（无 GUI 环境/无头托管时用它，需 lightpanda 在 PATH 或 UTALK_LIGHTPANDA 指定）。
use base64::Engine;
use serde_json::{json, Value};
use std::io::Write;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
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

fn browser_cmd() -> (String, Vec<String>) {
    if let Ok(lp) = std::env::var("UTALK_BROWSER_ENGINE") {
        if lp == "lightpanda" {
            let exe = std::env::var("UTALK_LIGHTPANDA").unwrap_or_else(|_| "lightpanda".into());
            return (exe, vec!["serve".into()]);
        }
    }
    let cands = [
        "C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe",
        "C:\\Program Files\\Microsoft\\Edge\\Application\\msedge.exe",
        "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe",
    ];
    for c in cands {
        if Path::new(c).exists() { return (c.to_string(), Vec::new()); }
    }
    ("msedge".to_string(), Vec::new())
}

fn b64url(b: &[u8]) -> String { base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(b) }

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

fn cdp(ws_url: &str, method: &str, params: Value) -> Result<Value, String> {
    let (mut ws, _) = tungstenite::connect(ws_url).map_err(|e| format!("CDP 连接失败: {e}"))?;
    let req = json!({ "id": 1, "method": method, "params": params });
    ws.send(tungstenite::Message::Text(req.to_string())).map_err(|e| e.to_string())?;
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    loop {
        if std::time::Instant::now() > deadline { return Err("CDP 超时".into()); }
        match ws.read() {
            Ok(tungstenite::Message::Text(t)) => {
                if let Ok(v) = serde_json::from_str::<Value>(&t) {
                    if v.get("id").and_then(|i| i.as_i64()) == Some(1) {
                        if let Some(err) = v.get("error") {
                            return Err(format!("CDP error: {err}"));
                        }
                        return Ok(v.get("result").cloned().unwrap_or(Value::Null));
                    }
                }
            }
            Ok(_) => {}
            Err(e) => return Err(format!("CDP 读失败: {e}")),
        }
    }
}

fn cookie_map(v: &Value) -> serde_json::Map<String, Value> {
    let mut out = serde_json::Map::new();
    if let Some(arr) = v.as_array() {
        for c in arr {
            let dom = c.get("domain").and_then(|d| d.as_str()).unwrap_or("");
            if !dom.trim_start_matches('.').ends_with("unipus.cn") { continue; }
            let name = c.get("name").and_then(|s| s.as_str()).unwrap_or("");
            let val = c.get("value").and_then(|s| s.as_str()).unwrap_or("");
            out.insert(name.to_string(), json!(val));
        }
    }
    out
}

/// 阻塞式登录，返回给人看的说明。调用方应放到独立线程里跑。
pub fn login(env_dir: &Path, timeout_secs: u64) -> Result<String, String> {
    std::fs::create_dir_all(env_dir.join(".browser")).map_err(|e| e.to_string())?;
    let port = free_port();
    let (exe, mut args) = browser_cmd();
    let lightpanda = std::env::var("UTALK_BROWSER_ENGINE").map(|v| v == "lightpanda").unwrap_or(false);

    if lightpanda {
        args.push(format!("--host=127.0.0.1"));
        args.push(format!("--port={port}"));
    } else {
        args.push(format!("--remote-debugging-port={port}"));
        args.push(format!("--user-data-dir={}", env_dir.join(".browser").to_string_lossy()));
        args.push("--no-first-run".into());
        args.push("--no-default-browser-check".into());
        args.push("--new-window".into());
        args.push(START_URL.into());
    }
    let mut child = Command::new(&exe).args(&args)
        .stdout(Stdio::null()).stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("启动浏览器失败({exe}): {e}"))?;

    // 等 CDP 就绪
    let mut ready = false;
    for _ in 0..80 {
        let r = ureq::get(&format!("http://127.0.0.1:{port}/json/version")).call();
        if r.is_ok() { ready = true; break; }
        sleep(Duration::from_millis(300));
    }
    if !ready {
        let _ = child.kill();
        return Err("浏览器 CDP 没起来".into());
    }

    // 自己开标签页，避免拿到首次运行的 edge:// 对话框
    let ws_url = {
        let mut found = None;
        for _ in 0..40 {
            let url = format!("http://127.0.0.1:{port}/json/new?{}", START_URL);
            if let Ok(resp) = ureq::request("PUT", &url).call() {
                if let Ok(body) = resp.into_string() {
                    if let Ok(v) = serde_json::from_str::<Value>(&body) {
                        if let Some(w) = v.get("webSocketDebuggerUrl").and_then(|s| s.as_str()) {
                            found = Some(w.to_string());
                            break;
                        }
                    }
                }
            }
            sleep(Duration::from_millis(400));
        }
        found.ok_or("拿不到标签页")?
    };

    let _ = cdp(&ws_url, "Page.enable", json!({}));
    let _ = cdp(&ws_url, "Page.navigate", json!({ "url": START_URL }));

    let mut flat = serde_json::Map::new();
    let deadline = std::time::Instant::now() + Duration::from_secs(timeout_secs);
    while std::time::Instant::now() < deadline {
        if let Ok(res) = cdp(&ws_url, "Network.getAllCookies", json!({})) {
            flat = cookie_map(&res);
            let has = flat.contains_key("jwt") || flat.contains_key("UTalkSession");
            if has { break; }
        }
        sleep(Duration::from_millis(1500));
    }
    if !(flat.contains_key("jwt") || flat.contains_key("UTalkSession")) {
        let _ = child.kill();
        return Err("等不到登录态（超时）".into());
    }
    // 访问一次播放器页，补 sessionid / csrftoken
    let _ = cdp(&ws_url, "Page.navigate", json!({ "url": format!("{HOST}/_utalk_default/pc.html?cid=1059146") }));
    sleep(Duration::from_secs(5));
    if let Ok(res) = cdp(&ws_url, "Network.getAllCookies", json!({})) {
        for (k, v) in cookie_map(&res) { flat.insert(k, v); }
    }

    let get = |k: &str| flat.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
    let hdr = flat.iter().map(|(k, v)| format!("{}={}", k, v.as_str().unwrap_or(""))).collect::<Vec<_>>().join("; ");
    let mut open_id = String::new();
    let mut user_id: i64 = 0;
    if let Some(v) = ureq::get(&format!("{HOST}/auth/api/user"))
        .set("Cookie", &hdr)
        .set("X-CSRFTOKEN", &get("csrftoken"))
        .set("uni-client-ver", "12040")
        .set("Content-type", "application/json")
        .set("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/131.0.0.0 Safari/537.36")
        .call()
        .ok()
        .and_then(|resp| resp.into_string().ok())
        .and_then(|body| serde_json::from_str::<Value>(&body).ok())
    {
        open_id = v.get("open_id").and_then(|s| s.as_str()).unwrap_or("").to_string();
        user_id = v.get("user_id").and_then(|n| n.as_i64()).unwrap_or(0);
    }

    let out = json!({
        "ucontent.unipus.cn": {
            "sessionid": get("sessionid"),
            "csrftoken": get("csrftoken"),
            "ucontent": get("ucontent"),
        },
        ".unipus.cn": {
            "jwt": get("jwt"),
            "Y1vJ4IdorMglXdNk": get("Y1vJ4IdorMglXdNk"),
            "SSOExpireTime": get("SSOExpireTime"),
            "AFsyuFERGolRTTwfegrggT": get("AFsyuFERGolRTTwfegrggT"),
        },
        "jwtToke": mint_jwt(&open_id),
        "openId": open_id,
        "userId": if user_id > 0 { json!(user_id) } else { Value::Null },
        "savedAt": super::store::now(),
    });
    let mut f = std::fs::File::create(env_dir.join("cookies.json")).map_err(|e| e.to_string())?;
    f.write_all(serde_json::to_string_pretty(&out).unwrap_or_default().as_bytes()).map_err(|e| e.to_string())?;

    let _ = child.kill();
    Ok(format!("登录成功：openId={} userId={}", open_id, if user_id > 0 { user_id.to_string() } else { "?".into() }))
}

pub fn env_login_status(env_dir: &Path) -> (bool, i64) {
    let ck = super::store::cookies(env_dir);
    let expire = ck.pointer("/.unipus.cn/SSOExpireTime").and_then(|v| v.as_str())
        .and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
    (ck.get("jwtToke").is_some() && expire > super::store::now(), expire)
}

#[allow(dead_code)]
pub fn browser_path() -> PathBuf { PathBuf::from(browser_cmd().0) }

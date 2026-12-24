// 更新：查 GitHub Release → 并发测速选下载源 → 解压到 staging → 校验 → 写升级脚本并重启。
// 进度放全局状态 UPD，/api/update/apply 立刻返回，前端轮询 /api/update/status。
use crate::http::*;
use crate::*;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tiny_http::Method;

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

/// 更新域路由；没接住的请求原样退回给 serve()
#[allow(unused_variables)]
pub fn route(
    mut req: tiny_http::Request,
    method: Method,
    path: String,
    query: std::collections::HashMap<String, String>,
    utalk: PathBuf,
    runs: runner::Runs,
    login_busy: Arc<Mutex<Vec<String>>>,
    login_msg: Arc<Mutex<std::collections::HashMap<String, String>>>,
    port: u16,
    base: PathBuf,
) -> Result<(), tiny_http::Request> {
    match (method, path.as_str()) {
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
                if !url.starts_with("https://") { err_resp(req, 400, "缺少下载地址"); return Ok(()); }
                if upd_get().busy { json_resp(req, json!({ "ok": true, "busy": true, "msg": "已经在更新中" })); return Ok(()); }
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
                    let script_ok = root.join("utalk").join("src").join("autorun.mjs").exists() || base2.join("utalk").join("src").join("autorun.mjs").exists();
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
                return Ok(());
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
        _ => return Err(req),
    }
    Ok(())
}

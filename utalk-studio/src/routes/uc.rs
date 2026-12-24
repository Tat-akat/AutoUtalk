// U校园（ucontent / uai）：登录、抓会话、拉目录、做题、看视频、答案库。
// 脚本在 <utalk>/ucampus/scripts/，每个账号环境的会话与产物在 <env>/ucampus/。
use crate::http::*;
use crate::*;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tiny_http::Method;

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

/// U校园 域路由；没接住的请求原样退回给 serve()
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
                    "hasScripts": uc_root(&utalk).join("scripts").join("uc_run.mjs").exists() && uc_root(&utalk).join("scripts").join("uc_link.mjs").exists(),
                    "home": home.to_string_lossy(),
                }));
            }
            (Method::Post, "/api/uc/login") => {
                let v = body_of(&mut req);
                let env = s(&v, "env");
                let dir = store::dir_of(&utalk, &env);
                if !dir.exists() { err_resp(req, 400, "环境不存在"); return Ok(()); }
                let script = uc_root(&utalk).join("scripts").join("uc_login.mjs");
                if !script.exists() { err_resp(req, 400, "找不到 uc_login.mjs（utalk\\ucampus\\scripts）—— 重新打包一次"); return Ok(()); }
                let key = uc_key(&env);
                let busy = login_busy.lock().map(|m| m.contains(&key)).unwrap_or(false);
                if busy { json_resp(req, json!({ "ok": true, "busy": true, "msg": "已经在登录中" })); return Ok(()); }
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
                let port = match shell_port(&env) { Some(p) => p, None => { err_resp(req, 400, "请先点「打开内置浏览器」并在窗口里登录 U校园"); return Ok(()); } };
                let script = uc_root(&utalk).join("scripts").join("uc_login.mjs");
                if !script.exists() { err_resp(req, 400, "找不到 uc_login.mjs（utalk\\ucampus\\scripts）—— 重新打包一次"); return Ok(()); }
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
            (Method::Get, "/api/uc/courses") => {
                let env = query.get("env").cloned().unwrap_or_default();
                let home = uc_home(&utalk, &env);
                let script = uc_root(&utalk).join("scripts").join("uc_run.mjs");
                if !script.exists() { err_resp(req, 400, "找不到 uc_run.mjs（utalk\\ucampus\\scripts）—— 重新打包一次"); return Ok(()); }
                if !home.join("session.json").exists() { err_resp(req, 400, "这个账号环境还没登录 U校园：先在上面点「登录 U校园」。"); return Ok(()); }
                let mut cmd = std::process::Command::new(node_of(&utalk));
                cmd.arg(&script).arg("--courses").arg("--home").arg(&home).current_dir(uc_root(&utalk));
                match cmd.output() {
                    Ok(o) => {
                        let so = String::from_utf8_lossy(&o.stdout).to_string();
                        let line = so.lines().rev().find(|l| l.trim_start().starts_with('{')).unwrap_or("");
                        match serde_json::from_str::<Value>(line) {
                            Ok(v) => json_resp(req, v),
                            Err(_) => err_resp(req, 400, &format!("拉课程列表失败：{}", String::from_utf8_lossy(&o.stderr).lines().last().unwrap_or("没有输出"))),
                        }
                    }
                    Err(e) => err_resp(req, 500, &format!("启动 node 失败：{e}")),
                }
            }
            (Method::Get, "/api/uc/plan") => {
                let env = query.get("env").cloned().unwrap_or_default();
                let home = uc_home(&utalk, &env);
                let script = uc_root(&utalk).join("scripts").join("uc_run.mjs");
                if !script.exists() { err_resp(req, 400, "找不到 uc_run.mjs（utalk\\ucampus\\scripts）—— 重新打包一次"); return Ok(()); }
                if !home.join("session.json").exists() { err_resp(req, 400, "这个账号环境还没登录 U校园：先在上面点「登录 U校园」。"); return Ok(()); }
                let out_dir = home.join("out");
                let mut cmd = std::process::Command::new(node_of(&utalk));
                cmd.arg(&script).arg("--plan-json").arg("--home").arg(&home).arg("--out").arg(&out_dir);
                // 粘贴的课程链接 / 手动挑的那本教材：让脚本按它选课再拉目录（选中的会被记住）
                if let Some(link) = query.get("link").filter(|s| !s.trim().is_empty()) { cmd.arg("--link").arg(link); }
                if let Some(pick) = query.get("pick").filter(|s| !s.trim().is_empty()) { cmd.arg("--pick").arg(pick); }
                cmd.current_dir(uc_root(&utalk));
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
                if !store::dir_of(&utalk, &env).exists() { err_resp(req, 400, "环境不存在"); return Ok(()); }
                if !home.join("session.json").exists() {
                    err_resp(req, 400, "这个账号环境还没登录 U校园：先在上面点「登录 U校园」，登录完成后再跑。");
                    return Ok(());
                }
                let script = uc_root(&utalk).join("scripts").join("uc_run.mjs");
                if !script.exists() { err_resp(req, 400, "找不到 uc_run.mjs（utalk\\ucampus\\scripts）—— 重新打包一次"); return Ok(()); }
                let mut a: Vec<String> = vec!["--home".into(), home.to_string_lossy().to_string(), "--out".into(), home.join("out").to_string_lossy().to_string()];
                let link = s(&v, "link");
                if !link.is_empty() { a.push("--link".into()); a.push(link); }
                let pick = s(&v, "pick");
                if !pick.is_empty() { a.push("--pick".into()); a.push(pick); }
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
                if !store::dir_of(&utalk, &env).exists() { err_resp(req, 400, "环境不存在"); return Ok(()); }
                if !home.join("session.json").exists() {
                    err_resp(req, 400, "这个账号环境还没登录 U校园：先在上面点「登录 U校园」。");
                    return Ok(());
                }
                let script = uc_root(&utalk).join("scripts").join("uc_video.mjs");
                if !script.exists() { err_resp(req, 400, "找不到 uc_video.mjs（utalk\\ucampus\\scripts）—— 重新打包一次"); return Ok(()); }
                let mut a: Vec<String> = vec!["--home".into(), home.to_string_lossy().to_string()];
                let link = s(&v, "link");
                if !link.is_empty() { a.push("--link".into()); a.push(link); }
                let pick = s(&v, "pick");
                if !pick.is_empty() { a.push("--pick".into()); a.push(pick); }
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
                if md.is_empty() { err_resp(req, 400, "还没有答案库：先跑一次。"); return Ok(()); }
                json_resp(req, json!({ "ok": true, "md": md, "result": result, "dir": out_dir.to_string_lossy() }));
            }
        _ => return Err(req),
    }
    Ok(())
}

// 路由：按域拆开，这里是核心域（页面 / 环境 / 登录 / 运行 / 日志 / 历史 / 目录 / 内置浏览器 / 课程 / AI / 语音合成）。
// serve() 依次把请求交给 core → update → uc，哪块接住（Ok）就直接响应；都返回 Err(req) 才走 404。
pub mod uc;
pub mod update;

use crate::http::*;
use crate::*;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tiny_http::Method;

/// 核心域路由；没接住的请求原样退回给 serve()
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
                if !dir.exists() { err_resp(req, 400, "环境不存在"); return Ok(()); }
                let busy = login_busy.lock().map(|m| m.contains(&env)).unwrap_or(false);
                if busy { json_resp(req, json!({ "ok": true, "busy": true })); return Ok(()); }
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
                if !dir.exists() { err_resp(req, 400, "环境不存在"); return Ok(()); }
                // 未登录就直接给可执行的提示，不要把 ENOENT 丢进日志
                let ckf = dir.join("cookies.json");
                if !ckf.exists() {
                    err_resp(req, 400, "这个环境还没有登录（找不到 cookies.json）。步骤：① 点顶部「打开内置浏览器」，在弹出的窗口里登录 Utalk；② 回主界面点「抓取登录态」，顶栏变绿「已登录 · uid …」；③ 再点「跑选中」。每个账号环境要各登录一次。");
                    return Ok(());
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
                    return Ok(());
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
                if !dir.exists() { err_resp(req, 400, "环境不存在"); return Ok(()); }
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
                if !dir.exists() { err_resp(req, 400, "环境不存在"); return Ok(()); }
                let port = match shell_port(&env) { Some(p) => p, None => { err_resp(req, 400, "请先打开内置浏览器并在里面登录"); return Ok(()); } };
                match browser::harvest(&dir, port) {
                    Ok(msg) => json_resp(req, json!({ "ok": true, "msg": msg })),
                    Err(e) => err_resp(req, 400, &e),
                }
            }
            // 内置浏览器没有地址栏：应用界面把当前网址显示出来，并允许改地址「前往」/ 复制
            (Method::Post, "/api/shell/nav") => {
                let v = body_of(&mut req);
                let env = s(&v, "env");
                let port = match shell_port(&env) { Some(p) => p, None => { err_resp(req, 400, "请先打开内置浏览器"); return Ok(()); } };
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
                    return Ok(());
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
                if !dir.exists() { err_resp(req, 400, "环境不存在"); return Ok(()); }
                let p = s(&v, "plat");
                if p != "utalk" && p != "utalk2" { err_resp(req, 400, "plat 只能是 utalk 或 utalk2"); return Ok(()); }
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
                if !dir.exists() { err_resp(req, 400, "环境不存在"); return Ok(()); }
                let input = s(&v, "url");
                if input.trim().is_empty() { err_resp(req, 400, "请粘贴课程或课时链接"); return Ok(()); }
                let (mut cid, mut class_id) = course::parse_url(&input);
                // 也允许直接粘贴 course-v1:... 或纯数字 classId
                if cid.is_empty() && input.trim().starts_with("course-v1:") { cid = input.trim().to_string(); }
                if class_id.is_empty() && input.trim().chars().all(|c| c.is_ascii_digit()) && !input.trim().is_empty() {
                    class_id = input.trim().to_string();
                }
                if cid.is_empty() && class_id.is_empty() && course::assignment_id(&input).is_empty() && !course::is_v2_url(&input) {
                    err_resp(req, 400, "链接里没找到 course-v1:… / tutorialId=… / cid=…；请在浏览器里打开该课程的任意一个课时，再复制地址栏整条链接");
                    return Ok(());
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
                    return Ok(());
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
                        Err(e) => { err_resp(req, 400, &e); return Ok(()); }
                    }
                }
                if cid.is_empty() {
                    // 只有 classId、没有课程 ID：不能默默沿用旧课程（那样会“切换成功”却还是旧目录、旧名字）
                    let (c0, k0) = course::course_of(&dir);
                    if class_id.is_empty() { cid = c0; }
                    else if class_id == k0 { cid = c0; }
                    else {
                        err_resp(req, 400, "这个链接里只有 classId，没有课程 ID（course-v1:…）。请在 Utalk 课程页（地址含 tutorialId=…）整条复制过来，或进入某个课时、复制播放器地址栏的链接");
                        return Ok(());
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
                if env.is_empty() { err_resp(req, 400, "缺少 env"); return Ok(()); }
                let dir = store::dir_of(&utalk, &env);
                if !dir.exists() { err_resp(req, 400, "环境不存在"); return Ok(()); }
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
                if env.is_empty() { err_resp(req, 400, "缺少 env"); return Ok(()); }
                let dir = store::dir_of(&utalk, &env);
                if !dir.exists() { err_resp(req, 400, "环境不存在"); return Ok(()); }
                // 选了克隆样本就先体检，别等到跑课才炸
                if let Some(path) = v.get("mimo").and_then(|m| m.get("voice")).and_then(|x| x.as_str()) {
                    if path.ends_with(".mp3") || path.ends_with(".wav") || path.ends_with(".MP3") || path.ends_with(".WAV") {
                        if let Err(e) = store::sample_check(path) { err_resp(req, 400, &e); return Ok(()); }
                    }
                }
                // voiceclone 模型必须给样本路径，否则跑课时必然报 Unknown voice
                if let Some(m) = v.get("mimo") {
                    let model = m.get("model").and_then(|x| x.as_str()).unwrap_or("");
                    let voice = m.get("voice").and_then(|x| x.as_str()).unwrap_or("");
                    if model.contains("voiceclone") && !(voice.ends_with(".mp3") || voice.ends_with(".wav") || voice.ends_with(".MP3") || voice.ends_with(".WAV") || voice.starts_with("data:")) {
                        err_resp(req, 400, "voiceclone 需要样本音频：把「音色」填成 .wav / .mp3 的完整路径（10–30 秒干净人声，≤10 MB）");
                        return Ok(());
                    }
                }
                match store::tts_save(&dir, &v) {
                    Ok(_) => json_resp(req, json!({ "ok": true })),
                    Err(e) => err_resp(req, 500, &e.to_string()),
                }
            }
            // ---------- U校园（视听说教程）----------
        _ => return Err(req),
    }
    Ok(())
}

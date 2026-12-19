// 环境（账号）管理：envs/<id>/{cookies.json, catalog.json, results/, history.jsonl}
use serde_json::{json, Value};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

pub fn slug(s: &str) -> String {
    // 非 ASCII 名称（中文等）走短哈希，避免 "账号1"/"账号2" 都被清成同一个目录
    if !s.chars().all(|c| c.is_ascii()) {
        let mut h: u32 = 0x811c_9dc5;
        for b in s.as_bytes() { h ^= *b as u32; h = h.wrapping_mul(0x0100_0193); }
        return format!("env_{h:08x}");
    }
    let mut out = String::new();
    for c in s.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('_') {
            out.push('_');
        }
    }
    let t = out.trim_matches('_').to_string();
    if t.is_empty() { "env".into() } else { t }
}

pub fn envs_root(root: &Path) -> PathBuf { root.join("envs") }

pub fn list(root: &Path) -> Vec<Value> {
    let mut out = Vec::new();
    let dir = envs_root(root);
    if let Ok(rd) = fs::read_dir(&dir) {
        for e in rd.flatten() {
            let p = e.path();
            if !p.is_dir() { continue; }
            let id = p.file_name().and_then(|s| s.to_str()).unwrap_or("").to_string();
            let cfg: Value = fs::read_to_string(p.join("config.json")).ok()
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or_else(|| json!({}));
            let ck = cookies(&p);
            let expire = ck.pointer("/.unipus.cn/SSOExpireTime").and_then(|v| v.as_str())
                .and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
            out.push(json!({
                "id": id,
                "name": cfg.get("name").and_then(|v| v.as_str()).unwrap_or(&id),
                "openId": ck.get("openId").and_then(|v| v.as_str()).unwrap_or(""),
                "userId": ck.get("userId").cloned().unwrap_or(Value::Null),
                "hasCookies": ck.get("jwtToke").is_some(),
                "expire": expire,
                "expired": expire > 0 && expire < now() + 3600,
                "history": history(&p).len(),
            }));
        }
    }
    out.sort_by(|a, b| a["id"].as_str().unwrap_or("").cmp(b["id"].as_str().unwrap_or("")));
    out
}

pub fn create(root: &Path, name: &str) -> std::io::Result<PathBuf> {
    let dir = envs_root(root).join(slug(name));
    fs::create_dir_all(dir.join("results"))?;
    let cfg = serde_json::to_string_pretty(&json!({ "name": name, "created": now() })).unwrap_or_default();
    let _ = fs::write(dir.join("config.json"), cfg);
    if let Ok(m) = fs::read(root.join("mcq_answers.json")) {
        let _ = fs::write(dir.join("mcq_answers.json"), m);
    }
    if let Ok(c) = fs::read(root.join("catalog.json")) {
        let _ = fs::write(dir.join("catalog.json"), c);
    }
    Ok(dir)
}

pub fn dir_of(root: &Path, id: &str) -> PathBuf { envs_root(root).join(slug(id)) }

pub fn cookies(env: &Path) -> Value {
    fs::read_to_string(env.join("cookies.json")).ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(|| json!({}))
}

#[allow(dead_code)]
pub fn cookie_header(ck: &Value) -> String {
    let mut parts = Vec::new();
    if let Some(obj) = ck.as_object() {
        for (dom, bag) in obj {
            if !dom.contains("unipus") { continue; }
            if let Some(b) = bag.as_object() {
                for (k, v) in b {
                    if let Some(s) = v.as_str() { parts.push(format!("{}={}", k, s)); }
                }
            }
        }
    }
    parts.join("; ")
}

pub fn history(env: &Path) -> Vec<Value> {
    let mut out = Vec::new();
    if let Ok(s) = fs::read_to_string(env.join("history.jsonl")) {
        for line in s.lines().filter(|l| !l.trim().is_empty()) {
            if let Ok(v) = serde_json::from_str::<Value>(line) { out.push(v); }
        }
    }
    out
}

pub fn append_history(env: &Path, rows: &[Value]) {
    if rows.is_empty() { return; }
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(env.join("history.jsonl")) {
        for r in rows { let _ = writeln!(f, "{}", r); }
    }
}

/// 结果文件 results/<gid>.json 里所有题的平均分（保留 1 位小数）；没题/没分返回 None。
/// 用来给老版本写下的、score 为 null 的历史行补一个分（当时 run_report 的键是 scoreAvg，没认出来）。
pub fn avg_score(env: &Path, gid: &str) -> Option<f64> {
    let s = fs::read_to_string(env.join("results").join(format!("{gid}.json"))).ok()?;
    let v: Value = serde_json::from_str(&s).ok()?;
    let mut sum = 0.0f64;
    let mut n = 0usize;
    for r in v.get("results").and_then(|x| x.as_array())? {
        if let Some(sc) = r.get("score").and_then(|x| x.as_f64()) { sum += sc; n += 1; }
    }
    if n == 0 { return None; }
    Some(((sum / n as f64) * 10.0).round() / 10.0)
}

/// 历史行 + 给老版本漏记得分（score=null）的行用 results 平均分补上；纯文本/未作答的状态本身没有分，保持空
pub fn history_filled(env: &Path) -> Vec<Value> {
    let mut rows = history(env);
    for r in rows.iter_mut() {
        if r.get("score").map(|v| !v.is_null()).unwrap_or(false) { continue; }
        let st = r.get("status").and_then(|v| v.as_str()).unwrap_or("");
        if st.starts_with("pure-") || st == "needs-answer" || st == "dry" || st == "error" || st == "no-submit" { continue; }
        if let Some(gid) = r.get("gid").and_then(|v| v.as_str()) {
            if let Some(sc) = avg_score(env, gid) { r["score"] = json!(sc); }
        }
    }
    rows
}

/// 把 run_report.json 的条目转成历史行（每次跑完调用）
pub fn import_report(env: &Path) {
    let p = env.join("run_report.json");
    let Ok(s) = fs::read_to_string(&p) else { return };
    let Ok(v) = serde_json::from_str::<Value>(&s) else { return };
    let mut rows = Vec::new();
    if let Some(arr) = v.get("report").and_then(|r| r.as_array()) {
        for item in arr {
            rows.push(json!({
                "t": now(),
                "gid": item.get("gid").cloned().unwrap_or(Value::Null),
                "status": item.get("status").cloned().unwrap_or(Value::Null),
                // run_report.json 里是驼峰 scoreAvg（autorun 的 getProgress 返回）；老写法 score_avg / score 也认
                "score": item.get("scoreAvg").or_else(|| item.get("score_avg")).or_else(|| item.get("score")).cloned().unwrap_or(Value::Null),
            }));
        }
    }
    append_history(env, &rows);
    let _ = fs::remove_file(&p);
}

/// 目录：优先环境自己的 catalog.json（autorun 写出的规范形态），
/// 否则回退到根目录的原始 catalog.json 并归一化成 [{id,name,nodes:[{name,id,groups:[{id,name,tab,base}]}]}]
pub fn catalog(env: &Path, root: &Path) -> Vec<Value> {
    let read = |p: PathBuf| fs::read_to_string(p).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok());
    let raw = read(env.join("catalog.json")).or_else(|| read(root.join("catalog.json")));
    match raw {
        Some(Value::Array(a)) => a,
        Some(v) => {
            let toc = v.pointer("/rt/toc").or_else(|| v.get("toc")).and_then(|t| t.as_array()).cloned().unwrap_or_default();
            toc.iter().map(|u| {
                let nodes = u.get("children").and_then(|c| c.as_array()).cloned().unwrap_or_default();
                json!({
                    "id": u.get("id").cloned().unwrap_or(Value::Null),
                    "name": u.get("name").cloned().unwrap_or(Value::Null),
                    "nodes": nodes.iter().map(|n| {
                        let gs = n.get("children").and_then(|c| c.as_array()).cloned().unwrap_or_default();
                        json!({
                            "name": n.get("name").cloned().unwrap_or(Value::Null),
                            "id": n.get("id").or_else(|| n.get("url")).cloned().unwrap_or(Value::Null),
                            "groups": gs.iter().map(|g| json!({
                                "id": g.get("id").or_else(|| g.get("url")).cloned().unwrap_or(Value::Null),
                                "name": g.get("name").cloned().unwrap_or(Value::Null),
                                "tab": g.get("tab_type").cloned().unwrap_or(Value::Null),
                                "base": g.get("base").cloned().unwrap_or(Value::Null),
                            })).collect::<Vec<_>>()
                        })
                    }).collect::<Vec<_>>()
                })
            }).collect()
        }
        None => Vec::new(),
    }
}

// ---------- AI 配置（每个环境一份，缺省继承根目录）----------
pub fn ai_load(env: &Path, root: &Path) -> Value {
    let pick = |p: PathBuf| fs::read_to_string(p).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok());
    let mut v = pick(root.join("ai.json")).unwrap_or_else(|| json!({}));
    if let Some(own) = pick(env.join("ai.json")) {
        if let (Some(a), Some(b)) = (v.as_object_mut(), own.as_object()) {
            for (k, val) in b { a.insert(k.clone(), val.clone()); }
        }
    }
    v
}

pub fn ai_save(dir: &Path, body: &Value) -> std::io::Result<()> {
    let mut cur = fs::read_to_string(dir.join("ai.json")).ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .unwrap_or_else(|| json!({}));
    if let (Some(a), Some(b)) = (cur.as_object_mut(), body.as_object()) {
        for k in ["base", "key", "model", "header"] {
            if let Some(val) = b.get(k) {
                if val.as_str().map(|s| !s.is_empty()).unwrap_or(false) { a.insert(k.to_string(), val.clone()); }
            }
        }
    }
    let _ = fs::create_dir_all(dir);
    fs::write(dir.join("ai.json"), serde_json::to_string_pretty(&cur).unwrap_or_default())
}

// ---------------- TTS 配置（tts.json：provider/sapi/mimo/openai） ----------------

pub fn tts_load(env: &Path, root: &Path) -> Value {
    let pick = |p: PathBuf| fs::read_to_string(p).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok());
    let mut v = pick(root.join("tts.json")).unwrap_or_else(|| json!({}));
    if let Some(own) = pick(env.join("tts.json")) {
        if let (Some(a), Some(b)) = (v.as_object_mut(), own.as_object()) {
            for (k, val) in b { a.insert(k.clone(), val.clone()); }
        }
    }
    v
}

/// 只覆盖传入的非空字段；mimo.voice 可以是预置音色名，也可以是样本音频路径（voiceclone）
pub fn tts_save(dir: &Path, body: &Value) -> std::io::Result<()> {
    let mut cur = fs::read_to_string(dir.join("tts.json")).ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .unwrap_or_else(|| json!({}));
    let obj = cur.as_object_mut().map(|o| {
        o.entry("sapi").or_insert_with(|| json!({}));
        o.entry("mimo").or_insert_with(|| json!({}));
        o.entry("openai").or_insert_with(|| json!({}));
        o
    });
    if let Some(o) = obj {
        if let Some(p) = body.get("provider").and_then(|v| v.as_str()) {
            if !p.is_empty() { o.insert("provider".into(), json!(p)); }
        }
        let mut sub = |key: &str, fields: &[&str]| {
            if let Some(src) = body.get(key).and_then(|v| v.as_object()) {
                if let Some(dst) = o.get_mut(key).and_then(|v| v.as_object_mut()) {
                    for f in fields {
                        if let Some(val) = src.get(*f) {
                            let keep = match val {
                                Value::String(s) => !s.is_empty(),
                                Value::Number(_) => true,
                                _ => false,
                            };
                            if keep { dst.insert((*f).to_string(), val.clone()); }
                        }
                    }
                }
            }
        };
        sub("sapi", &["voice", "rate"]);
        sub("mimo", &["base", "model", "voice", "style", "key"]);
        sub("openai", &["base", "model", "voice", "key", "header", "format"]);
    }
    let _ = fs::create_dir_all(dir);
    fs::write(dir.join("tts.json"), serde_json::to_string_pretty(&cur).unwrap_or_default())
}

/// 克隆样本体检：存在、扩展名 mp3/wav、<=10MB
pub fn sample_check(path: &str) -> Result<String, String> {
    let p = Path::new(path);
    if !p.exists() { return Err(format!("找不到文件：{}", path)); }
    let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
    if ext != "mp3" && ext != "wav" { return Err(format!("只支持 mp3 / wav，当前是 .{}", ext)); }
    let size = fs::metadata(p).map(|m| m.len()).unwrap_or(0);
    if size > 10 * 1024 * 1024 { return Err(format!("样本太大（{:.1} MB > 10 MB），请裁短或降码率", size as f64 / 1048576.0)); }
    Ok(format!("{} · {:.0} KB", p.file_name().and_then(|s| s.to_str()).unwrap_or("sample"), size as f64 / 1024.0))
}

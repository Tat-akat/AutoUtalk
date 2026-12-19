// 课程：解析用户粘贴的课程/课时链接拿到 courseId + classId，抓目录并缓存到环境目录。
// 这样左侧列表不再固定是某一门课——任何账号选修的任意课程都能挂上来。
use serde_json::{json, Value};
use std::fs;
use std::path::Path;
use std::time::Duration;

pub const HOST: &str = "https://ucontent.unipus.cn";
pub const DEFAULT_CID: &str = "course-v1:Unipus+sxcet4speaking+2017_09";
pub const DEFAULT_CLASS: &str = "<REDACTED_CLASSID>";

pub fn config(env: &Path) -> Value {
    fs::read_to_string(env.join("config.json")).ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(|| json!({}))
}

/// 当前环境用的 (courseId, classId)
pub fn course_of(env: &Path) -> (String, String) {
    let c = config(env);
    let cid = c.get("courseId").and_then(|v| v.as_str()).filter(|s| !s.is_empty())
        .unwrap_or(DEFAULT_CID).to_string();
    let class = c.get("classId").and_then(|v| v.as_str()).filter(|s| !s.is_empty())
        .unwrap_or(DEFAULT_CLASS).to_string();
    (cid, class)
}

pub fn set_course(env: &Path, cid: &str, class_id: &str, name: &str) -> std::io::Result<()> {
    let mut c = config(env);
    if let Some(o) = c.as_object_mut() {
        if !cid.is_empty() { o.insert("courseId".into(), json!(cid)); }
        if !class_id.is_empty() { o.insert("classId".into(), json!(class_id)); }
        if !name.is_empty() { o.insert("courseName".into(), json!(name)); }
    }
    fs::create_dir_all(env)?;
    fs::write(env.join("config.json"), serde_json::to_string_pretty(&c).unwrap_or_default())
}

/// 从课程页/播放器链接里抠出 courseId 与 classId。
/// 例：https://ucontent.unipus.cn/_utalk_default/pc.html?cid=<REDACTED_CLASSID>#/course-v1:Unipus+sxcet4speaking+2017_09/courseware/u1/u1g1/u1g3/__main
pub fn parse_url(u: &str) -> (String, String) {
    let mut cid = String::new();
    let mut class_id = String::new();
    if let Some(i) = u.find("course-v1:") {
        let rest = &u[i..];
        let end = rest.find(|c: char| c == '/' || c == '?' || c == '#' || c == ' ' || c == '"' || c == '\'').unwrap_or(rest.len());
        cid = rest[..end].trim_end_matches('/').to_string();
    }
    for key in ["cid=", "classId=", "classid="] {
        if let Some(i) = u.find(key) {
            let rest = &u[i + key.len()..];
            let end = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
            if end > 0 { class_id = rest[..end].to_string(); break; }
        }
    }
    (cid, class_id)
}

/// 从链接里取数字参数，例如 tutorialId=<REDACTED_TUTORIALID> / curriculaId=<REDACTED_CURRICULAID>
pub fn query_num(u: &str, key: &str) -> String {
    if let Some(i) = u.find(key) {
        let rest = &u[i + key.len()..];
        let end = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
        if end > 0 { return rest[..end].to_string(); }
    }
    String::new()
}

/// Utalk 的课程页链接（`utalk.unipus.cn/page/showCourse.html?tutorialId=<REDACTED_TUTORIALID>&classId=<REDACTED_CLASSID>&curriculaId=<REDACTED_CURRICULAID>`）
/// 里没有 `course-v1:…` 课程 ID，只有 tutorialId。真正给 ucontent 用的课程 ID 要从 Utalk 的课程信息接口
/// `/api/stu/tutorial/content` 的 `rs.realTutorialId` 取（页面里 `courseId = s.realTutorialId`）。
/// 该接口认 Utalk 自己的会话 cookie（UTalkSession，登录时由 utalk.unipus.cn 种下，连同 .unipus.cn 的 jwt 一起发）。
pub fn resolve_utalk(env: &Path, tutorial_id: &str, curricula_id: &str, class_id: &str) -> Result<(String, String), String> {
    let ck = super::store::cookies(env);
    let cookie = super::store::cookie_header(&ck);
    if ck.pointer("/utalk.unipus.cn/UTalkSession").and_then(|v| v.as_str()).map(|s| s.is_empty()).unwrap_or(true) {
        return Err("课程页链接需要 Utalk 的登录会话（cookies.json 里没有 UTalkSession）：请点顶部『打开内置浏览器』→ 在窗口里登录一次 → 回主界面点常驻的『抓取登录态』，然后再粘贴这个链接".into());
    }
    let body = json!({ "tutorialId": tutorial_id, "curriculaId": curricula_id, "classId": class_id }).to_string();
    let ua = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";
    let resp = ureq::post("https://utalk.unipus.cn/api/stu/tutorial/content")
        .timeout(Duration::from_secs(20))
        .set("Cookie", &cookie)
        .set("Content-Type", "application/json;charset=UTF-8")
        .set("Accept", "application/json, text/javascript, */*; q=0.01")
        .set("X-Requested-With", "XMLHttpRequest")
        .set("Origin", "https://utalk.unipus.cn")
        .set("Referer", &format!("https://utalk.unipus.cn/page/showCourse.html?tutorialId={tutorial_id}&classId={class_id}&curriculaId={curricula_id}"))
        .set("User-Agent", ua)
        .send_string(&body);
    let text = match resp {
        Ok(r) => r.into_string().map_err(|e| e.to_string())?,
        Err(ureq::Error::Status(code, r)) => {
            let t = r.into_string().unwrap_or_default();
            return Err(format!("Utalk 课程信息接口 HTTP {code}: {}", t.chars().take(100).collect::<String>()));
        }
        Err(e) => return Err(format!("Utalk 课程信息接口请求失败: {e}")),
    };
    let v: Value = serde_json::from_str(&text).map_err(|_| format!("Utalk 课程信息接口返回异常: {}", text.chars().take(100).collect::<String>()))?;
    let code = v.get("code").and_then(|c| c.as_i64()).unwrap_or(-1);
    if code != 0 {
        let msg = v.get("msg").and_then(|m| m.as_str()).unwrap_or("");
        if code == 11101 || msg.contains("未登录") {
            return Err("Utalk 登录会话已过期（用户未登录）。请点顶部『打开内置浏览器』在窗口里重新登录，再点『抓取登录态』后重试".into());
        }
        return Err(format!("读取 Utalk 课程信息失败（code={code} {msg}）"));
    }
    let rs = v.get("rs").cloned().unwrap_or(Value::Null);
    // 实际结构：rs.tutorialContent.realTutorialId / tutorialName（页面里 courseId = s.realTutorialId）
    let tc = rs.get("tutorialContent").unwrap_or(&rs);
    let cid = tc.get("realTutorialId").or_else(|| rs.get("realTutorialId")).and_then(|s| s.as_str()).unwrap_or("").to_string();
    let name = tc.get("tutorialName").or_else(|| rs.get("tutorialName")).and_then(|s| s.as_str()).unwrap_or("").to_string();
    if cid.is_empty() {
        return Err(format!("Utalk 没给出该课程的 courseId（realTutorialId 为空）。tutorialId={tutorial_id} classId={class_id}"));
    }
    Ok((cid, name))
}

/// (Cookie 头, X-CSRFTOKEN, X-ANNOTATOR-AUTH-TOKEN)
/// 注意：ucontent 的课程类接口（course_catalog / group / content / submit）只认 X-ANNOTATOR-AUTH-TOKEN
/// （SPA 里的 localStorage.jwtToke，本地自签 HS256；我们存成 cookies.json 顶层的 jwtToke）。
/// 少这个头，后端会直接回 `{code:6, 'No token.'}`——跟 cookie 是否过期无关。
fn header(env: &Path) -> (String, String, String) {
    let ck = super::store::cookies(env);
    let csrf = ck.pointer("/ucontent.unipus.cn/csrftoken").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let jwt = ck.get("jwtToke").and_then(|v| v.as_str()).unwrap_or("").to_string();
    (super::store::cookie_header(&ck), csrf, jwt)
}

pub fn normalize(v: &Value) -> Vec<Value> {
    let toc = v.pointer("/rt/toc").or_else(|| v.get("toc")).and_then(|t| t.as_array()).cloned().unwrap_or_default();
    toc.iter().map(|u| {
        let nodes = u.get("children").and_then(|c| c.as_array()).cloned().unwrap_or_default();
        json!({
            "id": u.get("id").cloned().unwrap_or(Value::Null),
            "name": u.get("name").or_else(|| u.get("caption")).cloned().unwrap_or(Value::Null),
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

/// 抓课程目录并写回环境 catalog.json（{courseId, classId, name, units}）
pub fn fetch(env: &Path, cid: &str, class_id: &str) -> Result<(Vec<Value>, String), String> {
    let (cookie, csrf, jwt) = header(env);
    let url = format!("{HOST}/course/api/course_catalog/{cid}/default/");
    let resp = ureq::get(&url)
        .timeout(Duration::from_secs(30))
        .set("Cookie", &cookie)
        .set("X-CSRFTOKEN", &csrf)
        .set("X-ANNOTATOR-AUTH-TOKEN", &jwt)
        .set("Content-type", "application/json")
        .set("Accept", "application/json, text/plain, */*")
        .set("uni-client-ver", "12040")
        .set("Origin", HOST)
        .set("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/131.0.0.0 Safari/537.36")
        .set("Referer", &format!("{HOST}/_utalk_default/pc.html?cid={class_id}"))
        .call();
    let body = match resp {
        Ok(r) => r.into_string().map_err(|e| e.to_string())?,
        Err(ureq::Error::Status(code, r)) => {
            let t = r.into_string().unwrap_or_default();
            return Err(format!("目录接口 HTTP {code}: {}", t.chars().take(120).collect::<String>()));
        }
        Err(e) => return Err(format!("目录接口请求失败: {e}")),
    };
    // 未登录时后端会回一段非 JSON 的 {code:6,'No token.'}，先拦掉再解析
    if body.contains("No token") || body.contains("'code': 6") || body.contains("\"code\": 6") || body.contains("\"code\":6") {
        if jwt.is_empty() {
            return Err("当前环境的 cookies.json 缺 jwtToke（登录授权头）。请打开内置浏览器登录后点『已登录，抓取登录态』，再切换课程".into());
        }
        return Err("登录已过期或没有该课程权限（No token）。请点右上角『登录 / 重登』重新登录后再切换课程".into());
    }
    let v: Value = serde_json::from_str(&body).map_err(|_| {
        let head: String = body.chars().take(120).collect();
        if body.to_lowercase().contains("token") {
            format!("登录已过期或没有该课程权限。请点右上角『登录 / 重登』重新登录后再切换课程（{head}）")
        } else {
            format!("目录不是 JSON: {head}")
        }
    })?;
    if v.get("code").and_then(|c| c.as_i64()).unwrap_or(0) != 0 {
        let msg = v.get("message").and_then(|m| m.as_str()).unwrap_or("");
        if msg.contains("token") || msg.contains("权限") {
            return Err(format!("登录已过期或没有该课程权限（{msg}）。请点右上角『登录 / 重登』重新登录后再切换课程"));
        }
        return Err(format!("目录返回 code={} {}", v.get("code").map(|c| c.to_string()).unwrap_or_default(), msg));
    }
    let name = v.pointer("/rt/tutorialName").and_then(|s| s.as_str()).unwrap_or("").to_string();
    let units = normalize(&v);
    let out = json!({ "courseId": cid, "classId": class_id, "name": name, "fetchedAt": super::store::now(), "units": units });
    let _ = fs::write(env.join("catalog.json"), serde_json::to_string_pretty(&out).unwrap_or_default());
    Ok((units, name))
}

/// 读环境目录；兼容旧格式（裸数组）与 autorun 写出的 {courseId,units}
pub fn units(env: &Path, root: &Path) -> Vec<Value> {
    let read = |p: std::path::PathBuf| fs::read_to_string(p).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok());
    let v = read(env.join("catalog.json")).or_else(|| read(root.join("catalog.json")));
    match v {
        Some(Value::Array(a)) => a,
        Some(o) => o.get("units").and_then(|u| u.as_array()).cloned()
            .unwrap_or_else(|| if o.pointer("/rt/toc").is_some() { normalize(&o) } else { Vec::new() }),
        None => Vec::new(),
    }
}

pub fn ensure(env: &Path, root: &Path) -> Vec<Value> {
    let (cid, class_id) = course_of(env);
    let mut u = units(env, root);
    let stale = {
        let v: Value = fs::read_to_string(env.join("catalog.json")).ok()
            .and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(Value::Null);
        v.get("courseId").and_then(|c| c.as_str()).map(|c| c != cid).unwrap_or(u.is_empty())
    };
    if stale && !super::store::cookies(env).get("jwtToke").is_none() {
        if let Ok((fresh, _)) = fetch(env, &cid, &class_id) { u = fresh; }
    }
    u
}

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

/// 这个环境用的平台：utalk（老版）/ utalk2（新版 v2）/ uc（U校园，单独一套脚本）。存在 config.json 的 plat 字段
pub fn plat_of(env: &Path) -> String {
    config(env).get("plat").and_then(|v| v.as_str()).unwrap_or("").to_string()
}

pub fn set_plat(env: &Path, plat: &str) -> std::io::Result<()> {
    let mut c = config(env);
    if let Some(o) = c.as_object_mut() { o.insert("plat".into(), json!(plat)); }
    fs::create_dir_all(env)?;
    fs::write(env.join("config.json"), serde_json::to_string_pretty(&c).unwrap_or_default())
}

/// 链接是不是 Utalk v2（新版）：v2 站点是 utalk.unipus.cn/v2/pc，播放器是 ucontent.unipus.cn/_utalk2_default/pc.html
pub fn is_v2_url(u: &str) -> bool {
    u.contains("_utalk2_default") || u.contains("/v2/pc") || u.contains("utalk2_strategy")
}

/// Utalk v2 课程链接里的 assignmentId：
///   …/v2/pc/tm/s/classCourse/taskView/30060673/2
///   …/v2/pc/tm/s/classCourse/course-detail/course-v1:Unipus+xxx+2020_09/30060673/2
pub fn assignment_id(u: &str) -> String {
    let a = query_num(u, "assignmentId=");
    if !a.is_empty() { return a; }
    for key in ["/taskView/", "/course-detail/"] {
        if let Some(i) = u.find(key) {
            let rest = &u[i + key.len()..];
            for seg in rest.split(|c: char| c == '/' || c == '?' || c == '#' || c == ' ') {
                if !seg.is_empty() && seg.chars().all(|c| c.is_ascii_digit()) { return seg.to_string(); }
            }
        }
    }
    String::new()
}

/// Utalk v2（jgy 教管域）接口：userToken + roleId 两个头
fn jgy_call(token: &str, role: &str, url: &str, body: Option<&str>) -> Result<Value, String> {
    let ua = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";
    let mut r = if body.is_some() {
        ureq::post(url).timeout(Duration::from_secs(20)).set("Content-type", "application/json;charset=utf8")
    } else {
        ureq::get(url).timeout(Duration::from_secs(20))
    }
    .set("user-token", token)
    .set("role-id", role)
    .set("app-id", "6")
    .set("uni-ticket", "null")
    .set("check-session", "true")
    .set("Origin", "https://utalk.unipus.cn")
    .set("Referer", "https://utalk.unipus.cn/")
    .set("User-Agent", ua);
    let resp = match body {
        Some(b) => r.send_string(b),
        None => r.call(),
    };
    let text = match resp {
        Ok(x) => x.into_string().map_err(|e| e.to_string())?,
        Err(ureq::Error::Status(code, x)) => {
            let t = x.into_string().unwrap_or_default();
            return Err(format!("jgy 接口 HTTP {code}: {}", t.chars().take(120).collect::<String>()));
        }
        Err(e) => return Err(format!("jgy 接口请求失败: {e}")),
    };
    serde_json::from_str(&text).map_err(|_| format!("jgy 接口返回异常: {}", text.chars().take(120).collect::<String>()))
}

/// Utalk v2：拿 cookies.json 里 utalk.unipus.cn 的 ticket 换 userToken（24 小时有效）
fn v2_account_login(ck: &Value) -> Result<Value, String> {
    let ticket = ck.pointer("/utalk.unipus.cn/ticket").and_then(|v| v.as_str()).unwrap_or("").to_string();
    if ticket.is_empty() {
        return Err("cookies.json 里没有 Utalk v2 的登录会话（ticket）。请点『打开内置浏览器』→ 在 Utalk v2 页面登录 → 回主界面点『抓取登录态』，然后再粘贴链接".into());
    }
    let cookie = super::store::cookie_header(ck);
    let resp = ureq::post("https://utalk.unipus.cn/apiv2/app/account/login")
        .timeout(Duration::from_secs(20))
        .set("Content-Type", "application/json;charset=utf8")
        .set("uni-ticket", &ticket)
        .set("uni-service", "https://utalk.unipus.cn/v2/pc")
        .set("Cookie", &cookie)
        .set("Origin", "https://utalk.unipus.cn")
        .set("Referer", "https://utalk.unipus.cn/v2/pc/login")
        .set("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/131.0.0.0 Safari/537.36")
        .send_string("{}");
    let text = match resp {
        Ok(r) => r.into_string().map_err(|e| e.to_string())?,
        Err(ureq::Error::Status(code, r)) => {
            let t = r.into_string().unwrap_or_default();
            return Err(format!("Utalk v2 登录接口 HTTP {code}: {}", t.chars().take(120).collect::<String>()));
        }
        Err(e) => return Err(format!("Utalk v2 登录接口请求失败: {e}")),
    };
    let v: Value = serde_json::from_str(&text).map_err(|_| format!("Utalk v2 登录接口返回异常: {}", text.chars().take(120).collect::<String>()))?;
    let code = v.get("code").and_then(|c| c.as_i64()).unwrap_or(-1);
    if code != 0 {
        let msg = v.get("msg").and_then(|m| m.as_str()).unwrap_or("");
        if code == 11001 || msg.contains("登录") {
            return Err("Utalk v2 的登录会话已过期（ticket 失效）。请点『打开内置浏览器』在 Utalk v2 里重新登录，再点『抓取登录态』后重试".into());
        }
        return Err(format!("Utalk v2 登录失败（code={code} {msg}）"));
    }
    let rs = v.get("rs").cloned().unwrap_or(Value::Null);
    if rs.get("userToken").and_then(|t| t.as_str()).map(|s| s.is_empty()).unwrap_or(true) {
        return Err("Utalk v2 登录接口没返回 userToken（账号可能未绑定学校）".into());
    }
    Ok(rs)
}

fn v2_role_id(token: &str) -> String {
    if let Ok(v) = jgy_call(token, "null", "https://jgy.unipus.cn/tm/common/getRoleAndMenuList", None) {
        if let Some(r) = v.pointer("/value/roleList/0/id") {
            return r.as_str().map(|s| s.to_string()).unwrap_or_else(|| r.to_string());
        }
    }
    String::new()
}

/// Utalk v2 课程页链接 → (courseId=instanceId, 课程名)。
/// 链路：ticket → account/login 换 userToken → getRoleAndMenuList 取学生角色 → getCourseDetailByStudent 拿 resource.id
///       → resource/student/enroll 换出 ucontent 用的 instanceId（形如 course-v1:6aa56b5c2001e99+xyqjky2020+2020_09）。
pub fn resolve_v2(env: &Path, assignment: &str) -> Result<(String, String), String> {
    let ck = super::store::cookies(env);
    // 先用 ticket 换新的 userToken（24 h）；ticket 失效（浏览器关掉后常见）就用上次抓取登录态存下的 v2UserToken
    let stored_tok = ck.get("v2UserToken").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let stored_role = ck.get("v2RoleId").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let mut token = String::new();
    match v2_account_login(&ck) {
        Ok(rs) => { token = rs.get("userToken").and_then(|v| v.as_str()).unwrap_or("").to_string(); }
        Err(e) => { if stored_tok.is_empty() { return Err(e); } }
    }
    if token.is_empty() { token = stored_tok; }
    if token.is_empty() {
        return Err("Utalk v2 登录态缺失（没有 ticket，也没有存下的 v2UserToken）：请打开内置浏览器登录 v2 后点『抓取登录态』".into());
    }
    let mut role = v2_role_id(&token);
    if role.is_empty() { role = stored_role; }
    if role.is_empty() {
        return Err("拿不到 Utalk v2 的学生角色（getRoleAndMenuList 没给出 roleList）。请重新登录后再试".into());
    }
    let detail = jgy_call(&token, &role, &format!("https://jgy.unipus.cn/tm/course/getCourseDetailByStudent?assignmentId={assignment}"), None)?;
    let dcode = detail.get("code").and_then(|c| c.as_i64()).unwrap_or(-1);
    if dcode != 1 {
        let msg = detail.get("msg").and_then(|m| m.as_str()).unwrap_or("");
        if dcode == 2006 || msg.contains("角色") || msg.contains("登录") {
            return Err(format!("Utalk v2 课程详情被拒（code={dcode} {msg}）：登录态可能已过期，请重新登录 v2 并点『抓取登录态』"));
        }
        return Err(format!("读取 Utalk v2 课程详情失败（code={dcode} {msg}）"));
    }
    let res_id = detail.pointer("/value/resource/id").and_then(|s| s.as_str()).unwrap_or("").to_string();
    let mut name = detail.pointer("/value/resource/name").and_then(|s| s.as_str()).unwrap_or("").to_string();
    if name.is_empty() { name = detail.pointer("/value/assignmentDetail/name").and_then(|s| s.as_str()).unwrap_or("").to_string(); }
    if res_id.is_empty() { return Err(format!("Utalk v2 课程详情里没有 resource.id（assignmentId={assignment}）")); }
    let body = json!({ "courseId": assignment.parse::<i64>().unwrap_or(0), "courseResourceId": res_id, "type": 2 }).to_string();
    let enr = jgy_call(&token, &role, "https://jgy.unipus.cn/tm/resource/student/enroll", Some(&body))?;
    let ecode = enr.get("code").and_then(|c| c.as_i64()).unwrap_or(-1);
    if ecode != 1 {
        let msg = enr.get("msg").and_then(|m| m.as_str()).unwrap_or("");
        return Err(format!("Utalk v2 选课接口失败（code={ecode} {msg}）"));
    }
    let inst = enr.pointer("/value/instanceId").and_then(|s| s.as_str()).unwrap_or("").to_string();
    if inst.is_empty() { return Err("Utalk v2 选课接口没返回 instanceId".into()); }
    Ok((inst, name))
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

fn v2_group_node(g: &Value) -> Value {
    json!({
        "id": g.get("url").cloned().unwrap_or(Value::Null),
        "name": g.get("name").cloned().unwrap_or(Value::Null),
        "tab": g.get("tab_type").cloned().unwrap_or(Value::Null),
        "base": g.get("base").cloned().unwrap_or(Value::Null),
    })
}

/// Utalk v2 的课程对象（/course/api/course/<cid>/default/?with_strategy=1 返回的 course）→ 与 v1 相同的 catalog 结构。
/// v2 的树是 unit(url) → children(node url) → children(group url)，但有的"Step 5 Practice"是 role=node 的容器节点，
/// 里面才是真正可提交的 group（u1g71 → u1g159 / u1g73）—— 这里把容器展开成它下面的 group。
pub fn normalize_v2(course: &Value) -> Vec<Value> {
    let units = course.get("units").and_then(|u| u.as_array()).cloned().unwrap_or_default();
    units.iter().map(|u| {
        let nodes = u.get("children").and_then(|c| c.as_array()).cloned().unwrap_or_default();
        json!({
            "id": u.get("url").or_else(|| u.get("id")).cloned().unwrap_or(Value::Null),
            "name": u.get("name").cloned().unwrap_or(Value::Null),
            "nodes": nodes.iter().map(|n| {
                let mut groups: Vec<Value> = Vec::new();
                for g in n.get("children").and_then(|c| c.as_array()).cloned().unwrap_or_default() {
                    let kids = g.get("children").and_then(|c| c.as_array()).cloned().unwrap_or_default();
                    if kids.is_empty() { groups.push(v2_group_node(&g)); }
                    else { for s in &kids { groups.push(v2_group_node(s)); } }
                }
                json!({
                    "name": n.get("name").cloned().unwrap_or(Value::Null),
                    "id": n.get("url").or_else(|| n.get("id")).cloned().unwrap_or(Value::Null),
                    "groups": groups
                })
            }).collect::<Vec<_>>()
        })
    }).collect()
}

/// 抓 Utalk v2（新版）课程目录：`/course/api/course/<cid>/default/?with_strategy=1`（老接口 course_catalog 对 v2 课程返回「未找到发布课程」）
pub fn fetch_v2(env: &Path, cid: &str, class_id: &str) -> Result<(Vec<Value>, String), String> {
    let (cookie, _csrf, jwt) = header(env);
    let url = format!("{HOST}/course/api/course/{cid}/default/?with_strategy=1");
    let resp = ureq::get(&url)
        .timeout(Duration::from_secs(30))
        .set("Cookie", &cookie)
        .set("X-ANNOTATOR-AUTH-TOKEN", &jwt)
        .set("Content-type", "application/json")
        .set("Accept", "application/json, text/plain, */*")
        .set("uni-client-ver", "12040")
        .set("appid", "6")
        .set("Origin", HOST)
        .set("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/131.0.0.0 Safari/537.36")
        .set("Referer", &format!("{HOST}/_utalk2_default/pc.html?cid=&utalk2_strategy=1&appid=6"))
        .call();
    let body = match resp {
        Ok(r) => r.into_string().map_err(|e| e.to_string())?,
        Err(ureq::Error::Status(code, r)) => {
            let t = r.into_string().unwrap_or_default();
            return Err(format!("v2 目录接口 HTTP {code}: {}", t.chars().take(120).collect::<String>()));
        }
        Err(e) => return Err(format!("v2 目录接口请求失败: {e}")),
    };
    if body.contains("No token") || body.contains("\"code\":6") || body.contains("\"code\": 6") {
        if jwt.is_empty() {
            return Err("当前环境的 cookies.json 缺 jwtToke（登录授权头）。请打开内置浏览器登录后点『抓取登录态』，再切换课程".into());
        }
        return Err("登录已过期或没有该课程权限（No token）。请重新登录 v2 后点『抓取登录态』再切换课程".into());
    }
    let v: Value = serde_json::from_str(&body).map_err(|_| format!("v2 目录不是 JSON: {}", body.chars().take(120).collect::<String>()))?;
    if v.get("code").and_then(|c| c.as_i64()).unwrap_or(0) != 0 {
        let msg = v.get("msg").and_then(|m| m.as_str()).unwrap_or("");
        return Err(format!("v2 目录返回 code={} {}", v.get("code").map(|c| c.to_string()).unwrap_or_default(), msg));
    }
    let course = match v.get("course") {
        Some(Value::String(s)) => serde_json::from_str::<Value>(s).map_err(|_| "v2 目录的 course 不是 JSON".to_string())?,
        Some(o @ Value::Object(_)) => o.clone(),
        _ => return Err("v2 目录接口没有返回 course".into()),
    };
    let name = course.get("name").and_then(|s| s.as_str()).unwrap_or("").to_string();
    let units = normalize_v2(&course);
    let out = json!({ "courseId": cid, "classId": class_id, "plat": "utalk2", "name": name, "fetchedAt": super::store::now(), "units": units });
    let _ = fs::write(env.join("catalog.json"), serde_json::to_string_pretty(&out).unwrap_or_default());
    Ok((units, name))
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
/// 只读环境自己的 catalog.json：根目录那份是打包残留的演示目录（四级口语 55 组），
/// 回退到它会让新账号一打开就看到一份不属于自己的课时表。
pub fn units(env: &Path, _root: &Path) -> Vec<Value> {
    let read = |p: std::path::PathBuf| fs::read_to_string(p).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok());
    let v = read(env.join("catalog.json"));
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
    let v: Value = fs::read_to_string(env.join("catalog.json")).ok()
        .and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(Value::Null);
    let stale = v.get("courseId").and_then(|c| c.as_str()).map(|c| c != cid).unwrap_or(u.is_empty());
    if stale && !super::store::cookies(env).get("jwtToke").is_none() {
        let v2 = plat_of(env) == "utalk2" || v.get("plat").and_then(|p| p.as_str()) == Some("utalk2");
        let r = if v2 { fetch_v2(env, &cid, &class_id) } else { fetch(env, &cid, &class_id) };
        if let Ok((fresh, _)) = r { u = fresh; }
    }
    u
}

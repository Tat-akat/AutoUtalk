// 运行器：每个环境一个独立进程（互不干扰，可多账号并行），输出实时进内存环形缓冲。
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Default, Clone)]
pub struct RunState {
    pub active: bool,
    pub lines: Vec<String>,
    pub started: i64,
    pub target: String,
    pub pid: u32,
    pub ok: Option<bool>,
}

pub type Runs = Arc<Mutex<HashMap<String, RunState>>>;

pub fn new_runs() -> Runs { Arc::new(Mutex::new(HashMap::new())) }

fn node_bin(root: &Path) -> String {
    if let Ok(p) = std::env::var("UTALK_NODE") {
        if !p.is_empty() { return p; }
    }
    let bundled = root.join("runtime").join("node.exe");
    if bundled.exists() { return bundled.to_string_lossy().to_string(); }
    "node".to_string()
}

fn push_line(runs: &Runs, env: &str, line: String) {
    if let Ok(mut m) = runs.lock() {
        let st = m.entry(env.to_string()).or_default();
        st.lines.push(line);
        let len = st.lines.len();
        if len > 600 { st.lines.drain(0..len - 600); }
    }
}

pub fn spawn(root: PathBuf, env: String, args: Vec<String>, runs: Runs) -> Result<(), String> {
    {
        let mut m = runs.lock().map_err(|e| e.to_string())?;
        let st = m.entry(env.clone()).or_default();
        if st.active { return Err("该环境已在运行".into()); }
        st.active = true;
        st.lines.clear();
        st.started = super::store::now();
        st.target = args.join(" ");
        st.ok = None;
    }
    let dir = super::store::dir_of(&root, &env);
    let script = root.join("autorun.mjs");
    if !script.exists() { return Err(format!("找不到 {}", script.display())); }

    let mut cmd = Command::new(node_bin(&root));
    let (cid, class_id) = super::course::course_of(&dir);
    cmd.arg(&script)
        .args(&args)
        .env("UTALK_HOME", &dir)
        .env("UTALK_COURSE_ID", cid)
        .env("UTALK_CLASS_ID", class_id)
        .current_dir(&root)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let mut child = cmd.spawn().map_err(|e| format!("启动 node 失败: {e}"))?;
    let pid = child.id();
    if let Ok(mut m) = runs.lock() { if let Some(st) = m.get_mut(&env) { st.pid = pid; } }

    let out = child.stdout.take();
    let err = child.stderr.take();
    let r1 = runs.clone();
    let e1 = env.clone();
    if let Some(o) = out {
        thread::spawn(move || {
            for line in BufReader::new(o).lines().map_while(Result::ok) {
                push_line(&r1, &e1, line);
            }
        });
    }
    let r2 = runs.clone();
    let e2 = env.clone();
    if let Some(e) = err {
        thread::spawn(move || {
            for line in BufReader::new(e).lines().map_while(Result::ok) {
                push_line(&r2, &e2, line);
            }
        });
    }

    thread::spawn(move || {
        let code = child.wait().map(|s| s.code().unwrap_or(-1)).unwrap_or(-1);
        super::store::import_report(&dir);
        push_line(&runs, &env, format!("[exit {code}]"));
        if let Ok(mut m) = runs.lock() {
            if let Some(st) = m.get_mut(&env) {
                st.active = false;
                st.pid = 0;
                st.ok = Some(code == 0);
            }
        }
    });
    Ok(())
}

pub fn stop(env: &str, runs: &Runs) -> Result<(), String> {
    let pid = {
        let m = runs.lock().map_err(|e| e.to_string())?;
        m.get(env).map(|s| s.pid).unwrap_or(0)
    };
    if pid == 0 { return Err("没有在跑".into()); }
    #[cfg(windows)]
    {
        let _ = Command::new("taskkill").args(["/PID", &pid.to_string(), "/T", "/F"]).output();
    }
    #[cfg(not(windows))]
    {
        let _ = Command::new("kill").args(["-9", &pid.to_string()]).output();
    }
    Ok(())
}

pub fn snapshot(runs: &Runs, env: &str, since: usize) -> Value {
    let m = runs.lock().ok();
    let st = m.as_ref().and_then(|m| m.get(env)).cloned().unwrap_or_default();
    let lines: Vec<String> = st.lines.iter().skip(since).cloned().collect();
    json!({
        "active": st.active, "pid": st.pid, "started": st.started,
        "target": st.target, "ok": st.ok, "total": st.lines.len(), "lines": lines
    })
}

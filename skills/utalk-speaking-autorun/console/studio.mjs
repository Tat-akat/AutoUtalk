// Utalk Studio（Node 便携版）：一个进程管多个环境（账号），内嵌页面做登录/选任务/看状态/看历史。
// 用法: node utalk/console/studio.mjs [--port 8790] [--no-open]
// 与 Rust 版 utalk-studio 行为一致，只是不依赖编译，任何装了 Node 的机器都能跑。
import { createServer } from 'node:http';
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync, appendFileSync, rmSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { ROOT, SEED } from '../src/paths.mjs';

const PAGE = readFileSync(new URL('./studio.html', import.meta.url), 'utf8');
const args = {};
for (let i = 2; i < process.argv.length; i++) {
  const a = process.argv[i];
  if (a.startsWith('--')) args[a.slice(2)] = process.argv[i + 1] && !process.argv[i + 1].startsWith('--') ? process.argv[++i] : true;
}
const PORT = Number(args.port || 8790);
const ENVS = join(ROOT, 'envs');
mkdirSync(ENVS, { recursive: true });

const slug = (s) => {
  if (/[^\x00-\x7f]/.test(s)) {
    let h = 0x811c9dc5;
    for (const b of Buffer.from(s, 'utf8')) { h ^= b; h = Math.imul(h, 0x01000193) >>> 0; }
    return 'env_' + h.toString(16).padStart(8, '0');
  }
  return String(s).toLowerCase().replace(/[^a-z0-9]+/g, '_').replace(/^_|_$/g, '') || 'env';
};
const now = () => Math.floor(Date.now() / 1000);
const jread = (p, d) => { try { return JSON.parse(readFileSync(p, 'utf8')); } catch { return d; } };

const runs = new Map(); // env -> {proc, lines:[], since, started}

function envDir(id) { return join(ENVS, slug(id)); }
// 新环境先放一份种子：随包的选择题答案（config/mcq_answers.json）与主目录的目录缓存
function seedEnv(dir) {
  for (const [src, name] of [[join(SEED, 'mcq_answers.json'), 'mcq_answers.json'], [join(ROOT, 'catalog.json'), 'catalog.json']]) {
    if (existsSync(src) && !existsSync(join(dir, name))) writeFileSync(join(dir, name), readFileSync(src));
  }
}
function envList() {
  return readdirSync(ENVS, { withFileTypes: true }).filter((d) => d.isDirectory()).map((d) => {
    const dir = join(ENVS, d.name);
    const cfg = jread(join(dir, 'config.json'), {});
    const ck = jread(join(dir, 'cookies.json'), {});
    const exp = Number(ck['.unipus.cn']?.SSOExpireTime || 0);
    return {
      id: d.name, name: cfg.name || d.name,
      logged: !!ck.jwtToke, expire: exp, expired: exp > 0 && exp < now() + 3600,
      history: history(dir).length,
    };
  }).sort((a, b) => a.id.localeCompare(b.id));
}
function history(dir) {
  if (!existsSync(join(dir, 'history.jsonl'))) return [];
  return readFileSync(join(dir, 'history.jsonl'), 'utf8').split('\n').filter(Boolean).map((l) => { try { return JSON.parse(l); } catch { return null; } }).filter(Boolean);
}
function importReport(dir) {
  const p = join(dir, 'run_report.json');
  if (!existsSync(p)) return;
  const r = jread(p, null); if (!r) return;
  const rows = (r.report || []).map((x) => ({ t: now(), gid: x.gid, status: x.status || (x.passed ? 'passed' : 'failed'), score: x.score_avg ?? x.score ?? null }));
  if (rows.length) appendFileSync(join(dir, 'history.jsonl'), rows.map((x) => JSON.stringify(x)).join('\n') + '\n');
  try { rmSync(p); } catch {}
}

function startRun(env, argv) {
  const dir = envDir(env);
  const st = runs.get(env) || { lines: [] };
  if (st.proc) return { ok: false, error: '该环境已在运行' };
  const ckf = join(dir, 'cookies.json');
  if (!existsSync(ckf)) return { ok: false, error: '这个环境还没有登录（找不到 cookies.json）。步骤：① 点「打开内置浏览器」在里面登录 Utalk；② 回主界面点「已登录，抓取登录态」，顶栏变绿「已登录 · uid …」；③ 再点「跑选中」。每个账号环境要各登录一次。' };
  st.lines = []; st.started = now();
  const p = spawn(process.execPath, [join(ROOT, 'src', 'autorun.mjs'), ...argv], {
    env: { ...process.env, UTALK_HOME: dir }, cwd: ROOT, windowsHide: true,
  });
  const push = (b) => { for (const l of String(b).split('\n')) if (l.trim()) { st.lines.push(l); if (st.lines.length > 800) st.lines.shift(); } };
  p.stdout.on('data', push); p.stderr.on('data', push);
  p.on('exit', (code) => { importReport(dir); st.lines.push(`[exit ${code}]`); st.proc = null; st.code = code; });
  st.proc = p; runs.set(env, st);
  return { ok: true };
}

function normalizeCatalog(d) {
  if (Array.isArray(d)) return d;
  const toc = d?.rt?.toc || d?.toc;
  if (!Array.isArray(toc)) return [];
  return toc.map((u) => ({
    id: u.id, name: u.name,
    nodes: (u.children || []).map((n) => ({
      name: n.name, id: n.id || n.url,
      groups: (n.children || []).map((g) => ({ id: g.id || g.url, name: g.name, tab: g.tab_type, base: g.base })),
    })),
  }));
}
function groups(env) {
  const dir = envDir(env);
  const units = normalizeCatalog(jread(join(dir, 'catalog.json'), null) || jread(join(ROOT, 'catalog.json'), []));
  const done = new Map(history(dir).map((r) => [r.gid, r.score]));
  return (units || []).map((u) => ({
    id: u.id, caption: u.name || u.caption,
    nodes: (u.nodes || []).map((n) => ({
      name: n.name, url: n.id || n.url,
      groups: (n.groups || []).map((g) => ({ gid: g.id || g.url, name: g.name, tab: g.tab, done: done.has(g.id || g.url), score: done.get(g.id || g.url) ?? null })),
    })),
  }));
}


function send(res, code, body, type = 'application/json; charset=utf-8') {
  res.writeHead(code, { 'Content-Type': type, 'Cache-Control': 'no-store', 'Access-Control-Allow-Origin': '*', 'Access-Control-Allow-Private-Network': 'true' });
  res.end(body);
}

const server = createServer(async (req, res) => {
try {
  const u = new URL(req.url, 'http://127.0.0.1');
  const p = u.pathname;
  const readBody = () => new Promise((r) => { let b = ''; req.on('data', (c) => (b += c)); req.on('end', () => { try { r(JSON.parse(b || '{}')); } catch { r({}); } }); });

  if (req.method === 'OPTIONS') { res.writeHead(204, { 'Access-Control-Allow-Origin': '*', 'Access-Control-Allow-Headers': '*', 'Access-Control-Allow-Methods': 'GET, POST, OPTIONS' }); return res.end(); }
  if (p === '/' ) return send(res, 200, PAGE, 'text/html; charset=utf-8');
  if (p === '/api/health') return send(res, 200, JSON.stringify({ ok: true, name: 'utalk-studio-node', root: ROOT }));

  if (p === '/api/envs') return send(res, 200, JSON.stringify({ ok: true, envs: envList(), root: ROOT }));

  if (p === '/api/ai' && req.method === 'GET') {
    const env = u.searchParams.get('env') || '';
    const dir = env ? envDir(env) : ROOT;
    const g = jread(join(ROOT, 'ai.json'), {});
    const own = jread(join(dir, 'ai.json'), {});
    const cfg = { ...g, ...own };
    const key = String(cfg.key || '');
    return send(res, 200, JSON.stringify({
      ok: true, base: cfg.base || null, model: cfg.model || null, header: cfg.header || null,
      hasKey: !!key, keyMask: key.length > 8 ? key.slice(0, 4) + '…' + key.slice(-4) : '',
    }));
  }
  if (p === '/api/ai' && req.method === 'POST') {
    const b = await readBody();
    const env = b.env || '';
    if (!env) return send(res, 400, JSON.stringify({ ok: false, error: '缺少 env' }));
    const dir = envDir(env);
    if (!existsSync(dir)) return send(res, 400, JSON.stringify({ ok: false, error: '环境不存在' }));
    const cur = jread(join(dir, 'ai.json'), {});
    for (const k of ['base', 'key', 'model', 'header']) if (b[k] && String(b[k]).trim()) cur[k] = String(b[k]).trim();
    writeFileSync(join(dir, 'ai.json'), JSON.stringify(cur, null, 2));
    return send(res, 200, JSON.stringify({ ok: true }));
  }

  if (p === '/api/envs/create' && req.method === 'POST') {
    const { name = '账号' } = await readBody();
    const dir = join(ENVS, slug(name));
    mkdirSync(join(dir, 'results'), { recursive: true });
    writeFileSync(join(dir, 'config.json'), JSON.stringify({ name, created: now() }, null, 2));
    seedEnv(dir);
    return send(res, 200, JSON.stringify({ ok: true, id: slug(name) }));
  }

  if (p === '/api/login' && req.method === 'POST') {
    const { env } = await readBody();
    const dir = envDir(env);
    if (!existsSync(dir)) return send(res, 400, JSON.stringify({ ok: false, error: '环境不存在' }));
    if (!runs.has(env)) runs.set(env, { lines: [] });
    const st = runs.get(env);
    if (st.loginBusy) return send(res, 200, JSON.stringify({ ok: true, busy: true, msg: '浏览器已打开，请在窗口里登录' }));
    st.loginBusy = true;
    const p2 = spawn(process.execPath, [join(ROOT, 'src', 'login.mjs'), '--out', join(dir, 'cookies.json'), '--profile', join(dir, '.browser'), '--wait', '300'], { cwd: ROOT, windowsHide: true });
    st.loginProc = p2;
    p2.on('error', (e) => { st.loginBusy = false; st.lines.push('启动登录失败：' + e.message); });
    p2.stdout.on('data', (b) => st.lines.push(String(b).trim()));
    p2.on('exit', () => { st.loginBusy = false; });
    return send(res, 200, JSON.stringify({ ok: true, busy: true, msg: '已打开浏览器，登录后自动完成' }));
  }

  if (p === '/api/login/status') {
    const env = u.searchParams.get('env') || '';
    const ck = jread(join(envDir(env), 'cookies.json'), {});
    const exp = Number(ck['.unipus.cn']?.SSOExpireTime || 0);
    const st = runs.get(env) || {};
    return send(res, 200, JSON.stringify({ ok: true, logged: !!ck.jwtToke && exp > now(), expire: exp, busy: !!st.loginBusy }));
  }

  if (p === '/api/run' && req.method === 'POST') {
    const b = await readBody();
    const argv = [];
    if (b.groups) argv.push('--groups', String(b.groups));
    if (b.unit) argv.push('--unit', String(b.unit));
    if (b.force) argv.push('--force');
    if (b.pureOnly) argv.push('--pure-only');
    if (b.dry) argv.push('--dry');
    if (b.tts) argv.push('--tts', String(b.tts));
    const r = startRun(b.env, argv);
    return send(res, r.ok ? 200 : 400, JSON.stringify(r));
  }

  if (p === '/api/stop' && req.method === 'POST') {
    const { env } = await readBody();
    const st = runs.get(env);
    if (!st?.proc) return send(res, 400, JSON.stringify({ ok: false, error: '没有在跑' }));
    try { spawn('taskkill', ['/PID', String(st.proc.pid), '/T', '/F'], { windowsHide: true }).on('error', () => {}); } catch {}
    return send(res, 200, JSON.stringify({ ok: true }));
  }

  if (p === '/api/log') {
    const env = u.searchParams.get('env') || '';
    const since = Number(u.searchParams.get('since') || 0);
    const st = runs.get(env) || { lines: [] };
    return send(res, 200, JSON.stringify({ active: !!st.proc, total: st.lines.length, lines: st.lines.slice(since), pid: st.proc?.pid || 0 }));
  }

  if (p === '/api/groups') return send(res, 200, JSON.stringify({ ok: true, units: groups(u.searchParams.get('env') || '') }));

  if (p === '/api/history') {
    const rows = history(envDir(u.searchParams.get('env') || '')).reverse();
    return send(res, 200, JSON.stringify({ ok: true, rows }));
  }

  send(res, 404, JSON.stringify({ ok: false, error: 'not found' }));
} catch (e) { try { send(res, 500, JSON.stringify({ ok: false, error: String(e && e.message || e) })); } catch {} }
});

server.listen(PORT, '127.0.0.1', () => {
  if (!envList().length) {
    const dir = join(ENVS, 'account1');
    mkdirSync(join(dir, 'results'), { recursive: true });
    writeFileSync(join(dir, 'config.json'), JSON.stringify({ name: '账号1', created: now() }, null, 2));
    seedEnv(dir);
  }
  console.log(`Utalk Studio(Node) → http://127.0.0.1:${PORT}`);
  console.log(`数据目录: ${ENVS}`);
  if (!args['no-open']) {
    const opener = spawn('cmd', ['/C', 'start', '', `http://127.0.0.1:${PORT}`], { windowsHide: true, detached: true, stdio: 'ignore' });
    opener.on('error', () => {});   // 找不到 cmd 也不该让服务挂掉
    opener.unref();
  }
});

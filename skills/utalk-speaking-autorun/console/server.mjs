// Utalk 本地控制台：http://127.0.0.1:8787
// 浏览器里点按钮 → 后台跑 autorun.mjs（SAPI 合成 + clio 评测 + 提交），日志实时推送到页面。
// 无第三方依赖，只用 node:http + child_process。
import http from 'node:http';
import { spawn } from 'node:child_process';
import { readFileSync, writeFileSync, existsSync, mkdirSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { CID, loadCookies, makeClient } from '../src/utalk_api.mjs';
import { loadAIConfig, aiReady } from '../src/ai.mjs';
import { ROOT, DATA } from '../src/paths.mjs';

const PAGE = readFileSync(new URL('./server.html', import.meta.url), 'utf8');
const PORT = Number(process.env.PORT || process.argv[2] || 8787);
const nodeBin = process.execPath;

const ck = loadCookies();
const client = makeClient(ck, { log: () => {} });
const sleep = ms => new Promise(r => setTimeout(r, ms));

// ---------- 组目录 + 状态（内存缓存 30s）----------
let cache = { at: 0, groups: [] };
async function loadGroups(force = false) {
  if (!force && Date.now() - cache.at < 30_000 && cache.groups.length) return cache.groups;
  const catFile = join(ROOT, 'catalog.json');
  let rt;
  if (existsSync(catFile)) rt = JSON.parse(readFileSync(catFile, 'utf8')).rt;
  else {
    const r = await client.req(`/course/api/course_catalog/${CID}/default/`);
    rt = r.json && r.json.rt;
    if (!rt) throw new Error('拉目录失败（登录可能已失效，先重新抓一次登录态）：' + String(r.text || r.status).slice(0, 120));
  }
  const groups = [];
  for (const u of rt.toc) for (const n of u.children || []) for (const g of n.children || []) {
    groups.push({ gid: g.id, unit: u.id, node: n.id || n.url, tab: g.tab_type, base: g.base, name: g.name, state: null, avg: null });
  }
  // 状态：task 组看 progress/v2，纯内容组看 course_progress
  const leaves = {};
  for (const unit of [...new Set(groups.map(g => g.unit))]) {
    const r = await client.req(`/course/api/v2/course_progress/${CID}/${unit}/${ck.openId}/default/`);
    Object.assign(leaves, (r.json && r.json.rt && r.json.rt.leafs) || {});
    await sleep(120);
  }
  for (const g of groups) {
    const leaf = leaves[g.gid] && leaves[g.gid].state;
    if (g.tab === 'task') {
      const p = await client.req(`/api/mobile/user_module/${CID}/${g.gid}/progress/v2/`);
      const d = p.json && p.json.data;
      g.state = d && d.state ? d.state.state : null;
      g.avg = d && d.state ? d.state.score_avg : null;
      await sleep(80);
    } else {
      g.state = leaf && leaf.pass === 1 ? 1 : 0;
      g.avg = null;
    }
  }
  cache = { at: Date.now(), groups };
  return groups;
}

// ---------- 运行队列 ----------
const run = { child: null, target: null, lines: [], started: 0 };
const subscribers = new Set();

function push(line) {
  run.lines.push(line);
  if (run.lines.length > 800) run.lines.splice(0, run.lines.length - 800);
  for (const s of subscribers) { try { s.write(`data: ${JSON.stringify(line)}\n\n`); } catch { } }
}

function startRun(args, target, extraEnv) {
  if (run.child) throw new Error('already running');
  const home = resolve((extraEnv && extraEnv.UTALK_HOME) || DATA);   // 绝对路径：子进程的 cwd 是 ROOT
  if (!existsSync(join(home, 'cookies.json'))) throw new Error('还没登录：先在内置浏览器/浏览器里登录 Utalk，点「已登录，抓取登录态」，再跑');
  run.target = target; run.lines = []; run.started = Date.now();
  const child = spawn(nodeBin, [join(ROOT, 'src', 'autorun.mjs'), ...args], { cwd: ROOT, windowsHide: true, env: { ...process.env, ...(extraEnv || {}), UTALK_HOME: home } });
  run.child = child;
  const onData = b => String(b).split(/\r?\n/).filter(l => l.trim()).forEach(l => { push(l); console.log(l); });
  child.stdout.on('data', onData);
  child.stderr.on('data', onData);
  child.on('exit', code => {
    push(`[exit ${code}]`);
    run.child = null; run.target = null;
    cache.at = 0; // force status refresh next poll
  });
  return { ok: true, pid: child.pid };
}

// ---------- HTTP ----------
const CORS = {
  'Access-Control-Allow-Origin': '*',
  'Access-Control-Allow-Methods': 'GET,POST,OPTIONS',
  'Access-Control-Allow-Headers': 'Content-Type',
  'Access-Control-Allow-Private-Network': 'true',
};
const json = (res, code, obj) => { res.writeHead(code, { 'Content-Type': 'application/json; charset=utf-8', ...CORS }); res.end(JSON.stringify(obj)); };


const server = http.createServer(async (req, res) => {
  const url = new URL(req.url, `http://127.0.0.1:${PORT}`);
  try {
    if (req.method === 'OPTIONS') { res.writeHead(204, CORS); return res.end(); }
    if (url.pathname === '/' ) { res.writeHead(200, { 'Content-Type': 'text/html; charset=utf-8' }); return res.end(PAGE); }
    if (url.pathname === '/api/health') return json(res, 200, { ok: true, running: !!run.child, provider: process.env.TTS_PROVIDER || 'sapi' });
    if (url.pathname === '/api/groups') {
      const groups = await loadGroups();
      return json(res, 200, { groups });
    }
    if (url.pathname === '/api/run/status') return json(res, 200, { running: !!run.child, target: run.target, lines: run.lines.slice(-200) });
    if (url.pathname === '/api/ai' && req.method === 'GET') {
      const cfg = loadAIConfig();
      const key = String(cfg.key || '');
      return json(res, 200, {
        ok: true, base: cfg.base || null, model: cfg.model || null, hasKey: !!key,
        keyMask: key.length > 8 ? key.slice(0, 4) + '…' + key.slice(-4) : '', ai: aiReady(cfg),
      });
    }
    if (url.pathname === '/api/ai' && req.method === 'POST') {
      let body = '';
      for await (const c of req) body += c;
      const b = body ? JSON.parse(body) : {};
      let cur = {};
      try { cur = JSON.parse(readFileSync(join(DATA, 'ai.json'), 'utf8')); } catch {}
      for (const k of ['base', 'key', 'model', 'header']) if (b[k] && String(b[k]).trim()) cur[k] = String(b[k]).trim();
      writeFileSync(join(DATA, 'ai.json'), JSON.stringify(cur, null, 2));
      return json(res, 200, { ok: true });
    }
    if (url.pathname === '/api/events') {
      res.writeHead(200, { 'Content-Type': 'text/event-stream', 'Cache-Control': 'no-cache', Connection: 'keep-alive', ...CORS });
      res.write(': connected\n\n');
      for (const l of run.lines.slice(-100)) res.write(`data: ${JSON.stringify(l)}\n\n`);
      subscribers.add(res);
      req.on('close', () => subscribers.delete(res));
      return;
    }
    if (url.pathname === '/api/run' && req.method === 'POST') {
      let body = '';
      for await (const c of req) body += c;
      const b = body ? JSON.parse(body) : {};
      const args = [];
      let target = 'all';
      if (b.groups && b.groups.length) { args.push('--groups', b.groups.join(',')); target = b.groups.join(','); }
      else if (b.unit) { args.push('--unit', b.unit); target = b.unit; }
      if (b.force) args.push('--force');
      if (b.pureOnly) args.push('--pure-only');
      if (b.dry) args.push('--dry');
      if (b.tts) args.push('--tts', b.tts);
      // 任意课程：面板/页面会把当前课时 URL 里的 courseId(哈希) 与 cid(查询串) 带上来
      const extraEnv = {};
      const cid = b.courseId || (b.course && b.course.courseId);
      const cls = b.classId || (b.course && b.course.classId);
      if (cid && /^course-v1:/.test(String(cid))) extraEnv.UTALK_COURSE_ID = String(cid);
      if (cls && /^\d+$/.test(String(cls))) extraEnv.UTALK_CLASS_ID = String(cls);
      try { return json(res, 200, startRun(args, target, extraEnv)); }
      catch (e) { return json(res, 409, { error: e.message }); }
    }
    if (url.pathname === '/api/stop' && req.method === 'POST') {
      if (run.child) { run.child.kill(); return json(res, 200, { ok: true }); }
      return json(res, 200, { ok: false, error: 'not running' });
    }
    res.writeHead(404, CORS); res.end('not found');
  } catch (e) {
    json(res, 500, { error: e.message });
  }
});

mkdirSync(join(ROOT, 'results'), { recursive: true });
server.listen(PORT, '127.0.0.1', () => {
  console.log(`Utalk 控制台: http://127.0.0.1:${PORT}  (TTS=${process.env.TTS_PROVIDER || 'sapi'})`);
});

// 验证登录链路：起浏览器 → 等 CDP → 用浏览器级 CDP 塞假 cookie → 看应用是否能抓到并落盘
// usage: node login_test.mjs <studioPort> <logFile> [envName]
import { readFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import http from 'node:http';

const port = process.argv[2] || '8814';
const logFile = process.argv[3] || 'out.log';
const envName = process.argv[4] || 'loginTest';
const base = `http://127.0.0.1:${port}`;
const sleep = ms => new Promise(r => setTimeout(r, ms));
const req = (p, body) => new Promise((res, rej) => {
  const data = body ? JSON.stringify(body) : null;
  const r = http.request(base + p, { method: data ? 'POST' : 'GET', headers: data ? { 'Content-Type': 'application/json', 'Content-Length': Buffer.byteLength(data) } : {} },
    resp => { let b = ''; resp.on('data', c => b += c); resp.on('end', () => { try { res(JSON.parse(b)); } catch { res(b); } }); });
  r.on('error', rej);
  if (data) r.write(data);
  r.end();
});
const httpGet = p => new Promise((res, rej) => http.get({ host: '127.0.0.1', port, path: p }, r => { let b = ''; r.on('data', c => b += c); r.on('end', () => res(b)); }).on('error', rej));

const created = await req('/api/envs/create', { name: envName });
console.log('env', created);
const env = created.id;
const started = await req('/api/login', { env });
console.log('login', started);

let cdpPort = '';
for (let i = 0; i < 60; i++) {
  await sleep(500);
  try {
    const t = readFileSync(logFile, 'utf8');
    const m = t.match(/cdp=127\.0\.0\.1:(\d+)/);
    if (m) { cdpPort = m[1]; break; }
  } catch { }
}
console.log('cdpPort', cdpPort);
if (!cdpPort) process.exit(2);

for (let i = 0; i < 60; i++) {
  await sleep(500);
  try { const v = JSON.parse(await httpGet('/json/version')); if (v.webSocketDebuggerUrl) break; } catch { }
}
for (const [name, value, domain] of [['jwt', 'fake.jwt.value', '.unipus.cn'], ['UTalkSession', 'ZmFrZQ==', 'utalk.unipus.cn']]) {
  try {
    console.log(execFileSync(process.execPath, ['cdp_probe.mjs', cdpPort, 'set', name, value, domain], { cwd: import.meta.dirname, encoding: 'utf8' }).trim());
  } catch (e) { console.log('inject fail', String(e.message).slice(0, 200)); }
}
try { console.log('cookies', execFileSync(process.execPath, ['cdp_probe.mjs', cdpPort, 'cookies'], { cwd: import.meta.dirname, encoding: 'utf8' }).trim()); } catch (e) { console.log('read fail', String(e.message).slice(0, 200)); }

for (let i = 0; i < 40; i++) {
  await sleep(1000);
  const st = await req('/api/login/status?env=' + env);
  console.log(i, JSON.stringify(st));
  if (!st.busy) break;
}

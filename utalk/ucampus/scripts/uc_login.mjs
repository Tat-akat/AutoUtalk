#!/usr/bin/env node
// U校园登录：起一个带调试端口的 Edge/Chrome（独立 profile），等登录完成后把 jwt + cookie 写进 session.json
//
//   node scripts/uc_login.mjs                          # 打开浏览器，手动登录，登录后自动抓会话
//   node scripts/uc_login.mjs --user <REDACTED_PHONE> --pass '<REDACTED_PASSWORD>'   # 自动填表登录（无验证码时可用）
//   node scripts/uc_login.mjs --attach                 # 复用已经在跑的调试浏览器（默认端口 9333）
//
// 选项：--port 9333  --home <目录>  --timeout 180  --no-open  --headless
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawn } from 'node:child_process';
import { saveSession, sessionFile, getUser, mintAnnotator } from './uc_api.mjs';

const args = process.argv.slice(2);
const flag = n => args.includes(`--${n}`);
const opt = (n, d) => { const i = args.indexOf(`--${n}`); return i >= 0 && args[i + 1] ? args[i + 1] : d; };
const HOME = path.resolve(opt('home', process.env.UC_HOME || path.join(os.homedir(), '.ucampus-autorun')));
const PORT = opt('port', process.env.UC_CDP_PORT || '9333');
const TIMEOUT = Number(opt('timeout', 180)) * 1000;
const USER = opt('user', process.env.UC_USER || '');
const PASS = opt('pass', process.env.UC_PASS || '');
const LOGIN_URL = 'https://ucloud.unipus.cn/portal/sso/login';
const sleep = ms => new Promise(r => setTimeout(r, ms));

function findBrowser() {
  if (process.env.UC_BROWSER && fs.existsSync(process.env.UC_BROWSER)) return process.env.UC_BROWSER;
  const cands = [
    path.join(process.env['ProgramFiles(x86)'] || '', 'Microsoft/Edge/Application/msedge.exe'),
    path.join(process.env.ProgramFiles || '', 'Microsoft/Edge/Application/msedge.exe'),
    path.join(process.env.ProgramFiles || '', 'Google/Chrome/Application/chrome.exe'),
    path.join(process.env['ProgramFiles(x86)'] || '', 'Google/Chrome/Application/chrome.exe'),
    path.join(process.env.LOCALAPPDATA || '', 'Google/Chrome/Application/chrome.exe'),
  ];
  const hit = cands.find(p => p && fs.existsSync(p));
  if (!hit) throw new Error('找不到 Edge / Chrome，用 UC_BROWSER 指定浏览器路径');
  return hit;
}

const version = async () => { try { return await (await fetch(`http://127.0.0.1:${PORT}/json/version`)).json(); } catch { return null; } };

class CDP {
  constructor(ws) { this.ws = ws; this.id = 0; this.pending = new Map(); }
  static async connect(url) {
    const ws = new WebSocket(url);
    const c = new CDP(ws);
    await new Promise((res, rej) => { ws.onopen = res; ws.onerror = () => rej(new Error('CDP 连接失败')); });
    ws.onmessage = ev => {
      const m = JSON.parse(ev.data);
      const p = m.id && c.pending.get(m.id);
      if (p) { c.pending.delete(m.id); m.error ? p.rej(new Error(m.error.message)) : p.res(m.result); }
    };
    return c;
  }
  send(method, params = {}) {
    const id = ++this.id;
    return new Promise((res, rej) => { this.pending.set(id, { res, rej }); this.ws.send(JSON.stringify({ id, method, params })); });
  }
  async eval(expression) {
    const r = await this.send('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true });
    if (r.exceptionDetails) throw new Error('页面 JS 异常：' + (r.exceptionDetails.exception?.description || r.exceptionDetails.text));
    return r.result.value;
  }
  close() { try { this.ws.close(); } catch { } }
}

const READ_JWT = `(() => {
  let jwt = '';
  try { const s = JSON.parse(localStorage.getItem('PORTAL_STATE_PERSISTENT') || '{}'); jwt = (s.tokenInfo && s.tokenInfo.jwt) || ''; } catch (e) {}
  if (!jwt) { const m = document.cookie.match(/(?:^|;\\s*)jwt=([^;]+)/); if (m) jwt = decodeURIComponent(m[1]); }
  return { jwt, url: location.href, hasForm: !!document.querySelector('#username') };
})()`;

const FILL = `(u, p) => {
  const set = (el, v) => {
    const proto = el.tagName === 'TEXTAREA' ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype;
    Object.getOwnPropertyDescriptor(proto, 'value').set.call(el, v);
    el.dispatchEvent(new Event('input', { bubbles: true }));
    el.dispatchEvent(new Event('change', { bubbles: true }));
  };
  const uEl = document.querySelector('#username'), pEl = document.querySelector('#password');
  if (!uEl || !pEl) return 'no-form';
  set(uEl, u); set(pEl, p);
  const ag = document.querySelector('#agreement');
  if (ag && !ag.checked) ag.click();
  const btn = [...document.querySelectorAll('button, .login-btn, [class*=login]')].find(b => /登\\s*录|log\\s*in/i.test(b.textContent || ''));
  if (btn) { btn.click(); return 'clicked'; }
  const form = uEl.closest('form');
  if (form) { form.requestSubmit ? form.requestSubmit() : form.submit(); return 'submitted'; }
  return 'filled-no-button';
}`;

const b64json = s => JSON.parse(Buffer.from(s.replace(/-/g, '+').replace(/_/g, '/'), 'base64').toString('utf8'));

async function main() {
  fs.mkdirSync(HOME, { recursive: true });
  let ver = await version();
  let child = null;
  if (!ver) {
    if (flag('attach')) throw new Error(`端口 ${PORT} 上没有调试浏览器，去掉 --attach 重新跑`);
    const exe = findBrowser();
    const profile = path.join(HOME, 'browser-profile');
    const argv = [`--remote-debugging-port=${PORT}`, `--user-data-dir=${profile}`, '--no-first-run', '--no-default-browser-check', '--window-size=1280,900'];
    if (flag('headless')) argv.push('--headless=new');
    if (!flag('no-open')) argv.push(LOGIN_URL);
    console.log('启动浏览器：', exe);
    child = spawn(exe, argv, { detached: true, stdio: 'ignore' });
    child.unref();
    for (let i = 0; i < 60 && !ver; i++) { await sleep(500); ver = await version(); }
    if (!ver) throw new Error('浏览器没起来，检查端口 ' + PORT);
  } else {
    console.log('复用已有调试浏览器：', ver.Browser);
  }

  const pages = await (await fetch(`http://127.0.0.1:${PORT}/json/list`)).json();
  let page = pages.find(p => p.type === 'page' && /unipus/.test(p.url)) || pages.find(p => p.type === 'page');
  if (!page) throw new Error('浏览器里没有标签页');
  const c = await CDP.connect(page.webSocketDebuggerUrl);
  try {
    let st = await c.eval(READ_JWT);
    if (!st.jwt && !/unipus/.test(st.url)) { await c.send('Page.navigate', { url: LOGIN_URL }); await sleep(2500); st = await c.eval(READ_JWT); }
    if (!st.jwt && USER && PASS) {
      console.log('自动填表登录中…');
      for (let i = 0; i < 40 && !(await c.eval(READ_JWT)).hasForm; i++) await sleep(500);
      const r = await c.eval(`(${FILL})(${JSON.stringify(USER)}, ${JSON.stringify(PASS)})`);
      console.log('填表结果：', r);
    }
    const t0 = Date.now();
    let jwt = st.jwt;
    while (!jwt && Date.now() - t0 < TIMEOUT) {
      await sleep(1000);
      try { jwt = (await c.eval(READ_JWT)).jwt; } catch { }
      if (!jwt && USER && PASS && Date.now() - t0 > 8000 && Date.now() - t0 < 12000) await c.eval(`(${FILL})(${JSON.stringify(USER)}, ${JSON.stringify(PASS)})`);
    }
    if (!jwt) throw new Error(`等待 ${TIMEOUT / 1000}s 仍未登录：浏览器里手动登录后再跑一次，或加 --timeout`);
    const payload = b64json(jwt.split('.')[1]);
    const { cookies } = await c.send('Storage.getCookies', {});
    const jar = (cookies || []).map(k => ({ name: k.name, value: k.value, domain: k.domain, path: k.path, expires: k.expires }));
    const s = { jwt, openId: payload.openId || payload.open_id || payload.sub, exp: payload.exp, school: null, jar, savedAt: new Date().toISOString() };
    s.annotator = mintAnnotator(s.openId);
    try {
      const ui = await getUser(s);
      if (ui) { s.school = ui.school; s.user = { name: ui.name, phone: ui.phone, school: ui.schName }; }
    } catch (e) { console.log('（取用户信息失败，可忽略）', e.message); }
    saveSession(HOME, s);
    console.log('会话已保存：', sessionFile(HOME));
    console.log('账号：', s.user ? `${s.user.name} / ${s.user.phone} / ${s.user.school}` : '(未知)', '| openId', s.openId);
    console.log('有效期：', s.exp ? new Date(s.exp * 1000).toLocaleString() : '未知', '| cookie', jar.length, '条');
  } finally { c.close(); }
}

main().catch(e => { console.error('登录失败：', e.message); process.exit(1); });

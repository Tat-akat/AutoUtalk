// 浏览器（Edge / Chrome）+ CDP 的最小封装：起或复用调试端口、连页面、执行 JS、填 SSO 登录表
// uc_login.mjs（抓会话）与 uc_video.mjs（自动看视频）共用
import fs from 'node:fs';
import path from 'node:path';
import { spawn } from 'node:child_process';

export const sleep = ms => new Promise(r => setTimeout(r, ms));

export function findBrowser() {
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

export async function browserVersion(port) {
  try { return await (await fetch(`http://127.0.0.1:${port}/json/version`)).json(); } catch { return null; }
}

export async function listPages(port) {
  return (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
}

/// 端口上已有调试浏览器就复用，否则起一个独立 profile 的 Edge / Chrome
export async function ensureBrowser({ home, port, attach = false, headless = false, url = '' }) {
  let ver = await browserVersion(port);
  if (ver) return { ver, spawned: false };
  if (attach) throw new Error(`端口 ${port} 上没有调试浏览器，去掉 --attach 重新跑`);
  const exe = findBrowser();
  const profile = path.join(home, 'browser-profile');
  const argv = [`--remote-debugging-port=${port}`, `--user-data-dir=${profile}`, '--no-first-run', '--no-default-browser-check', '--window-size=1280,900', '--autoplay-policy=no-user-gesture-required'];
  if (headless) argv.push('--headless=new');
  if (url) argv.push(url);
  console.log('启动浏览器：', exe);
  const child = spawn(exe, argv, { detached: true, stdio: 'ignore' });
  child.unref();
  for (let i = 0; i < 60 && !ver; i++) { await sleep(500); ver = await browserVersion(port); }
  if (!ver) throw new Error('浏览器没起来，检查端口 ' + port);
  return { ver, spawned: true };
}

export class CDP {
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

/// 连到第一个页面（优先匹配关键字）。
/// 注意：Edge 新 profile 会先冒出一个 edge://sync-confirmation-dialog/ 之类的内部页，
/// 它排在 /json/list 第一位、且 document.cookie 会抛 SecurityError（Access is denied）。
/// 以前直接挑第一个 type==='page' 就撞上它，登录脚本一上来就 "页面 JS 异常：SecurityError"。
/// 现在只挑 http(s) 页面；一个都没有时自己开一个空白标签。
export async function openPage(port, match = '') {
  const okPage = p => p.type === 'page' && /^https?:/i.test(p.url || '');
  const pages = (await listPages(port)).filter(okPage);
  const page = (match && pages.find(p => p.url.includes(match) || (p.title || '').includes(match))) || pages[0];
  if (page) return { c: await CDP.connect(page.webSocketDebuggerUrl), page };
  // 只有浏览器内部页（edge://…）时，用浏览器级 CDP 自己开一个标签
  const ver = await browserVersion(port);
  if (!ver || !ver.webSocketDebuggerUrl) throw new Error('浏览器里没有标签页');
  const bc = await CDP.connect(ver.webSocketDebuggerUrl);
  let tid = '';
  try { tid = (await bc.send('Target.createTarget', { url: 'about:blank' })).targetId; } finally { bc.close(); }
  for (let i = 0; i < 25; i++) {
    const p2 = (await listPages(port)).find(p => p.id === tid && p.webSocketDebuggerUrl);
    if (p2) return { c: await CDP.connect(p2.webSocketDebuggerUrl), page: p2 };
    await sleep(200);
  }
  throw new Error('浏览器里没有标签页');
}

/// SSO 登录页（sso.unipus.cn/sso/login）的密码登录表单：填账号密码 + 勾协议 + 点登录
export const SSO_FILL = `(u, p) => {
  const set = (el, v) => {
    const proto = el.tagName === 'TEXTAREA' ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype;
    Object.getOwnPropertyDescriptor(proto, 'value').set.call(el, v);
    el.dispatchEvent(new Event('input', { bubbles: true }));
    el.dispatchEvent(new Event('change', { bubbles: true }));
  };
  const uEl = document.querySelector('input[name=username]'), pEl = document.querySelector('input[name=password]');
  if (!uEl || !pEl) return 'no-form';
  set(uEl, u); set(pEl, p);
  [...document.querySelectorAll('input[type=checkbox]')].filter(b => b.offsetParent !== null).forEach(b => { if (!b.checked) b.click(); });
  const btn = document.querySelector('button.btn-login') || [...document.querySelectorAll('button')].find(b => /登\\s*录/.test(b.textContent || ''));
  if (!btn) return 'no-button';
  btn.click();
  return 'clicked';
}`;

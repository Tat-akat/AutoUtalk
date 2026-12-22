#!/usr/bin/env node
// U校园登录：起一个带调试端口的 Edge/Chrome（独立 profile），等登录完成后把 jwt + cookie 写进 session.json
//
//   node scripts/uc_login.mjs                          # 打开浏览器，手动登录，登录后自动抓会话
//   node scripts/uc_login.mjs --user <手机号> --pass '<密码>'   # 自动填表登录（无验证码时可用）
//   node scripts/uc_login.mjs --attach                 # 复用已经在跑的调试浏览器（默认端口 9333）
//
// 选项：--port 9333  --home <目录>  --timeout 180  --no-open  --headless
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { saveSession, sessionFile, getUser, mintAnnotator } from './uc_api.mjs';
import { sleep, ensureBrowser, openPage } from './uc_browser.mjs';

const args = process.argv.slice(2);
const flag = n => args.includes(`--${n}`);
const opt = (n, d) => { const i = args.indexOf(`--${n}`); return i >= 0 && args[i + 1] ? args[i + 1] : d; };
const HOME = path.resolve(opt('home', process.env.UC_HOME || path.join(os.homedir(), '.ucampus-autorun')));
const PORT = opt('port', process.env.UC_CDP_PORT || '9333');
const TIMEOUT = Number(opt('timeout', 180)) * 1000;
const USER = opt('user', process.env.UC_USER || '');
const PASS = opt('pass', process.env.UC_PASS || '');
const LOGIN_URL = 'https://ucloud.unipus.cn/portal/sso/login';

const READ_JWT = `(() => {
  let jwt = '';
  try { const s = JSON.parse(localStorage.getItem('PORTAL_STATE_PERSISTENT') || '{}'); jwt = (s.tokenInfo && s.tokenInfo.jwt) || ''; } catch (e) {}
  if (!jwt) { try { const m = document.cookie.match(/(?:^|;\\s*)jwt=([^;]+)/); if (m) jwt = decodeURIComponent(m[1]); } catch (e) {} }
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
  // 只认真按钮：ucloud 登录页里一堆 class 带 login 的 DIV（"密码登录…登 录…"整段文字都在里面），
  // 以前 [class*=login] 先匹配到它们，click() 打在容器上什么也不发生 → 永远登不进去。
  const btn = [...document.querySelectorAll('button, [role=button], input[type=submit]')].find(b => /登\\s*录|log\\s*in/i.test(b.textContent || b.value || ''));
  if (btn) { btn.click(); return 'clicked'; }
  const form = uEl.closest('form');
  if (form) { form.requestSubmit ? form.requestSubmit() : form.submit(); return 'submitted'; }
  return 'filled-no-button';
}`;

const b64json = s => JSON.parse(Buffer.from(s.replace(/-/g, '+').replace(/_/g, '/'), 'base64').toString('utf8'));

async function main() {
  fs.mkdirSync(HOME, { recursive: true });
  const { ver, spawned } = await ensureBrowser({
    home: HOME, port: PORT, attach: flag('attach'), headless: flag('headless'),
    url: flag('no-open') ? '' : LOGIN_URL,
  });
  console.log(spawned ? '浏览器已启动：' + ver.Browser : '复用已有调试浏览器：' + ver.Browser);

  const { c } = await openPage(PORT, 'unipus');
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

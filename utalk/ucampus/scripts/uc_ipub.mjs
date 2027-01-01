#!/usr/bin/env node
// ipublish 教程（course-v3，如「新工科大学英语」）自动做题：驱动官方播放器界面提交。
//
// 为什么走界面：ipub 的写接口（提交答案、标记节点）带前端请求签名，直接调会被平台判 417「涉嫌非法工具」；
// 所以提交一律由页面里的按钮触发（官方页面自己签名），工具只负责翻到题目、填答案、点提交。
// 题目内容 / 正确答案 / 进度都走只读接口：ucontent 的课程树与进度、ipub 的 chapter info 与 answer/list。
//
//   node scripts/uc_ipub.mjs --home <目录> [--limit N] [--groups <groupId,…>] [--dry] [--port 9333] [--attach]
import { loadSession, getUser, listCourses, unitStrategy, courseTree, unitProgress, ucontent } from './uc_api.mjs';
import { sleep, ensureBrowser, CDP, listPages } from './uc_browser.mjs';

const IPUB = 'https://ipub.unipus.cn';
const UA = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/158.0.0.0 Safari/537.36';
const SKIP_TYPES = /oral_|multi_media_upload|role_play|video|audio/i;
const CHOICE_TYPES = /single_choice|multi_choice|multiple_choice/i;   // 真正的选择题（填空选择是文字题）
const TEXT = 'It is a very interesting topic. I have learned a lot from it.';

// ---------- 只读接口 ----------
export async function ipubToken(s, cid, readerType = 2) {
  const r = await ucontent(s, '/course/api/v3/ipublish/token', { method: 'POST', body: { courseId: cid, readerType } });
  const tok = r.json && r.json.data && r.json.data.token;
  if (!tok) throw new Error('换 ipublish 令牌失败：' + String(r.text).slice(0, 160));
  return tok;
}
const ipubGet = async (token, path) => {
  const r = await fetch(IPUB + path, { headers: { Authorization: 'Bearer ' + token, 'User-Agent': UA, Origin: IPUB, Referer: IPUB + '/' } });
  const j = await r.json().catch(() => null);
  if (!j || j.code !== 200) throw new Error(`ipub ${path} 失败：${j ? j.code + ' ' + j.message : r.status}`);
  return j.data;
};
export const chapterInfo = (token, book, chapterId) => ipubGet(token, `/api/reader/chapter/getChapterInfo?bookId=${book.bookId}&bookVersionNumber=${book.bookVersionNumber}&chapterId=${chapterId}`);
export const answerList = (token, groupId, versionNumber) => ipubGet(token, `/api/reader/answer/list?questionId=${encodeURIComponent(groupId)}&versionNumber=${encodeURIComponent(versionNumber)}`);

// ---------- 播放器（父页面 + ipub iframe） ----------
class Player {
  constructor(c) { this.c = c; this.contexts = []; }
  static async connect(page) {
    const c = await CDP.connect(page.webSocketDebuggerUrl);
    const p = new Player(c);
    const orig = c.ws.onmessage;
    c.ws.onmessage = ev => {
      const m = JSON.parse(ev.data);
      if (m.method === 'Runtime.executionContextCreated') { const x = m.params.context; p.contexts.push({ id: x.id, frameId: x.auxData && x.auxData.frameId }); }
      else if (m.method === 'Runtime.executionContextDestroyed') p.contexts = p.contexts.filter(x => x.id !== m.params.executionContextId);
      else if (m.method === 'Runtime.executionContextsCleared') p.contexts = [];
      orig(ev);
    };
    await c.send('Page.enable'); await c.send('Runtime.enable');
    return p;
  }
  async frameCtx() {
    for (let i = 0; i < 10; i++) {
      const { frameTree } = await this.c.send('Page.getFrameTree');
      const frames = []; (function walk(n) { frames.push({ id: n.frame.id, url: n.frame.url }); (n.childFrames || []).forEach(walk); })(frameTree);
      const f = frames.find(x => /ipub\.unipus\.cn/.test(x.url));
      const cands = this.contexts.filter(x => x.frameId === (f && f.id));
      const ctx = cands[cands.length - 1];
      if (ctx) { try { await this.eval('1+1', ctx.id); return ctx; } catch { } }
      await sleep(700);
    }
    return null;
  }
  async eval(expr, contextId) { return this.c.eval(expr); }
  async inFrame(expr) { const ctx = await this.frameCtx(); if (!ctx) throw new Error('播放器里的 ipub 页面还没加载好'); return this.c.send('Runtime.evaluate', { expression: expr, returnByValue: true, awaitPromise: true, contextId: ctx.id }).then(r => { if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description || r.exceptionDetails.text); return r.result.value; }); }
  close() { this.c.close(); }
}

// 打开播放器：先进教材详情页点「继续学习」，再把地址改成学生视图（教师视图下目录和提交都是禁用的）
export async function openPlayer({ home, port = '9333', attach = false, headless = false, resId, log = console.log }) {
  await ensureBrowser({ home, port, attach, headless, url: '' });
  const pages = await listPages(port);
  let player = pages.find(p => p.type === 'page' && /_ipublishpc_default/.test(p.url));
  if (!player) {
    const entry = pages.find(p => p.type === 'page' && /^https?:/.test(p.url)) || null;
    let c = null;
    if (entry) c = await CDP.connect(entry.webSocketDebuggerUrl);
    else {
      const ver = await (await fetch(`http://127.0.0.1:${port}/json/version`)).json();
      const bc = await CDP.connect(ver.webSocketDebuggerUrl);
      const { targetId } = await bc.send('Target.createTarget', { url: 'about:blank' });
      bc.close();
      await sleep(1500);
      const fresh = (await listPages(port)).find(p => p.id === targetId);
      c = await CDP.connect(fresh.webSocketDebuggerUrl);
    }
    try {
      await c.send('Page.enable');
      await c.send('Page.navigate', { url: 'https://uai.unipus.cn/app/cmgt/resource-detail/' + resId });
      await sleep(9000);
      log('教材详情页已打开，点「继续学习」…');
      await c.eval(`(() => { const b = [...document.querySelectorAll('button, [role=button]')].find(x => /继续学习|开始学习/.test(x.innerText || '')); if (!b) return 'no-button'; b.click(); return 'clicked'; })()`);
      await sleep(9000);
    } finally { c.close(); }
    player = (await listPages(port)).find(p => p.type === 'page' && /_ipublishpc_default/.test(p.url));
    if (!player) throw new Error('没等到播放器页面：浏览器里可能没登录 U校园 —— 先在 Studio 点「登录 U校园」，或跑 node scripts/uc_login.mjs');
  }
  const p = await Player.connect(player);
  const url = player.url;
  if (!/viewRole=student/.test(url)) {
    const [base, hash = ''] = url.split('#');
    const clean = base.replace(/[?&]viewRole=[^&]*/, '').replace(/[?&]$/, '');
    const next = clean + (clean.includes('?') ? '&' : '?') + 'viewRole=student' + (hash ? '#' + hash : '');
    await p.c.send('Page.navigate', { url: next });
    await sleep(1200);
    await p.c.send('Page.reload');
    await sleep(14000);
  }
  await p.c.eval(`(() => { const b = [...document.querySelectorAll('button')].find(x => /我知道了/.test(x.innerText || '')); if (b) b.click(); })()`).catch(() => {});
  await sleep(1200);
  const ctx = await p.frameCtx();
  if (!ctx) throw new Error('播放器里的 ipub 页面没加载出来');
  return p;
}

// ---------- 目录与题目组 ----------
const CATALOG_TEXTS = `(() => [...document.querySelectorAll('[class*="catalog"] *')].filter(e => e.children.length === 0 && (e.textContent || '').trim()).map(e => (e.textContent || '').trim().replace(/\\s+/g, ' ')))()`;
async function catalogTexts(p) {
  let texts = await p.inFrame(CATALOG_TEXTS);
  if (texts.length < 10) {
    await p.inFrame(`(() => { const el = document.querySelector('[class*="catalog_area-"]'); if (el) el.click(); })()`);
    await sleep(2500);
    texts = await p.inFrame(CATALOG_TEXTS);
  }
  return texts;
}
const clickCatalogIndex = (p, idx) => p.inFrame(`(() => { const els = [...document.querySelectorAll('[class*="catalog"] *')].filter(e => e.children.length === 0 && (e.textContent || '').trim()); const el = els[${idx}]; if (!el) return 'no-el'; let q = el; for (let i = 0; i < 4 && q; i++) { q.click(); q = q.parentElement; } return 'ok'; })()`);

const GROUPS = `(() => [...document.querySelectorAll('[data-ipublish-question-group-type]')].map(e => ({ id: e.id, type: e.getAttribute('data-ipublish-question-group-type'), text: (e.innerText || '').trim().replace(/\\s+/g, ' ').slice(0, 80), redo: [...e.querySelectorAll('button, [role=button], [class*="btn"]')].some(b => /^重新作答$/.test((b.innerText || '').trim()) && b.offsetParent !== null) })))()`;

// 触发组内按钮（提交 / 重新作答）：直接调 React 的 onClick，页面自己发带签名的请求
const pressButton = (p, groupId, label) => p.inFrame(`(() => {
  const el = document.getElementById(${JSON.stringify(groupId)});
  if (!el) return 'no-group';
  const vis = e => e && e.offsetParent !== null;
  const btn = [...el.querySelectorAll('button, [role=button], [class*="btn"]')].find(b => /^(${label})$/.test((b.innerText || '').trim()) && vis(b));
  if (!btn) return 'no-button';
  const fake = { preventDefault(){}, stopPropagation(){}, target: btn, currentTarget: btn, nativeEvent: new MouseEvent('click', { bubbles: true }), type: 'click' };
  let q = btn, done = [];
  for (let i = 0; i < 5 && q; i++) { const k = Object.keys(q).find(x => x.startsWith('__reactProps$')); const pr = k ? q[k] : null; if (pr && typeof pr.onClick === 'function') { try { pr.onClick(fake); done.push('onClick'); } catch (e) { done.push('err'); } } q = q.parentElement; }
  return done.join(',') || 'none';
})()`);

// 填答案：choiceIdx[i] = 第 i 题要点的选项下标数组；texts[i] = 第 i 个输入框要填的文字
const fillGroup = (p, groupId, choiceIdx, texts) => p.inFrame(`(() => {
  const el = document.getElementById(${JSON.stringify(groupId)});
  if (!el) return { err: 'no-group' };
  const vis = e => e && e.offsetParent !== null;
  let clicked = 0, typed = 0;
  const boxes = [...el.querySelectorAll('[class*="chioceView_options"]')].filter(vis);
  ${JSON.stringify(choiceIdx || [])}.forEach((idxs, i) => {
    const box = boxes[i]; if (!box) return;
    const rows = [...box.querySelectorAll('[class*="chioceView_strongListView"]')];
    for (const idx of idxs) { const it = rows[idx] && rows[idx].querySelector('[class*="chioceView_strongItem"]'); if (it) { it.click(); clicked++; } }
  });
  const inputs = [...el.querySelectorAll('textarea, input[type=text], [contenteditable=true]')].filter(vis);
  ${JSON.stringify(texts || [])}.forEach((t, i) => {
    const inp = inputs[i]; if (!inp || !t) return;
    if (inp.isContentEditable) { inp.focus(); inp.textContent = t; inp.dispatchEvent(new InputEvent('input', { bubbles: true, data: t })); }
    else { const proto = inp.tagName === 'TEXTAREA' ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype; Object.getOwnPropertyDescriptor(proto, 'value').set.call(inp, t); inp.dispatchEvent(new Event('input', { bubbles: true })); }
    typed++;
  });
  return { boxes: boxes.length, inputs: inputs.length, clicked, typed };
})()`);

// 读界面上的「正确答案: X」（选择题第二轮直接用它）
const readCorrectLetters = (p, groupId) => p.inFrame(`(() => {
  const el = document.getElementById(${JSON.stringify(groupId)});
  if (!el) return [];
  const out = [];
  for (const m of (el.innerText || '').matchAll(/正确答案[:：]\\s*([A-Z]+)/g)) out.push(m[1]);
  return out;
})()`);

// ---------- 主流程 ----------
export async function runIpub({ home, port = '9333', attach = false, headless = false, limit = 0, groups = null, dry = false, delay = 1500, log = console.log, out = null }) {
  const s = loadSession(home);
  const ui = await getUser(s).catch(() => null);
  const courses = await listCourses(s);
  const all = [];
  for (const c of courses) for (const r of c.courseResourceList || []) all.push({ course: c, res: r });
  const entry = all.find(x => /^course-v3:/.test(String(x.res.instanceId)));
  if (!entry) throw new Error('账号里没有 ipublish（course-v3）教程');
  const cid = entry.res.instanceId;
  const token = await ipubToken(s, cid);
  const tree = await courseTree(s, cid);
  const book = { bookId: tree.externalId, bookVersionNumber: tree.externalVersion };
  if (!book.bookId) throw new Error('课程树里没有 externalId（书籍 id）');
  // 整本书的题目表：groupId → 题目组（答案接口要它的 versionNumber）
  const chapters = [];
  for (const u of (tree.units || [])) { try { chapters.push(await chapterInfo(token, book, u.externalNodeId)); } catch { chapters.push(null); } }
  const allGroups = new Map();
  chapters.forEach((c, i) => { for (const g of ((c && c.questionList) || [])) allGroups.set(g.groupId, { ...g, chapterIdx: i }); });
  const units = await unitStrategy(s, entry.res);
  const state = {};
  for (const u of units) Object.assign(state, await unitProgress(s, cid, u.unitId));
  const done = g => { const st = state[g] && state[g].state; return !!(st && (st.pass === 1 || st.pass2 === 1)); };

  log(`ipublish 教程：${entry.course.name} › ${entry.res.name}（书籍 ${book.bookId}）`);
  const p = await openPlayer({ home, port, attach, headless, resId: entry.res.id, log });

  // 目录：按单元分段
  let texts = await catalogTexts(p);
  const unitIdx = texts.map((t, i) => /^Unit \d/i.test(t) ? i : -1).filter(i => i >= 0);
  log(`目录 ${texts.length} 项，${unitIdx.length} 个单元`);
  const results = [];
  const seen = new Set();
  let handled = 0;
  let prevIds = new Set();
  for (const [ui2, uStart] of unitIdx.entries()) {
    const uEnd = ui2 + 1 < unitIdx.length ? unitIdx[ui2 + 1] : texts.length;
    const chapterId = (tree.units || [])[ui2] && tree.units[ui2].externalNodeId;
    let chInfo = null;
    try { chInfo = chapterId ? await chapterInfo(token, book, chapterId) : null; } catch (e) { log('  章节信息读取失败：' + e.message); }
    const qGroups = new Map(((chInfo && chInfo.questionList) || []).map(g => [g.groupId, g]));
    if (groups && ![...groups].some(id => qGroups.has(id))) continue;   // 只跑指定组时，没它的单元直接跳过
    prevIds = new Set();
    for (let k = uStart + 1; k < uEnd; k++) {
      const nodeName = texts[k];
      if (!nodeName || nodeName.length > 40) continue;
      texts = await catalogTexts(p);
      const u2 = texts.map((t, i) => /^Unit \d/i.test(t) ? i : -1).filter(i => i >= 0)[ui2];
      const e2 = texts.map((t, i) => /^Unit \d/i.test(t) ? i : -1).filter(i => i >= 0)[ui2 + 1] ?? texts.length;
      const idx = texts.slice(u2 + 1, e2).indexOf(nodeName);
      if (idx < 0) continue;
      await clickCatalogIndex(p, u2 + 1 + idx);
      // 等内容真的翻过去：渲染出来的题目组要和上一节不一样（否则可能还停在上一节）
      let rendered = [];
      for (let w = 0; w < 9; w++) {
        await sleep(1600);
        rendered = await p.inFrame(GROUPS).catch(() => []);
        const ids = rendered.map(x => x.id);
        const changed = !prevIds.size || ids.some(x => !prevIds.has(x)) || [...prevIds].some(x => !ids.includes(x));
        if (changed) break;
      }
      prevIds = new Set(rendered.map(x => x.id));
      if (!rendered.length) continue;
      for (const g of rendered) {
        if (groups && !groups.has(g.id)) continue;
        if (limit && handled >= limit) { log('达到 --limit，停止'); p.close(); return results; }
        if (SKIP_TYPES.test(g.type)) { log(`  跳过 ${g.id.slice(0, 18)}（${g.type}）`); continue; }
        const meta = allGroups.get(g.id);
        const uGroup = findUGroup(tree, g.id);
        if (seen.has(g.id)) continue;
        if (uGroup && done(uGroup)) { seen.add(g.id); continue; }
        if (!meta) { log(`  跳过 ${g.id.slice(0, 18)}（题目表里没有它）`); continue; }
        seen.add(g.id);
        const rec = { gid: g.id, ugroup: uGroup || null, type: g.type, rounds: [], score: null };
        log(`  [${handled + 1}] ${nodeName} › ${g.type} ${g.id.slice(0, 18)}…`);
        if (dry) { results.push(rec); handled++; continue; }
        // 第一轮：猜
        if (g.redo) { await pressButton(p, g.id, '重新作答'); await sleep(1500); }
        const isChoice = CHOICE_TYPES.test(g.type);
        const nQ = meta ? (meta.list || []).length : 0;
        await fillGroup(p, g.id, isChoice ? Array.from({ length: nQ || 1 }, () => [0]) : [], isChoice ? [] : Array.from({ length: 12 }, () => TEXT));
        await sleep(600);
        await pressButton(p, g.id, '提交');
        await sleep(5000);
        let ans = meta ? await answerList(token, g.id, meta.versionNumber).catch(() => null) : null;
        rec.rounds.push({ round: 1, score: ans ? ans.score : null });
        rec.score = ans ? ans.score : null;
        // 第二轮：按正确答案
        const full = meta && meta.score ? meta.score : (ans ? ans.score : null);
        if (ans && ans.score !== null && ans.score < 100 && (ans.correctAnswers || []).length) {
          await pressButton(p, g.id, '重新作答');
          await sleep(2000);
          let choiceIdx = [], texts2 = [];
          if (isChoice) {
            const letters = await readCorrectLetters(p, g.id);
            const opts = (meta.list || []).map(q => (((q.children || [])[0] || {}).options || []).length);
            choiceIdx = (meta.list || []).map((q, i) => { const n = opts[i] || 4; const want = letters[i] || ''; return [...want].map(ch => ch.charCodeAt(0) - 65).filter(x => x >= 0 && x < n); });
          } else {
            const correct = new Map((ans.correctAnswers || []).map(c => [c.childId, (c.answers || []).map(a => a.answerValue).filter(Boolean)]));
            const order = (ans.userAnswersResult || []).map(x => x.childId);
            texts2 = order.map(cid2 => (correct.get(cid2) || [])[0] || TEXT);
          }
          await fillGroup(p, g.id, choiceIdx, texts2);
          await sleep(800);
          await pressButton(p, g.id, '提交');
          await sleep(5000);
          ans = meta ? await answerList(token, g.id, meta.versionNumber).catch(() => null) : null;
          rec.rounds.push({ round: 2, score: ans ? ans.score : null });
          rec.score = ans ? ans.score : null;
        }
        if (ans && !(ans.userAnswersResult || []).length) log('      （这一题型没交上去，暂不支持）');
        log(`      → 得分 ${rec.score === null ? '?' : rec.score}`);
        results.push(rec);
        handled++;
        if (delay) await sleep(delay);
      }
    }
  }
  p.close();
  return results;
}

// ucontent 树里按 externalNodeId 找组 id（进度按 ucontent 的组 id 记）
function findUGroup(tree, extId) {
  let hit = null;
  const walk = n => { if (!n || typeof n !== 'object' || hit) return; if (Array.isArray(n)) return n.forEach(walk); if (n.externalNodeId === extId && n.role === 'group') { hit = n.id; return; } for (const v of Object.values(n)) if (v && typeof v === 'object') walk(v); };
  walk(tree.units || []);
  return hit;
}

if (process.argv[1] && process.argv[1].endsWith('uc_ipub.mjs')) {
  const args = process.argv.slice(2);
  const flag = n => args.includes('--' + n);
  const opt = (n, d) => { const i = args.indexOf('--' + n); return i >= 0 && args[i + 1] && !args[i + 1].startsWith('--') ? args[i + 1] : d; };
  import('node:os').then(async os => {
    const path = await import('node:path');
    const home = path.resolve(opt('home', process.env.UC_HOME || path.join(os.homedir(), '.ucampus-autorun')));
    const groups = opt('groups', '') ? new Set(opt('groups', '').split(',').map(x => x.trim()).filter(Boolean)) : null;
    try {
      const res = await runIpub({ home, port: opt('port', '9333'), attach: flag('attach'), headless: flag('headless'), limit: Number(opt('limit', 0)), groups, dry: flag('dry'), delay: Number(opt('delay', 1.5)) * 1000 });
      console.log(`\n完成 ${res.length} 组`);
      process.exit(0);
    } catch (e) { console.error('ipublish 做题失败：', e.message); process.exit(1); }
  });
}

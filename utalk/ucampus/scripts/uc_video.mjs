#!/usr/bin/env node
// U校园视听说教程 · 视频组自动看完（默认 2 倍速）
//
// 做法：起 / 复用带调试端口的浏览器 → 打开播放器该组页面 → 注入脚本把所有 video/audio 设成 N 倍速并静音自动播放
//      → 播完等平台把该组标记成已完成（progress 的 pass=1）→ 下一组。
// 平台对脚本直接调「标记已学」接口返回 601，所以视频这类「看过就算」的组只能真的在播放器里播一遍。
//
//   node scripts/uc_video.mjs                       # 把所有未完成的视频组看完
//   node scripts/uc_video.mjs --rate 2 --limit 2
//   node scripts/uc_video.mjs --groups 71e31e4d20024c9 --force
//   node scripts/uc_video.mjs --view                # 顺带把文本 / 自评 / 讨论区这些「看过就算」的组也在播放器里打开一遍
//   node scripts/uc_video.mjs --attach               # 复用已经在跑的调试浏览器（默认端口 9333）
//
// 选项：--link <课程链接或教材名>  --pick <序号|instanceId>  --course <正则>（选哪本教材，默认沿用上次的选择 / 「视听说」）
//       --rate 2  --unit <id 或名字正则>  --groups a,b  --limit N  --force  --dry  --view
//       --port 9333  --home <目录>  --user <账号> --pass <密码>（播放器要过 SSO 登录时自动填）
//       --timeout 900（每个视频最长秒数）  --view-timeout 120（文本 / 自评 / 讨论区每组最长秒数）
//       --login-wait 180（等你手动登录的秒数）  --headless
import os from 'node:os';
import path from 'node:path';
import {
  loadSession, getUser, listCourses, unitStrategy, courseTree, flattenGroups, unitProgress,
} from './uc_api.mjs';
import { sleep, ensureBrowser, openPage, SSO_FILL } from './uc_browser.mjs';
import { courseEntries, chooseTarget, saveSelection, describeEntries } from './uc_link.mjs';

const args = process.argv.slice(2);
const flag = n => args.includes(`--${n}`);
const opt = (n, d) => { const i = args.indexOf(`--${n}`); return i >= 0 && args[i + 1] && !args[i + 1].startsWith('--') ? args[i + 1] : d; };
const HOME = path.resolve(opt('home', process.env.UC_HOME || path.join(os.homedir(), '.ucampus-autorun')));
const PORT = opt('port', process.env.UC_CDP_PORT || '9333');
const RATE = Number(opt('rate', 2));
const LINK = opt('link', '');
const PICK = opt('pick', '');
const COURSE = opt('course', '');
const UNIT_RE = opt('unit', '') ? new RegExp(opt('unit', ''), 'i') : null;
const GROUPS = opt('groups', '') ? new Set(opt('groups', '').split(',').map(x => x.trim()).filter(Boolean)) : null;
const LIMIT = Number(opt('limit', 0));
const FORCE = flag('force');
const DRY = flag('dry');
const VIEW = flag('view');
const TIMEOUT = Number(opt('timeout', 900)) * 1000;
const VIEW_TIMEOUT = Number(opt('view-timeout', 120)) * 1000;
const LOGIN_WAIT = Number(opt('login-wait', 180)) * 1000;
const USER = opt('user', process.env.UC_USER || '');
const PASS = opt('pass', process.env.UC_PASS || '');
const log = (...a) => console.log(...a);

const AUTOPLAY = rate => `(() => {
  const RATE = ${rate};
  const kick = () => {
    for (const m of document.querySelectorAll('video, audio')) {
      try {
        if (m.playbackRate !== RATE) m.playbackRate = RATE;
        if (!m.muted) m.muted = true;
        if (m.paused && !m.ended) { const p = m.play(); if (p && p.catch) p.catch(() => {}); }
      } catch (e) {}
    }
  };
  setInterval(kick, 400);
  try { new MutationObserver(kick).observe(document, { childList: true, subtree: true }); } catch (e) {}
  kick();
})()`;

const MEDIA = `JSON.stringify([...document.querySelectorAll('video, audio')].map(m => ({ tag: m.tagName, paused: m.paused, ended: m.ended, rate: m.playbackRate, ct: Math.round(m.currentTime), dur: Math.round(m.duration || 0) })))`;
const NUDGE = `(() => {
  const m = document.querySelector('video, audio');
  if (m) { try { m.muted = true; m.playbackRate = ${RATE}; const p = m.play(); if (p && p.catch) p.catch(() => {}); m.click(); } catch (e) {} }
  const b = document.querySelector('.vjs-big-play-button, [class*=play-button], [class*=big-play]');
  if (b) { try { b.click(); } catch (e) {} }
  return true;
})()`;

// 讨论区：往回复框里写一句短评并点「发表」，必要时再点确认框
const POST_COMMENT = `(text) => {
  const set = (el, v) => {
    const proto = el.tagName === 'TEXTAREA' ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype;
    Object.getOwnPropertyDescriptor(proto, 'value').set.call(el, v);
    el.dispatchEvent(new Event('input', { bubbles: true }));
    el.dispatchEvent(new Event('change', { bubbles: true }));
  };
  const ta = document.querySelector('textarea.dis-dis-content') || [...document.querySelectorAll('textarea')].find(t => t.offsetParent !== null);
  if (!ta) return 'no-textarea';
  set(ta, text);
  const btn = [...document.querySelectorAll('div, button, span')].find(b => /^\\s*发表\\s*$/.test(b.textContent || '') && b.offsetParent !== null);
  if (!btn) return 'no-button';
  btn.click();
  return 'posted';
}`;
const CONFIRM = `(() => {
  const ok = [...document.querySelectorAll('.ant-modal-confirm-btns button, .ant-modal-confirm-btns span, .ant-modal-confirm-btns div')].find(b => /确\\s*定/.test(b.textContent || '') && b.offsetParent !== null);
  if (ok) { ok.click(); return 'confirmed'; }
  return 'no-confirm';
})()`;
const DISCUSSION_TEXTS = [
  'It is a great topic. I really enjoy the video and have learned a lot from it.',
  'I agree with the main idea. The examples in the video are very helpful.',
  'This part is interesting. I learned some useful expressions from it.',
  'The video gives me a new perspective. I would like to discuss it more with my classmates.',
];

async function main() {
  const s = loadSession(HOME);
  const ui = await getUser(s);
  log(`账号：${ui ? `${ui.name} / ${ui.phone}` : '未知'}`);
  const courses = await listCourses(s);
  const entries = courseEntries(courses);
  const chosen = chooseTarget(entries, { link: LINK, pick: PICK, course: COURSE, home: HOME });
  if (!chosen.entry) {
    log(`${chosen.reason}：${LINK}`);
    log('候选教材：');
    log(describeEntries(chosen.candidates.length ? chosen.candidates : entries));
    log('\n用 --pick <序号> 指定要用的教材。');
    process.exit(2);
  }
  const e = chosen.entry;
  const course = { name: e.courseName, classId: e.classId };
  const res = { id: e.resId, strategyId: e.strategyId, instanceId: e.instanceId, name: e.book };
  const CID = res.instanceId;
  if (/^course-v3:/.test(CID) && !flag('allow-unsupported')) {
    log(`⚠️ 《${res.name}》是 ipublish 教程（course-v3）：播放器、进度与提交接口都和 v2 教程不同，当前不支持自动看视频。`);
    process.exit(2);
  }
  const CLASS = String(e.classId || '');
  if (chosen.source === 'link' || chosen.source === 'pick' || chosen.source === 'course') saveSelection(HOME, e, { source: chosen.source, link: LINK || undefined });
  log(`教材：${course.name} › ${res.name}（${chosen.reason}）`);

  const units = await unitStrategy(s, res);
  const groups = flattenGroups(await courseTree(s, CID));
  const state = {};
  for (const u of units) Object.assign(state, await unitProgress(s, CID, u.unitId));
  const done = g => { const st = state[g.id] && state[g.id].state; return !!(st && (st.pass === 1 || st.pass2 === 1)); };
  const isVideo = g => g.tab === 'video' || g.base === 'video-point-read';
  // 「看过就算」的其它组：文本 / 自评 / 讨论区。打开一次播放器页面，平台可能自己标记完成。
  // 选修（strategies.required=false）的组平台不翻 pass，所以默认只处理必修的；--view-all 连选修一起打开
  const isView = g => g.tab === 'text' || g.tab === 'check' || g.tab === 'discussion';
  const required = g => !!(state[g.id] && state[g.id].strategies && state[g.id].strategies.required);

  let plan = groups.filter(g => isVideo(g) || (VIEW && isView(g) && (flag('view-all') || required(g))));
  if (GROUPS) plan = groups.filter(g => GROUPS.has(g.id));
  else {
    if (!FORCE) plan = plan.filter(g => !done(g));
    if (UNIT_RE) plan = plan.filter(g => UNIT_RE.test(g.unitId) || UNIT_RE.test(g.unitName));
    if (LIMIT) plan = plan.slice(0, LIMIT);
  }
  log(`\n视频组 ${groups.filter(isVideo).length} 组${VIEW ? ` + 文本/自评/讨论区 ${groups.filter(isView).length} 组` : ''}，计划处理 ${plan.length} 组（${RATE} 倍速）`);
  if (DRY || !plan.length) { for (const g of plan) log(`  ${g.unitName} › ${g.name} [${g.tab}|${g.base}] ${g.id}`); return; }

  const { ver, spawned } = await ensureBrowser({ home: HOME, port: PORT, attach: flag('attach'), headless: flag('headless') });
  log(spawned ? `浏览器已启动：${ver.Browser}` : `复用已有调试浏览器：${ver.Browser}`);
  const { c } = await openPage(PORT, 'unipus');
  const results = [];
  let ssoTried = false;
  try {
    await c.send('Page.enable');
    await c.send('Page.addScriptToEvaluateOnNewDocument', { source: AUTOPLAY(RATE) });

    for (const [n, g] of plan.entries()) {
      const tag = `[${n + 1}/${plan.length}] ${g.unitName} › ${g.name} (${g.tab}|${g.base}) ${g.id}`;
      const url = `https://ucontent.unipus.cn/_explorationpc_default/pc.html?cid=${CLASS}&appid=116#/${CID}/courseware/${g.path.join('/')}`;
      const rec = { gid: g.id, unit: g.unitName, name: g.name, base: g.base, status: 'pending' };
      try {
        // 只改 hash 不会让播放器重新加载，所以先跳空白页再进目标组
        await c.send('Page.navigate', { url: 'about:blank' });
        await sleep(800);
        await c.send('Page.navigate', { url });
        const t0 = Date.now();
        const budget = isVideo(g) ? TIMEOUT : VIEW_TIMEOUT;
        let marked = false, endedAt = 0, sawMedia = false, nudged = 0, posted = false, postTries = 0, lastPost = 0;
        while (Date.now() - t0 < budget) {
          await sleep(3000);
          let href = '';
          try { href = await c.eval('location.href'); } catch { }
          if (/sso\.unipus\.cn/.test(href)) {
            if (USER && PASS && !ssoTried) {
              ssoTried = true;
              const r = await c.eval(`(${SSO_FILL})(${JSON.stringify(USER)}, ${JSON.stringify(PASS)})`);
              log(`   播放器要过 SSO 登录，自动填表：${r}`);
            } else if (!USER || !PASS) {
              if (!ssoTried) { ssoTried = true; log(`   播放器要过 SSO 登录：请在弹出的浏览器窗口里登录一次（等 ${LOGIN_WAIT / 1000}s），或加 --user/--pass 自动填`); }
              if (Date.now() - t0 > LOGIN_WAIT) throw new Error('SSO 登录超时');
            }
            continue;
          }
          const leafs = await unitProgress(s, CID, g.unitId);
          const st = leafs[g.id] && leafs[g.id].state;
          if (st && (st.pass === 1 || st.pass2 === 1)) { marked = true; break; }
          if (g.tab === 'discussion' && !posted && Date.now() - t0 > 8000 && Date.now() - lastPost > 10000 && postTries < 4) {
            lastPost = Date.now(); postTries++;
            try {
              const r = await c.eval(`(${POST_COMMENT})(${JSON.stringify(DISCUSSION_TEXTS[n % DISCUSSION_TEXTS.length])})`);
              if (r === 'posted') {
                posted = true;
                await sleep(1200);
                const cf = await c.eval(CONFIRM);
                log(`   已发表短评${cf === 'confirmed' ? '（并点了确认）' : ''}`);
              }
            } catch { }
          }
          let media = [];
          try { media = JSON.parse(await c.eval(MEDIA)); } catch { }
          if (media.length) sawMedia = true;
          const allEnded = media.length > 0 && media.every(m => m.ended);
          if (allEnded && !endedAt) endedAt = Date.now();
          if (media.length && media.every(m => m.paused && !m.ended) && ++nudged % 3 === 0) {
            try { await c.eval(NUDGE); } catch { }
          }
          if (endedAt && Date.now() - endedAt > 30000) break;   // 播完 30s 平台还没标记就不再等
          if (!media.length && Date.now() - t0 > 60000 && !sawMedia) {
            // 页面里没有媒体元素（可能在 iframe 里）：靠注入脚本自己播，这里只等进度
          }
        }
        rec.status = marked ? 'watched' : (sawMedia ? 'ended-unmarked' : 'opened-unmarked');
        log(`${tag} → ${marked ? '已看完并标记完成' : (sawMedia ? '播完但平台还没标记' : '打开过但平台还没标记')}`);
      } catch (e) {
        rec.status = 'failed'; rec.error = e.message;
        log(`${tag} → 失败：${e.message.slice(0, 160)}`);
      }
      results.push(rec);
      await sleep(1500);
    }
  } finally { c.close(); }

  const ok = results.filter(r => r.status === 'watched').length;
  log(`\n看完并标记 ${ok}/${results.length} 组`);
  const after = {};
  for (const u of units) Object.assign(after, await unitProgress(s, CID, u.unitId));
  const notDone = g => { const st = after[g.id] && after[g.id].state; return !(st && (st.pass === 1 || st.pass2 === 1)); };
  const reqNow = g => !!(after[g.id] && after[g.id].strategies && after[g.id].strategies.required);
  const scope = groups.filter(g => isVideo(g) || (VIEW && isView(g)));
  const leftReq = scope.filter(g => reqNow(g) && notDone(g));
  const leftOpt = scope.filter(g => !reqNow(g) && notDone(g));
  log(`必修未完成 ${leftReq.length} 组${leftOpt.length ? `，选修未完成 ${leftOpt.length} 组（平台对选修组不翻 pass，不影响课程进度）` : ''}`);
  for (const g of leftReq) log(`  ${g.unitName} › ${g.name} [${g.tab}|${g.base}] ${g.id}`);
}

main().catch(e => { console.error('运行失败：', e.message); process.exit(1); });

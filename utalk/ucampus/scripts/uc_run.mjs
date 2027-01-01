#!/usr/bin/env node
// U校园视听说教程 自动做题主流程
//
//   node scripts/uc_run.mjs --list                 # 课程 + 题型统计 + 待做清单
//   node scripts/uc_run.mjs --dry                  # 只出计划，不提交
//   node scripts/uc_run.mjs --all                  # 把所有未完成的组做掉
//   node scripts/uc_run.mjs --unit 74112ed2a002c50 # 只做某个单元（单元 id 或名字正则）
//   node scripts/uc_run.mjs --only single-choice,multichoice
//   node scripts/uc_run.mjs --groups 7374a4ea600251c,7190e54750124c9
//   node scripts/uc_run.mjs --export               # 不提交，把整本书的题目 + 公开答案 + 我的作答导出成答案库
//
//   node scripts/uc_run.mjs --link 'https://uai.unipus.cn/app/cmgt/course-management?tutorialName=新工科大学英语'   # 粘贴课程链接 → 选课 + 打印目录
//   node scripts/uc_run.mjs --pick 2             # 从候选里按序号 / instanceId 选一本
//   node scripts/uc_run.mjs --courses            # 只输出账号下的课程教材清单（JSON）
//
// 选项：--link <课程链接或教材名>  --pick <序号|instanceId>  --course <正则>  --clear-selection
//       --limit N  --force（含已完成的组）  --delay 秒  --pace 秒  --home <目录>  --out <目录>
//       --plan-json   只输出计划（JSON），给 Studio 用
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import {
  loadSession, getUser, listCourses, unitStrategy, courseTree, flattenGroups,
  unitProgress, groupContent, revealedAnswers, submitGroup, markGroup, userModule, parseBig, decrypt,
} from './uc_api.mjs';
import { courseEntries, chooseTarget, saveSelection, clearSelection, describeEntries } from './uc_link.mjs';

const args = process.argv.slice(2);
const flag = n => args.includes(`--${n}`);
const opt = (n, d) => { const i = args.indexOf(`--${n}`); return i >= 0 && args[i + 1] && !args[i + 1].startsWith('--') ? args[i + 1] : d; };
const HOME = path.resolve(opt('home', process.env.UC_HOME || path.join(os.homedir(), '.ucampus-autorun')));
const OUT = path.resolve(opt('out', process.env.UC_OUT || path.join(HOME, 'out')));
const LINK = opt('link', '');
const PICK = opt('pick', '');
const COURSE = opt('course', '');
// 只贴了链接、没给任何执行参数 → 只拉目录，不做题
const RUN_FLAGS = ['all', 'dry', 'limit', 'unit', 'only', 'groups', 'export', 'force', 'plan-json', 'list', 'courses', 'delay', 'pace'];
const LIST_ONLY = !!LINK && !RUN_FLAGS.some(flag);
const UNIT_RE = opt('unit', '') ? new RegExp(opt('unit', ''), 'i') : null;
const ONLY = opt('only', '') ? new RegExp(opt('only', '').split(',').map(x => x.trim()).filter(Boolean).join('|'), 'i') : null;
const GROUPS = opt('groups', '') ? new Set(opt('groups', '').split(',').map(x => x.trim()).filter(Boolean)) : null;
const LIMIT = Number(opt('limit', 0));
const DELAY = Number(opt('delay', 6)) * 1000;
const PACE = Number(opt('pace', 3)) * 1000;
const FORCE = flag('force');
const DRY = flag('dry');
const PLAN_JSON = flag('plan-json');
const EXPORT = flag('export');

const sleep = ms => new Promise(r => setTimeout(r, ms));
const log = PLAN_JSON ? () => { } : (...a) => console.log(...a);
const strip = h => String(h ?? '').replace(/<br\s*\/?>/gi, ' ').replace(/<[^>]+>/g, ' ').replace(/&nbsp;/g, ' ').replace(/&amp;/g, '&').replace(/&quot;/g, '"').replace(/&#39;/g, "'").replace(/\s+/g, ' ').trim();

const OBJ = new Set(['singlechoice', 'multichoice', 'dropdownSelection', 'sequence']);
const VOICE = new Set(['record', 'role-play', 'video-dub', 'ai-spoken', 'oral-personal-state']);
const MARK_BASES = new Set(['video-point-read', 'text-learn', 'exit-ticket']);
const GENERIC_TEXT = 'It is a very interesting topic. I have learned a lot from it.';
const DISCUSSION_TEXT = 'It is a great topic. I really enjoy the video and have learned a lot from it.';

const kidType = (item, kid) => kid.replyType || item.content.replyType || kid.type || item.content.type || '';
const pool = (item, kid) => ((kid.options && kid.options.length) ? kid.options : (item.content.options || []));
// 小题文本：题干 → 判分规则里的句子 → 音频文件名（朗读题要读的就是它）→ 解析里的中文释义
const kidText = kid => {
  const direct = strip(kid.quesText || '') || (kid.rule && strip(kid.rule.text));
  if (direct) return direct;
  const cs = kid.contents || [];
  const name = cs.map(x => String(x.name || '').replace(/\.(mp3|mp4|wav|m4a)$/i, '').trim()).find(Boolean);
  if (name) return name;
  const gloss = cs.flatMap(x => (x.explanations || []).map(e => strip(e.text))).find(Boolean);
  return gloss || '';
};

// scoop 填空题：从题干里挖出每个空的示例词（(e.g. a / b)），没有就退回占位
function scoopHints(item, n) {
  const texts = (item.content.contents || []).map(c => strip(c.text)).join(' ');
  const parts = texts.split(/____\s*\d+\s*____/);
  const hints = [];
  for (let i = 1; i < parts.length && hints.length < n; i++) {
    const seg = parts[i] || '';
    const m = seg.match(/\((?:e\.?g\.?|for example)?\s*([^)]{1,80})\)/i);
    hints.push(m ? m[1].split(/[\/、,]/).map(x => x.trim()).filter(Boolean)[0] : '');
  }
  while (hints.length < n) hints.push('');
  return hints.map(h => h || 'ok');
}

function guessValue(item, kid, i) {
  const t = kidType(item, kid);
  const p = pool(item, kid);
  if (OBJ.has(t)) return [p.length ? p[i % p.length].value : 'A'];
  if (t === 'multiFileUpload') return [];
  if (t === 'discussion') return [DISCUSSION_TEXT];
  if (VOICE.has(t)) return [];
  if (t === 'fillblank') return [scoopHints(item, (item.content.children || []).length)[i] || 'ok'];
  return [GENERIC_TEXT];
}

function finalValue(item, kid, i, revealedKid, hint) {
  const t = kidType(item, kid);
  const ans = (revealedKid && revealedKid.answers) || [];
  if (ans.length) return { value: ans.map(String), mode: 'objective' };
  const ref = revealedKid && revealedKid.analysis ? strip(revealedKid.analysis) : '';
  if (ref) return { value: [ref], mode: 'reference' };
  if (OBJ.has(t)) {
    // 平台没公开答案的「主观选择题」（判分规则是 subjective）：填第一个选项，别塞英文句子
    const p = pool(item, kid);
    return { value: [p.length ? p[i % p.length].value : 'A'], mode: 'guess' };
  }
  if (t === 'fillblank') return { value: [hint || 'ok'], mode: 'hint' };
  if (t === 'discussion') return { value: [DISCUSSION_TEXT], mode: 'comment' };
  if (VOICE.has(t) || t === 'multiFileUpload') return { value: [], mode: 'skipped' };
  return { value: [GENERIC_TEXT], mode: 'generic' };
}

async function submitSafe(s, cid, gid, body) {
  for (let i = 0; i < 5; i++) {
    try { return await submitGroup(s, cid, gid, body); }
    catch (e) {
      if (!/600001|频繁/.test(e.message)) throw e;
      const wait = 60 * (i + 1);
      log(`   ⏳ 平台限流，${wait}s 后重试`);
      await sleep(wait * 1000);
    }
  }
  throw new Error('限流重试次数用尽');
}

async function markSafe(s, cid, gid) {
  for (let i = 0; i < 5; i++) {
    try { return await markGroup(s, cid, gid); }
    catch (e) {
      if (!/600001|频繁/.test(e.message)) throw e;
      const wait = 60 * (i + 1);
      log(`   ⏳ 平台限流，${wait}s 后重试`);
      await sleep(wait * 1000);
    }
  }
  throw new Error('限流重试次数用尽');
}

function buildBody(items, publish, valueFor) {
  const quesDatas = [], judges = [], isCompleted = [];
  for (const it of items) {
    const kids = it.content.children || [];
    // role-play 整个对话只算一题（按行提交会报「题目数量不匹配」）；没有题目的子项也要带上 quesDatas
    const rolePlay = it.content.replyType === 'role-play';
    const slots = rolePlay ? [kids[0] || {}] : kids;
    const vals = slots.map((k, i) => valueFor(it, k, i));
    const ans = { value: [], children: vals.map(v => ({ value: v, isDone: true })), progress: {}, record: { url: '' } };
    quesDatas.push({ instanceId: String(it.id), answer: JSON.stringify(ans), context: JSON.stringify({ state: 'submitted' }), contextVersion: 1, answerVersion: 2 });
    slots.forEach((k, i) => {
      judges.push({ value: vals[i].join(','), question_type: rolePlay ? it.content.type : k.type, reply_type: rolePlay ? it.content.replyType : k.replyType, versions: { course: publish, group: 1, template: 1, answer: 3, content: 0 }, payloads: [] });
      isCompleted.push(true);
    });
  }
  return { quesDatas, isCompleted, thirdPartyJudges: JSON.stringify(judges), submitType: 1, hideLoading: false, associationGroupId: '' };
}

const parseReveal = (arr, k) => {
  const out = new Map();
  for (const r of arr || []) {
    let a = {}, an = {};
    try { a = r.answer ? JSON.parse(r.answer) : {}; } catch { }
    try { an = r.analysis ? JSON.parse(r.analysis) : {}; } catch { }
    out.set(String(r.id), { answers: a.children || [], analysis: an.children || [] });
  }
  return out;
};

// 已存作答：先从 -review-version 拿 $ref 里的版本号，再读 <gid>-<version> 的分数与我的答案
async function moduleState(s, cid, gid) {
  const rv = await userModule(s, cid, gid, 'review-version');
  const ref = rv && rv.data && rv.data.state && rv.data.state.state && rv.data.state.state.$ref;
  if (!ref) return null;
  const ver = String(ref).slice(String(gid).length + 1);
  const st = await userModule(s, cid, gid, ver);
  const ext = st && st.data && st.data.state && st.data.state.__EXTEND_DATA__;
  if (!ext) return null;
  const info = (ext.__SUBMIT_INFO__ || {}).state || {};
  return { score_pct: info.score_pct ?? null, score_avg: info.score_avg ?? null, state: info.state ?? null, answerList: (ext.__SUMMARY__ || {}).answerList || null };
}

async function main() {
  const s = loadSession(HOME);
  const ui = await getUser(s);
  log(`账号：${ui ? `${ui.name} / ${ui.phone} / ${ui.schName || ui.school}` : '未知'}`);

  const courses = await listCourses(s);
  const entries = courseEntries(courses);
  const account = ui ? { name: ui.name, phone: ui.phone, school: ui.schName || ui.school } : null;
  if (flag('clear-selection')) { clearSelection(HOME); log('已清除课程记忆'); }
  if (flag('courses')) {
    process.stdout.write(JSON.stringify({ ok: true, account, courses: entries }) + '\n');
    return;
  }
  if (flag('list')) { log('\n课程：'); log(describeEntries(entries)); }
  const chosen = chooseTarget(entries, { link: LINK, pick: PICK, course: COURSE, home: HOME });
  if (!chosen.entry) {
    const list = chosen.candidates.length ? chosen.candidates : entries;
    if (PLAN_JSON) {
      process.stdout.write(JSON.stringify({ ok: false, error: `${chosen.reason}：${LINK}`, candidates: list.map(x => ({ ...(x.entry || x), score: x.score || 0, why: x.why || '' })) }) + '\n');
      return;
    }
    log(`\n${chosen.reason}：${LINK}`);
    log('候选教材：');
    log(describeEntries(list));
    log('\n用 --pick <序号> 指定要用的教材。');
    process.exit(2);
  }
  const e = chosen.entry;
  const course = { id: e.courseId, name: e.courseName, classId: e.classId, className: e.className };
  const res = { id: e.resId, strategyId: e.strategyId, instanceId: e.instanceId, name: e.book };
  const CID = res.instanceId;
  // ipublish 教程（course-v3，如「新工科大学英语」）：ucontent 的提交接口不认它（110004「教程类型异常」），
  // 改走 uc_ipub.mjs —— 驱动官方播放器界面提交（写接口带签名，不能直接调）
  const IPUB = /^course-v3:/.test(CID);
  if (IPUB) log('ipublish 教程（course-v3）：走播放器界面作答');
  if (chosen.source === 'link' || chosen.source === 'pick' || chosen.source === 'course') saveSelection(HOME, e, { source: chosen.source, link: LINK || undefined });
  log(`教材：${course.name} › ${res.name}（${chosen.reason}）`);

  const units = await unitStrategy(s, res);
  const tree = await courseTree(s, CID);
  const groups = flattenGroups(tree);
  const state = {};
  for (const u of units) Object.assign(state, await unitProgress(s, CID, u.unitId));

  const done = g => { const st = state[g.id] && state[g.id].state; return !!(st && (st.pass === 1 || st.pass2 === 1)); };
  const stat = {};
  for (const g of groups) {
    const k = `${g.tab} | ${g.base}`;
    stat[k] = stat[k] || { total: 0, done: 0, todo: 0 };
    stat[k].total++; done(g) ? stat[k].done++ : stat[k].todo++;
  }
  log(`\n题型统计（共 ${groups.length} 组）`);
  for (const [k, v] of Object.entries(stat).sort((a, b) => b[1].total - a[1].total)) log(`  ${k.padEnd(44)} 总 ${String(v.total).padStart(3)}  已做 ${String(v.done).padStart(3)}  待做 ${String(v.todo).padStart(3)}`);

  if (LIST_ONLY || flag('list')) {
    log(`\n目录：${course.name} › ${res.name}`);
    for (const u of units) {
      const gs = groups.filter(g => g.unitId === u.unitId);
      log(`  ${u.unitName}（${gs.length} 组，待做 ${gs.filter(g => !done(g)).length}）`);
      for (const g of gs) log(`    ${done(g) ? '✓' : '·'} ${g.name} [${g.tab}|${g.base}] ${g.id}`);
    }
  }
  if (LIST_ONLY) return;

  if (PLAN_JSON) {
    const planOut = {
      ok: true,
      account,
      course: course.name, book: res.name, courseInstanceId: CID,
      classId: e.classId, courseId: e.courseId, resourceId: e.resourceId, strategyId: e.strategyId,
      selection: { source: chosen.source, reason: chosen.reason, link: LINK || null },
      unsupported: false, engine: IPUB ? 'ipub' : 'v2', warning: null,
      courses: entries.map(x => ({ ...x, selected: x.instanceId === CID })),
      total: groups.length, todo: groups.filter(g => !done(g)).length,
      stats: Object.entries(stat).map(([k, v]) => ({ type: k, ...v })).sort((a, b) => b.total - a.total),
      units: units.map(u => ({
        id: u.unitId, name: u.unitName,
        groups: groups.filter(g => g.unitId === u.unitId).map(g => ({ gid: g.id, name: g.name, tab: g.tab, base: g.base, done: done(g) })),
      })),
    };
    fs.mkdirSync(OUT, { recursive: true });
    fs.writeFileSync(path.join(OUT, 'plan.json'), JSON.stringify(planOut, null, 1));
    process.stdout.write(JSON.stringify(planOut) + '\n');
    return;
  }

  if (EXPORT) {
    let list = groups;
    if (UNIT_RE) list = list.filter(g => UNIT_RE.test(g.unitId) || UNIT_RE.test(g.unitName));
    if (ONLY) list = list.filter(g => ONLY.test(g.base) || ONLY.test(g.tab));
    if (GROUPS) list = list.filter(g => GROUPS.has(g.id));
    if (LIMIT) list = list.slice(0, LIMIT);
    fs.mkdirSync(OUT, { recursive: true });
    const results = [];
    for (const [n, g] of list.entries()) {
      const rec = { gid: g.id, unit: g.unitName, unitId: g.unitId, name: g.name, tab: g.tab, base: g.base, path: g.path, status: done(g) ? 'done' : 'todo', score: null, items: [] };
      try {
        const c = await groupContent(s, CID, g.id);
        const items = c.items.map(it => ({ ...it, content: typeof it.content === 'string' ? parseBig(it.content) : it.content }));
        const kidsTotal = items.reduce((a, it) => a + ((it.content.children || []).length), 0);
        if (items.length && kidsTotal) {
          const reveal = parseReveal(await revealedAnswers(s, CID, g.id), c.k);
          const mod = await moduleState(s, CID, g.id);
          if (mod && mod.score_pct !== null) rec.score = mod.score_pct;
          let flat = 0;
          for (const it of items) {
            const kids = it.content.children || [];
            const r = reveal.get(String(it.id)) || { answers: [], analysis: [] };
            rec.items.push({
              id: String(it.id), quesId: it.quesId, type: it.content.replyType || it.content.type,
              passage: strip(((it.content.contents || []).find(x => x.text) || {}).text || '').slice(0, 600),
              questions: kids.map((k, i) => {
                const al = mod && mod.answerList ? mod.answerList[String(flat + i)] : null;
                const raw = al && al.student_answer ? al.student_answer.answers : undefined;
                return {
                  text: kidText(k),
                  options: pool(it, k).map(o => ({ value: o.value, text: strip(o.text) })),
                  answer: ((r.answers[i] || {}).answers || []).map(String),
                  reference: strip(((r.analysis[i] || {}).analysis) || ''),
                  ours: Array.isArray(raw) ? raw.map(String) : (raw === undefined || raw === null ? [] : [String(raw)]),
                  right: al ? al.right ?? null : null,
                };
              }),
            });
            flat += kids.length;
          }
        } else { rec.status = 'marked'; }
      } catch (e) { rec.status = 'error'; rec.error = e.message; }
      results.push(rec);
      if ((n + 1) % 20 === 0 || n + 1 === list.length) log(`  导出 ${n + 1}/${list.length}`);
    }
    const now = new Date().toISOString();
    const answers = { generatedAt: now, mode: 'export', account: ui ? { name: ui.name, phone: ui.phone } : null, course: course.name, book: res.name, courseInstanceId: CID, groups: results };
    fs.writeFileSync(path.join(OUT, 'answers.json'), JSON.stringify(answers, null, 1));
    fs.writeFileSync(path.join(OUT, 'answers.md'), toMarkdown(answers));
    fs.writeFileSync(path.join(OUT, 'result.json'), JSON.stringify({ finishedAt: now, mode: 'export', total: list.length, ok: results.filter(r => r.status !== 'error').length, failed: results.filter(r => r.status === 'error').length, out: OUT }, null, 1));
    log(`\n导出 ${list.length} 组 → ${path.join(OUT, 'answers.md')}`);
    return;
  }

  let plan = groups.filter(g => (FORCE || !done(g)));
  if (UNIT_RE) plan = plan.filter(g => UNIT_RE.test(g.unitId) || UNIT_RE.test(g.unitName));
  if (ONLY) plan = plan.filter(g => ONLY.test(g.base) || ONLY.test(g.tab));
  if (GROUPS) plan = groups.filter(g => GROUPS.has(g.id));
  if (LIMIT) plan = plan.slice(0, LIMIT);
  log(`\n计划处理 ${plan.length} 组${DRY ? '（--dry 不提交）' : ''}`);
  if (flag('list') || DRY) {
    for (const g of plan) log(`  ${g.unitName} › ${g.name} [${g.tab}|${g.base}] ${g.id}`);
    if (flag('list') && !DRY) return;
  }
  if (DRY || !plan.length) return;
  if (IPUB) {
    const { runIpub } = await import('./uc_ipub.mjs');
    const res = await runIpub({
      home: HOME, port: opt('port', process.env.UC_CDP_PORT || '9333'), attach: flag('attach'), headless: flag('headless'),
      limit: LIMIT, groups: GROUPS, dry: DRY, delay: DELAY, log,
    });
    fs.mkdirSync(OUT, { recursive: true });
    fs.writeFileSync(path.join(OUT, 'result.json'), JSON.stringify({ finishedAt: new Date().toISOString(), engine: 'ipub', total: res.length, groups: res }, null, 1));
    log(`\n完成 ${res.length} 组`);
    return;
  }

  fs.mkdirSync(OUT, { recursive: true });
  const results = [];
  let okN = 0, failN = 0;

  for (const [n, g] of plan.entries()) {
    const tag = `[${n + 1}/${plan.length}] ${g.unitName} › ${g.name} (${g.tab}|${g.base}) ${g.id}`;
    const rec = { gid: g.id, unit: g.unitName, unitId: g.unitId, name: g.name, tab: g.tab, base: g.base, path: g.path, status: 'pending', score: null, items: [] };
    try {
      if (MARK_BASES.has(g.base) || g.tab === 'video' || g.tab === 'text' || g.tab === 'check') {
        await markSafe(s, CID, g.id);
        rec.status = 'marked';
        log(`${tag} → 标记已学`);
      } else {
        const c = await groupContent(s, CID, g.id);
        const items = c.items.map(it => ({ ...it, content: typeof it.content === 'string' ? parseBig(it.content) : it.content }));
        const kidsTotal = items.reduce((a, it) => a + ((it.content.children || []).length), 0);
        if (!items.length || !kidsTotal) {
          await markSafe(s, CID, g.id);
          rec.status = 'marked';
          log(`${tag} → 无题目标记已学`);
        } else {
          const hints = new Map(items.map(it => [String(it.id), scoopHints(it, (it.content.children || []).length)]));
          // 第一轮：先看有没有已公开的答案，没有就瞎猜一次把答案逼出来
          let reveal = parseReveal(await revealedAnswers(s, CID, g.id), c.k);
          const needGuess = items.some(it => (it.content.children || []).some((k, i) => {
            const r = reveal.get(String(it.id));
            const t = kidType(it, k);
            const a = r && r.answers[i] && r.answers[i].answers;
            const ref = r && r.analysis[i] && r.analysis[i].analysis;
            if (OBJ.has(t)) return !(a && a.length);
            if (t === 'text-area' || t === 'fillblank') return !(a && a.length) && !ref;   // 主观题也要先提交一次才公开范文
            return false;
          }));
          let data;
          if (needGuess) {
            data = await submitSafe(s, CID, g.id, buildBody(items, c.publish, (it, k, i) => guessValue(it, k, i)));
            reveal = parseReveal(data.analysis ? decrypt(data.analysis, c.k) : await revealedAnswers(s, CID, g.id), c.k);
            await sleep(PACE);
          }
          // 第二轮：按公开答案 / 解析范文重提
          const body = buildBody(items, c.publish, (it, k, i) => {
            const r = reveal.get(String(it.id)) || { answers: [], analysis: [] };
            return finalValue(it, k, i, { answers: (r.answers[i] || {}).answers, analysis: (r.analysis[i] || {}).analysis }, (hints.get(String(it.id)) || [])[i]).value;
          });
          data = await submitSafe(s, CID, g.id, body);
          const st = data.state || {};
          rec.score = st.score_pct ?? null;
          rec.status = st.state === 1 ? 'done' : 'submitted';
          const final = parseReveal(data.analysis ? decrypt(data.analysis, c.k) : null, c.k);
          for (const it of items) {
            const kids = it.content.children || [];
            const r = final.get(String(it.id)) || reveal.get(String(it.id)) || { answers: [], analysis: [] };
            const mine = body.quesDatas.find(q => q.instanceId === String(it.id));
            const mineKids = mine ? JSON.parse(mine.answer).children : [];
            rec.items.push({
              id: String(it.id), quesId: it.quesId, type: it.content.replyType || it.content.type,
              passage: strip(((it.content.contents || []).find(x => x.text) || {}).text || '').slice(0, 600),
              questions: kids.map((k, i) => ({
                text: kidText(k),
                options: pool(it, k).map(o => ({ value: o.value, text: strip(o.text) })),
                answer: ((r.answers[i] || {}).answers || []).map(String),
                reference: strip(((r.analysis[i] || {}).analysis) || ''),
                ours: (mineKids[i] || mineKids[0] || {}).value || [],
              })),
            });
          }
          const modes = new Set();
          for (const it of items) (it.content.children || []).forEach((k, i) => {
            const r = final.get(String(it.id)) || reveal.get(String(it.id)) || { answers: [], analysis: [] };
            modes.add(finalValue(it, k, i, { answers: (r.answers[i] || {}).answers, analysis: (r.analysis[i] || {}).analysis }, (hints.get(String(it.id)) || [])[i]).mode);
          });
          rec.modes = [...modes];
          log(`${tag} → ${rec.status} 得分 ${rec.score === null ? '-' : Math.round(rec.score * 100)}% [${rec.modes.join(',')}]`);
        }
      }
      okN++;
    } catch (e) {
      rec.status = 'failed'; rec.error = e.message;
      failN++;
      log(`${tag} → 失败：${e.message.slice(0, 200)}`);
    }
    results.push(rec);
    if (DELAY) await sleep(DELAY);
  }

  const now = new Date().toISOString();
  const answers = { generatedAt: now, account: ui ? { name: ui.name, phone: ui.phone } : null, course: course.name, book: res.name, courseInstanceId: CID, groups: results };
  fs.writeFileSync(path.join(OUT, 'answers.json'), JSON.stringify(answers, null, 1));
  fs.writeFileSync(path.join(OUT, 'answers.md'), toMarkdown(answers));
  fs.writeFileSync(path.join(OUT, 'result.json'), JSON.stringify({ finishedAt: now, total: plan.length, ok: okN, failed: failN, out: OUT }, null, 1));
  log(`\n完成 ${okN}/${plan.length}，失败 ${failN}；答案库：${path.join(OUT, 'answers.md')}`);

  const after = {};
  for (const u of units) Object.assign(after, await unitProgress(s, CID, u.unitId));
  const left = groups.filter(g => !(after[g.id] && after[g.id].state && (after[g.id].state.pass === 1 || after[g.id].state.pass2 === 1)));
  log(`剩余未完成 ${left.length} 组`);
  if (left.length) {
    const by = {};
    for (const g of left) by[`${g.tab}|${g.base}`] = (by[`${g.tab}|${g.base}`] || 0) + 1;
    for (const [k, v] of Object.entries(by).sort((a, b) => b[1] - a[1])) log(`  ${k.padEnd(44)} ${v}`);
  }
}

function toMarkdown(a) {
  const scored = a.groups.filter(g => g.score !== null && g.score !== undefined);
  const avg = scored.length ? Math.round(scored.reduce((x, g) => x + g.score, 0) / scored.length * 100) : null;
  const L = [
    `# ${a.book} · ${a.mode === 'export' ? '答案库（导出）' : '自动做题答案库'}`, '',
    `- 课程：${a.course}`,
    `- 生成时间：${a.generatedAt}`,
    `- 账号：${a.account ? a.account.name : '-'}`,
    `- 组数：${a.groups.length}${avg !== null ? ` · 有分组的平均得分 ${avg}%` : ''}`, '',
  ];
  let unit = '';
  for (const g of a.groups) {
    if (g.unit !== unit) { unit = g.unit; L.push(`\n## ${unit}`, ''); }
    const sc = g.score === null || g.score === undefined ? '' : ` 得分 ${Math.round(g.score * 100)}%`;
    const st = g.status === 'todo' ? '  （未做）' : (g.status === 'error' ? `  （读取失败：${g.error || ''}）` : (g.status === 'marked' ? '  （无题目，已标记）' : ''));
    L.push(`### ${g.name}  \`${g.base}\`${sc}${st}`);
    for (const it of g.items) {
      if (it.passage) L.push('', `> ${it.passage}`);
      it.questions.forEach((q, i) => {
        const ours = Array.isArray(q.ours) ? q.ours : [];
        const ans = q.answer.length ? q.answer.join(' / ') : (q.reference || (ours.length ? ours.join(' / ') : '（无标准答案）'));
        const num = /^\s*\d+\s*[.、)）]/.test(q.text || '') ? '' : `${i + 1}. `;
        L.push(`${num}${q.text || '(题干见原文)'} → **${ans}**`);
        if (q.options.length) L.push(`   - 选项：${q.options.map(o => `${o.value}. ${o.text}`).join(' | ')}`);
        if (ours.length && q.answer.length && ours.join(',') !== q.answer.join(',')) L.push(`   - 我的答案：${ours.join(' / ')}`);
      });
    }
    L.push('');
  }
  return L.join('\n');
}

main().catch(e => { console.error('运行失败：', e.message); process.exit(1); });

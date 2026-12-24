#!/usr/bin/env node
// U校园 课程链接解析 + 选课 + 选择记忆
//
// 粘贴的链接只要带得出「教材名 / 班级号 / 课程实例」其中之一，就能定位到账号下的具体某本教材：
//   https://uai.unipus.cn/app/cmgt/course-management?tutorialName=新工科大学英语
//   https://ucontent.unipus.cn/_explorationpc_default/pc.html?cid=<classId>&appid=116#/<instanceId>/courseware/<unit>/<group>
//   也接受直接粘贴教材名 / 课程名
//
// 平台接口 getCourseListByStudent 不认 tutorialName（带上参数返回结果一样），所以名称匹配在本地做：
// 归一化（去空格、全角括号、版本与册次尾巴）后按「完全一致 > 包含 > 字符重合」打分，同分视为歧义，交给人挑。
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

export const selectionFile = home => path.join(home, 'selection.json');

// 课程列表 → 扁平的「一门课的一本教材」条目
export function courseEntries(courses) {
  const out = [];
  for (const c of courses || []) {
    for (const r of c.courseResourceList || []) {
      out.push({
        courseId: c.id,
        classId: String(c.classId ?? ''),
        courseName: String(c.name ?? ''),
        className: String(c.className ?? ''),
        gradeName: String(c.gradeName ?? ''),
        resId: r.id ?? '',
        resourceId: r.resourceId ?? '',
        instanceId: String(r.instanceId ?? ''),
        strategyId: r.strategyId ?? '',
        book: String(r.name ?? ''),
        finished: Number(r.finishPointNum ?? 0),
        total: Number(r.totalPointNum ?? 0),
      });
    }
  }
  return out;
}

const HALF = { '（': '(', '）': ')', '［': '[', '］': ']', '：': ':', '，': ',', '　': '' };
export const norm = s => String(s ?? '')
  .replace(/[（）［］：，　]/g, m => HALF[m] ?? m)
  .toLowerCase()
  .replace(/\s+/g, '')
  .replace(/[()\[\]【】·・\-—_.,:;'"“”‘’!！?？/\\|+]+/g, '');

// 一本教材拿来比对的名字：原名 + 去掉版本 / 册次 / 教程尾巴的系列名
export function nameVariants(e) {
  const out = new Set();
  for (const raw of [e.book, e.courseName, e.className]) {
    const n = norm(raw);
    if (!n) continue;
    out.add(n);
    const base = n
      .replace(/第[一二三四五六七八九十0-9]+版/g, '')
      .replace(/(?:读写|视听说|综合|听说|口语|写作|翻译|阅读|精读|泛读)?教程[一二三四五六七八九十0-9]+$/g, '')
      .replace(/第[一二三四五六七八九十0-9]+册$/g, '')
      .replace(/[0-9]+$/g, '');
    if (base.length >= 2) out.add(base);
  }
  return [...out];
}

// 解析粘贴进来的链接（或纯名字）
export function parseCourseLink(input) {
  const raw = String(input ?? '').trim();
  if (!raw) throw new Error('链接是空的');
  const out = { raw, kind: 'name', tutorialName: '', courseId: '', classId: '', instanceId: '', resourceId: '', groupPath: [] };
  if (!/^[a-z][a-z0-9+.-]*:\/\//i.test(raw) && !raw.startsWith('/')) {
    out.tutorialName = raw;                       // 直接粘贴的教材名 / 课程名
    return out;
  }
  let u;
  try { u = new URL(raw, 'https://uai.unipus.cn'); }
  catch { throw new Error('链接格式不对：' + raw.slice(0, 80)); }
  const params = new URLSearchParams(u.search);
  const hash = (u.hash || '').replace(/^#/, '');
  const qi = hash.indexOf('?');
  const hashPath = qi >= 0 ? hash.slice(0, qi) : hash;
  if (qi >= 0) for (const [k, v] of new URLSearchParams(hash.slice(qi + 1))) params.append(k, v);
  const pick = (...names) => {
    for (const n of names) { const v = params.get(n); if (v && v.trim()) return v.trim(); }
    return '';
  };
  out.tutorialName = pick('tutorialName', 'tutorialname', 'tutorial', 'bookName', 'textbookName', 'courseName', 'name');
  out.courseId = pick('courseId', 'courseid', 'course_id');
  out.classId = pick('classId', 'classid', 'class_id', 'cid');
  out.instanceId = pick('instanceId', 'instanceid', 'instance');
  out.resourceId = pick('resourceId', 'resourceid');
  if (/^course[-:]/.test(out.classId)) { out.instanceId = out.instanceId || out.classId; out.classId = ''; }
  // 播放器地址的 hash：#/<instanceId>/courseware/<unit>/<group>
  const segs = hashPath.split('/').filter(Boolean).map(s => { try { return decodeURIComponent(s); } catch { return s; } });
  if (segs.length) {
    if (!out.instanceId && /^course[-:]/.test(segs[0])) out.instanceId = segs[0];
    const ci = segs.indexOf('courseware');
    if (ci >= 0) out.groupPath = segs.slice(ci + 1);
  }
  out.kind = out.instanceId || out.resourceId ? 'id' : (out.classId || out.courseId) ? 'class' : (out.tutorialName ? 'name' : 'unknown');
  return out;
}

function scoreName(q, variants) {
  const nq = norm(q);
  if (!nq) return null;
  let best = null;
  for (const v of variants) {
    let hit = null;
    if (v === nq) hit = { score: 100, why: '名称完全一致' };
    else if (v.includes(nq)) hit = { score: 70 + Math.min(20, nq.length * 2), why: '教材名包含链接里的名称' };
    else if (v.length >= 3 && nq.includes(v)) hit = { score: 60 + Math.min(20, v.length * 2), why: '链接里的名称包含教材名' };
    if (hit && (!best || hit.score > best.score)) best = hit;
  }
  if (best) return best;
  // 泛称（「大学英语」之类）：字符重合度够高才认
  const chars = [...new Set([...nq])];
  const hitN = chars.filter(ch => variants.some(v => v.includes(ch))).length;
  const ratio = hitN / chars.length;
  if (nq.length >= 3 && ratio >= 0.8) return { score: 30 + Math.round(ratio * 10), why: '名称字符高度重合' };
  return null;
}

function scoreIds(p, e) {
  if (p.instanceId && p.instanceId === e.instanceId) return { score: 200, why: '课程实例一致' };
  if (p.resourceId && p.resourceId === e.resourceId) return { score: 190, why: '教材资源一致' };
  if (p.classId && String(p.classId) === String(e.classId)) return { score: 150, why: '班级一致' };
  if (p.courseId && String(p.courseId) === String(e.courseId)) return { score: 140, why: '课程号一致' };
  return null;
}

// 链接 → 排序后的候选（分数 > 0 的才返回）
export function rankEntries(parsed, entries) {
  const ranked = [];
  for (const e of entries) {
    const byId = scoreIds(parsed, e);
    const byName = parsed.tutorialName ? scoreName(parsed.tutorialName, nameVariants(e)) : null;
    const top = byId && (!byName || byId.score >= byName.score) ? byId : byName;
    if (!top) continue;
    ranked.push({ entry: e, score: top.score + (byId && byName ? 5 : 0), why: byId && byName ? byId.why + ' + ' + byName.why : top.why });
  }
  return ranked.sort((a, b) => b.score - a.score);
}

// 选课：--pick（序号 / instanceId）优先，其次链接，其次 --course 正则，其次上次的记忆，最后默认「视听说」
export function chooseTarget(entries, { link = '', pick = '', course = '', home = '' } = {}) {
  if (!entries.length) throw new Error('账号下没有课程');
  if (pick) {
    const e = entries.find(x => x.instanceId === pick || String(x.resourceId) === String(pick) || String(x.courseId) === String(pick))
      || entries[Number(pick) - 1];
    if (!e) throw new Error(`--pick ${pick} 对不上任何课程（共 ${entries.length} 本教材）`);
    return { entry: e, source: 'pick', reason: '手动指定', candidates: [] };
  }
  if (link) {
    const parsed = parseCourseLink(link);
    if (parsed.kind === 'unknown') throw new Error('链接里没有课程信息（需要 tutorialName / cid / courseId / instanceId 之一）');
    const ranked = rankEntries(parsed, entries);
    if (!ranked.length) return { entry: null, source: 'link', reason: '没匹配上', candidates: entries, parsed };   // 全部列出来让人挑
    if (ranked.length > 1 && ranked[1].score === ranked[0].score) return { entry: null, source: 'link', reason: '匹配到多本', candidates: ranked.slice(0, 8), parsed };
    return { entry: ranked[0].entry, source: 'link', reason: ranked[0].why, candidates: ranked.slice(1, 4), parsed };
  }
  if (course) {
    const re = new RegExp(course, 'i');
    const hit = entries.filter(e => re.test(e.book) || re.test(e.courseName));
    if (!hit.length) throw new Error(`--course ${course} 没有匹配到教材`);
    return { entry: hit[0], source: 'course', reason: '按 --course 匹配', candidates: hit.slice(1, 4) };
  }
  const saved = home ? loadSelection(home) : null;
  if (saved) {
    const e = entries.find(x => x.instanceId === saved.instanceId);
    if (e) return { entry: e, source: 'saved', reason: '沿用上次选的教材', candidates: [] };
  }
  const hit = entries.find(x => /视听说/.test(x.book)) || entries[0];
  return { entry: hit, source: 'default', reason: '默认选「视听说」', candidates: [] };
}

export function loadSelection(home) {
  const f = selectionFile(home);
  if (!fs.existsSync(f)) return null;
  try { return JSON.parse(fs.readFileSync(f, 'utf8')); } catch { return null; }
}

export function saveSelection(home, entry, extra = {}) {
  if (!home || !entry) return null;
  const sel = {
    instanceId: entry.instanceId, resourceId: entry.resourceId, courseId: entry.courseId, classId: entry.classId,
    courseName: entry.courseName, book: entry.book, savedAt: new Date().toISOString(), ...extra,
  };
  try {
    fs.mkdirSync(home, { recursive: true });
    fs.writeFileSync(selectionFile(home), JSON.stringify(sel, null, 1));
  } catch { /* 记不住不影响本次运行 */ }
  return sel;
}

export function clearSelection(home) {
  const f = selectionFile(home);
  if (fs.existsSync(f)) fs.rmSync(f, { force: true });
  return fs.existsSync(f) ? false : true;
}

// 给人看的候选列表（歧义 / 没匹配上时用）
export function describeEntries(list) {
  return list.map((x, i) => {
    const e = x.entry || x;
    const tag = x.score ? ` [${x.score}分 ${x.why}]` : '';
    return `  ${i + 1}. ${e.courseName} › ${e.book}（${e.finished}/${e.total}）instance=${e.instanceId}${tag}`;
  }).join('\n');
}

// 独立跑：node scripts/uc_link.mjs '<链接>' [账号目录]  → 只做解析，输出 JSON（不联网）
if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  try { console.log(JSON.stringify(parseCourseLink(process.argv[2] || ''), null, 1)); }
  catch (e) { console.error('解析失败：', e.message); process.exit(1); }
}

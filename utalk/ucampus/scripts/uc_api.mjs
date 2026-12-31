// U校园（ucloud / uai / ucontent）接口客户端：会话、鉴权头、解密、大整数安全解析
// 会话来自 uc_login.mjs 写出的 <home>/session.json（jwt + cookie jar + openId + school）
import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';

export const UAI = 'https://uai.unipus.cn';
export const UC = 'https://ucontent.unipus.cn';
const UA = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/158.0.0.0 Safari/537.36';
// 埋点类 cookie 不能带，否则网关报 400 Request Header Or Cookie Too Large
const SKIP = /^(sensorsdata|Hm_|HMACCOUNT|sajssdk|_um_)/i;
const ANNOTATOR_SECRET = 'a824b379f126b8b7aa5e33dee83fb0a05aa7462c';

// 平台 id 是 64 位整数，JSON.parse 会丢精度 → 先把长数字引成字符串
// classId / courseId / resourceId / strategyId 同样可能是 19 位整数（班级号），一并保护
export const parseBig = t => JSON.parse(t.replace(/("(?:id|instanceId|quesId|classId|courseId|resourceId|strategyId)":\s*)(\d{15,})/g, '$1"$2"'));

// 内容加密：AES-128-ECB，key = "1a2b3c4d" + k，零填充（与 Utalk 同一套）
export function decrypt(content, k) {
  if (typeof content !== 'string' || !content.startsWith('unipus.')) return content ? JSON.parse(content) : null;
  const buf = Buffer.from(content.slice(7), 'hex');
  const d = crypto.createDecipheriv('aes-128-ecb', Buffer.from('1a2b3c4d' + k, 'utf8'), null);
  d.setAutoPadding(false);
  const out = Buffer.concat([d.update(buf), d.final()]);
  let end = out.length; while (end > 0 && out[end - 1] === 0) end--;
  return parseBig(out.subarray(0, end).toString('utf8'));
}

// ucontent 接口要的 x-annotator-auth-token：平台前端自签的 HS256，密钥与 Utalk 同一个
export function mintAnnotator(openId, secret = ANNOTATOR_SECRET) {
  const b64u = b => Buffer.from(b).toString('base64').replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
  const h = b64u(JSON.stringify({ alg: 'HS256', typ: 'JWT' }));
  const p = b64u(JSON.stringify({ open_id: openId, name: '', email: '', administrator: false, exp: Date.now() + 31_536_000_000, iss: 'c4f772063dcfa98e9c50', aud: 'edx.unipus.cn' }));
  const sig = crypto.createHmac('sha256', secret).update(h + '.' + p).digest('base64').replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
  return `${h}.${p}.${sig}`;
}

export function sessionFile(home) { return path.join(home, 'session.json'); }
export function saveSession(home, s) {
  fs.mkdirSync(home, { recursive: true });
  fs.writeFileSync(sessionFile(home), JSON.stringify(s, null, 1));
}
export function loadSession(home) {
  const f = sessionFile(home);
  if (!fs.existsSync(f)) throw new Error(`没有会话文件 ${f}：先跑 node scripts/uc_login.mjs`);
  const s = JSON.parse(fs.readFileSync(f, 'utf8'));
  if (s.exp && s.exp * 1000 < Date.now()) throw new Error('会话已过期：重新跑 node scripts/uc_login.mjs');
  s.annotator = mintAnnotator(s.openId);
  return s;
}

function cookieHeader(s, host) {
  return (s.jar || [])
    .filter(k => !SKIP.test(k.name))
    .filter(k => (k.domain.startsWith('.') ? host.endsWith(k.domain.slice(1)) : k.domain === host))
    .map(k => `${k.name}=${k.value}`).join('; ');
}
export function uaiHeaders(s) {
  return {
    'User-Agent': UA, Accept: 'application/json, text/plain, */*',
    'u-platform': '2', 'u-app-id': '39', Authorization: s.jwt, 'Content-Type': 'application/json',
    Origin: 'https://ucloud.unipus.cn', Referer: 'https://ucloud.unipus.cn/', Cookie: cookieHeader(s, 'uai.unipus.cn'),
  };
}
export function ucHeaders(s) {
  return {
    'User-Agent': UA, Accept: 'application/json, text/plain, */*',
    'u-platform': '2', 'u-app-id': '39', Authorization: s.jwt,
    'u-openid': s.openId, 'x-csrftoken': s.openId, 'u-school': String(s.school || ''),
    'x-annotator-auth-token': s.annotator, 'Content-Type': 'application/json',
    Origin: 'https://ucontent.unipus.cn', Referer: 'https://ucontent.unipus.cn/', Cookie: cookieHeader(s, 'ucontent.unipus.cn'),
  };
}
async function req(base, p, { method = 'GET', body, headers }) {
  const r = await fetch(base + p, { method, headers, body: body === undefined ? undefined : JSON.stringify(body) });
  const text = await r.text();
  let json = null; try { json = parseBig(text); } catch { }
  return { status: r.status, json, text };
}
export const uai = (s, p, o = {}) => req(UAI, p, { ...o, headers: uaiHeaders(s) });
export const ucontent = (s, p, o = {}) => req(UC, p, { ...o, headers: ucHeaders(s) });

// ---- 课程层 ----
export async function getUser(s) {
  const r = await uai(s, '/api/account/user/info');
  const ui = r.json && r.json.value && r.json.value.userInfo;
  if (ui && ui.school) s.school = ui.school;
  return ui;
}
export async function listCourses(s) {
  const r = await uai(s, '/api/cmgt/course/getCourseListByStudent');
  return (r.json && r.json.value && r.json.value.courseList) || [];
}
export async function unitStrategy(s, res) {
  const r = await uai(s, '/api/tla/courseStudyStrategy/detail', { method: 'POST', body: { id: res.strategyId, courseResourceId: String(res.id) } });
  return (r.json && r.json.value && r.json.value.courseUnitStrategyList) || [];
}
export async function courseTree(s, cid) {
  const r = await ucontent(s, `/course/api/course/${cid}/default`);
  const c = r.json && r.json.course;
  if (!c) throw new Error('课程树为空：' + r.text.slice(0, 200));
  return typeof c === 'string' ? (c.startsWith('unipus.') ? decrypt(c, r.json.k) : parseBig(c)) : c;
}
export async function unitProgress(s, cid, unitId) {
  const r = await ucontent(s, `/course/api/v2/course_progress/${cid}/${unitId}/${s.openId}/default/`);
  return (r.json && r.json.rt && r.json.rt.leafs) || {};
}
// 树 → 扁平任务表（带完整路径，播放器地址要用）
export function flattenGroups(tree) {
  const out = [];
  const walk = (n, stack, unitId, unitName) => {
    if (!n || typeof n !== 'object') return;
    if (Array.isArray(n)) return n.forEach(x => walk(x, stack, unitId, unitName));
    if (n.role === 'group') { out.push({ id: n.id, name: n.name, base: n.base, tab: n.tab_type, q: n.question_num, unitId, unitName, path: [...stack, n.id] }); return; }
    const next = n.role === 'unit' ? [n.id] : [...stack, n.id];
    for (const v of Object.values(n)) if (v && typeof v === 'object') walk(v, next, unitId || n.id, unitName || n.name);
  };
  for (const u of tree.units || []) walk(u, [u.id], u.id, u.name);
  return out;
}
export async function groupContent(s, cid, gid) {
  const r = await ucontent(s, `/course/api/v3/content/${cid}/${gid}/default`);
  if (!r.json || !r.json.content) throw new Error(`${gid} 内容为空：${r.text.slice(0, 160)}`);
  return { items: decrypt(r.json.content, r.json.k), publish: r.json.publish_version, k: r.json.k };
}
export async function revealedAnswers(s, cid, gid) {
  const r = await ucontent(s, `/course/api/v3/answer/${cid}/${gid}/default`);
  if (!r.json || !r.json.data) return null;
  try { return decrypt(r.json.data, r.json.k); } catch { return null; }
}
export async function submitGroup(s, cid, gid, body) {
  const r = await ucontent(s, '/course/api/v3/newExploration/submit', { method: 'POST', body: { ...body, groupId: gid, courseId: cid, openId: s.openId, version: 'default' } });
  if (!r.json || r.json.code !== 0) throw new Error(`提交失败 ${gid}（HTTP ${r.status}）：${(r.text || '').slice(0, 240)}`);
  return r.json.data;
}
export async function markGroup(s, cid, gid) {
  // 视频 / 文本这类「看过就算」的组
  const r = await ucontent(s, `/api/mobile/user_group/${cid}/${gid}/progress`, {
    method: 'POST', body: { status: 1, rid: `flowengine:studyStatus:1:${gid}`, groupId: gid, version: 'default' },
  });
  return r.json || r.text.slice(0, 120);
}
// 已存作答（分数 / 我的答案都在里面）
export async function userModule(s, cid, gid, version = 'default') {
  const r = await ucontent(s, `/api/mobile/user_module/${cid}/${gid}-${version}`);
  return r.json || null;
}

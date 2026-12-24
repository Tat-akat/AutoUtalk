// Survey every task group: dump group/content/summary (decrypted) to utalk/survey/<gid>.json
import { CID, loadCookies, makeClient, decrypt, sleep } from '../../src/utalk_api.mjs';
import { mkdirSync, writeFileSync } from 'node:fs';

const ck = loadCookies();
const { req } = makeClient(ck);
const enc = (s) => s;
mkdirSync(new URL('../../survey/', import.meta.url), { recursive: true });

const all = ['u1g4','u1g8','u5g84','u2g12','u3g17','u3g82','u5g32','u5g37','u2g13','u5g33','u5g38','u5g42','u4g71','u6g46','u6g50','u6g54','u6g58','u6g62','u7g73','u7g75','u7g77','u7g79','u7g81'];
const gids = process.argv.slice(2).length ? process.argv.slice(2) : all;

for (const gid of gids) {
  const out = { gid };
  for (const [k, path] of [
    ['group', `/course/api/pc/group/${enc(CID)}/${gid}/default/`],
    ['content', `/course/api/v3/content/${enc(CID)}/${gid}/default/`],
    ['summary', `/course/api/pc/summary/${enc(CID)}/${gid}/default/`],
  ]) {
    const r = await req(path);
    const j = r.json;
    if (!j || j.code !== 0) { console.log(gid, k, 'FAIL', r.status, r.text.slice(0, 120)); out[k] = { _fail: r.text.slice(0, 300) }; continue; }
    if (k === 'group') out.group = JSON.parse(j.group);
    else if (k === 'content') out.content = decrypt(j.content, j.k);
    else out.summary = j;
    await sleep(600);
  }
  writeFileSync(new URL(`../../survey/${gid}.json`, import.meta.url), JSON.stringify(out, null, 1));
  // compact line
  const pages = out.group?.pages || out.group;
  const comps = [];
  for (const [pid, p] of Object.entries(pages)) if (p && p.components) for (const [cid, c] of Object.entries(p.components)) comps.push(`${pid}.${cid}:${c.type || '?'}`);
  const rules = out.summary?.indexMap ? JSON.stringify(out.summary.indexMap).slice(0, 200) : '';
  console.log(`${gid} base=${out.group?.base} comps=[${comps.join(' ')}] rules=${rules}`);
}

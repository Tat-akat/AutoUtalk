// Save a server-stored userstate blob as a template and print its shape
import fs from 'node:fs';
import { join } from 'node:path';
import * as api from '../../src/utalk_api.mjs';
import { ROOT } from '../../src/paths.mjs';

const mod = process.argv[2] || 'u2g12-1796301579';
const out = process.argv[3] || join(ROOT, `template_${mod}_state.json`);
const c = api.makeClient(api.loadCookies());
const r = await c.req(`/api/mobile/user_module/${api.CID}/${mod}/`);
const st = r.json.data.state;
fs.writeFileSync(out, JSON.stringify(st, null, 1));

const sh = (o, d = 0) => {
  if (o === null || typeof o !== 'object') return typeof o === 'string' ? JSON.stringify(o.slice(0, 60)) : o;
  if (Array.isArray(o)) return '[' + o.slice(0, 2).map(x => sh(x, d + 1)).join(',') + (o.length > 2 ? ',..' + o.length : '') + ']';
  const outObj = {};
  for (const k of Object.keys(o)) outObj[k] = d > 5 ? '…' : sh(o[k], d + 1);
  return outObj;
};
const clone = JSON.parse(JSON.stringify(st));
const a = clone.__EXTEND_DATA__?.__SUMMARY__?.answerList || {};
const keys = Object.keys(a);
if (keys.length) {
  const one = { [keys[0]]: a[keys[0]] };
  one['__count'] = keys.length;
  clone.__EXTEND_DATA__.__SUMMARY__.answerList = one;
}
for (const pg of Object.keys(clone)) {
  if (pg.startsWith('p_')) {
    for (const comp of Object.keys(clone[pg])) {
      const ks = Object.keys(clone[pg][comp]);
      if (ks.length) clone[pg][comp] = { [ks[0]]: clone[pg][comp][ks[0]], __count: ks.length };
    }
  }
}
console.log(JSON.stringify(sh(clone), null, 1));
if (keys.length) console.log('--- answerList[0] full:', JSON.stringify(a[keys[0]]).slice(0, 2500));
console.log('--- top keys:', Object.keys(st), '| EXTEND:', Object.keys(st.__EXTEND_DATA__ || {}));

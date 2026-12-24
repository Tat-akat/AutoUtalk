// Dump decrypted purecontent groups as plain text (for MCQ fact-checking)
import fs from 'node:fs';
import * as api from '../../src/utalk_api.mjs';

const strip = s => String(s ?? '')
  .replace(/<video[\s\S]*?<\/video>/gi, ' [video] ')
  .replace(/<audio[\s\S]*?<\/audio>/gi, ' [audio] ')
  .replace(/<[^>]+>/g, ' ')
  .replace(/&nbsp;/g, ' ').replace(/&amp;/g, '&').replace(/&lt;/g, '<').replace(/&gt;/g, '>')
  .replace(/\s+/g, ' ').trim();

const gids = process.argv.slice(2);
const c = api.makeClient(api.loadCookies());
for (const g of gids) {
  const r = await c.req(`/course/api/v3/content/${api.CID}/${g}/default/`);
  const j = api.decrypt(r.json.content, r.json.k);
  const v = j['purecontent:purecontent'] ?? Object.values(j)[0];
  console.log(`\n===== ${g} keys=${Object.keys(v).join(',')} len=${JSON.stringify(v).length}`);
  const walk = (o, path = '') => {
    if (o == null) return;
    if (typeof o === 'string') {
      if (/^https?:/.test(o) || o.length < 2) return;
      const t = strip(o);
      if (t) console.log(`${path}: ${t}`);
      return;
    }
    if (Array.isArray(o)) { o.forEach((x, i) => walk(x, `${path}[${i}]`)); return; }
    if (typeof o === 'object') { for (const [k, x] of Object.entries(o)) walk(x, path ? `${path}.${k}` : k); }
  };
  walk(v);
}

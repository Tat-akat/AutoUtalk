// 用 Lightpanda 里抓到的新 cookie 覆盖某个环境的 cookies.json（保持 jwtToke/openId/userId 不变）
// 用法：node patch_cookies.mjs <envDir> <patch.json>
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const [dir, patchFile] = process.argv.slice(2);
const ck = JSON.parse(readFileSync(join(dir, 'cookies.json'), 'utf8'));
const patch = JSON.parse(readFileSync(patchFile, 'utf8'));
for (const [domain, kv] of Object.entries(patch)) {
  ck[domain] = { ...(ck[domain] || {}), ...kv };
}
writeFileSync(join(dir, 'cookies.json'), JSON.stringify(ck, null, 1));
console.log('patched', Object.keys(patch).join(', '), '→', join(dir, 'cookies.json'));

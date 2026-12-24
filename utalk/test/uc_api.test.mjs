import test from 'node:test';
import assert from 'node:assert/strict';
import crypto from 'node:crypto';
import { parseBig, decrypt, mintAnnotator } from '../ucampus/scripts/uc_api.mjs';
import { decrypt as utalkDecrypt, cookieHeader } from '../src/utalk_api.mjs';

// 平台用的零填充 AES-128-ECB，key = "1a2b3c4d" + k
function seal(obj, k) {
  const c = crypto.createCipheriv('aes-128-ecb', Buffer.from('1a2b3c4d' + k, 'utf8'), null);
  c.setAutoPadding(false);
  const buf = Buffer.from(JSON.stringify(obj), 'utf8');
  const pad = Buffer.alloc((16 - (buf.length % 16)) % 16);
  return 'unipus.' + Buffer.concat([c.update(Buffer.concat([buf, pad])), c.final()]).toString('hex');
}

test('parseBig：19 位班级号不被 JSON.parse 吞掉精度', () => {
  const v = parseBig('{"classId":1835892068626030777,"id":123,"strategyId":1290477,"name":"x"}');
  assert.equal(v.classId, '1835892068626030777');
  assert.equal(v.id, 123);
  assert.equal(v.strategyId, 1290477);
});

test('decrypt：unipus.<hex> 零填充往返；普通 JSON 直接解析', () => {
  const obj = { id: '706f74aee01277d', kids: [{ answers: ['A'] }] };
  assert.deepEqual(decrypt(seal(obj, 'abcdefgh'), 'abcdefgh'), obj);
  assert.deepEqual(decrypt('{"a":1}', 'abcdefgh'), { a: 1 });
  assert.equal(decrypt('', 'abcdefgh'), null);
  // 另一把 key 解出来是乱码 → 抛错或不是同一个对象
  let bad = null;
  try { bad = decrypt(seal({ x: 1 }, 'abcdefgh'), 'zzzzzzzz'); } catch { bad = null; }
  assert.notDeepEqual(bad, { x: 1 });
});

test('utalk_api：同一套解密 + cookie 按域挑选', () => {
  assert.deepEqual(utalkDecrypt(seal({ ok: true }, '12345678'), '12345678'), { ok: true });
  const ck = { jwtToke: 'J', 'ucontent.unipus.cn': { csrftoken: 'C', a: '1' }, '.unipus.cn': { SSO: 'S' }, 'other.com': { x: '1' } };
  const h = cookieHeader(ck, 'ucontent.unipus.cn');
  assert.ok(h.includes('csrftoken=C') && h.includes('a=1') && h.includes('SSO=S'));
  assert.ok(!h.includes('x=1') && !h.includes('jwtToke'), '别的域与顶层字段不进 Cookie 头');
});

test('mintAnnotator：HS256 三段，载荷带 open_id / aud', () => {
  const t = mintAnnotator('openid-1').split('.');
  assert.equal(t.length, 3);
  const b64 = s => JSON.parse(Buffer.from(s.replace(/-/g, '+').replace(/_/g, '/'), 'base64').toString('utf8'));
  assert.equal(b64(t[0]).alg, 'HS256');
  const p = b64(t[1]);
  assert.equal(p.open_id, 'openid-1');
  assert.equal(p.aud, 'edx.unipus.cn');
  assert.ok(p.exp > Date.now());
});

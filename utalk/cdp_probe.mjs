// 浏览器级 CDP 小工具（Edge 158 的页面 target 直连不回包，这里统一走 /json/version 的浏览器 WS）
// usage:
//   node cdp_probe.mjs <port> cookies
//   node cdp_probe.mjs <port> set <name> <value> <domain>
//   node cdp_probe.mjs <port> nav <url>
import http from 'node:http';

const port = process.argv[2] || '9222';
const action = process.argv[3] || 'cookies';
const get = p => new Promise((res, rej) => http.get({ host: '127.0.0.1', port, path: p }, r => { let b = ''; r.on('data', c => b += c); r.on('end', () => res(b)); }).on('error', rej));

const ver = JSON.parse(await get('/json/version'));
const ws = new WebSocket(ver.webSocketDebuggerUrl);
let id = 0;
const pending = new Map();
ws.addEventListener('message', ev => {
  const m = JSON.parse(ev.data);
  const cb = pending.get(m.id);
  if (cb) { pending.delete(m.id); m.error ? cb.rej(new Error(JSON.stringify(m.error))) : cb.res(m.result); }
});
const send = (method, params = {}) => new Promise((res, rej) => {
  const my = ++id;
  pending.set(my, { res, rej });
  ws.send(JSON.stringify({ id: my, method, params }));
  setTimeout(() => { if (pending.has(my)) { pending.delete(my); rej(new Error('timeout ' + method)); } }, 8000);
});
await new Promise((res, rej) => { ws.addEventListener('open', res); ws.addEventListener('error', () => rej(new Error('ws error'))); });

if (action === 'cookies') {
  const c = (await send('Storage.getCookies')).cookies.filter(x => x.domain.includes('unipus'));
  console.log(JSON.stringify(c.map(x => ({ name: x.name, domain: x.domain })), null, 0));
} else if (action === 'set') {
  const [name, value, domain] = [process.argv[4], process.argv[5], process.argv[6] || '.unipus.cn'];
  console.log(JSON.stringify(await send('Storage.setCookies', { cookies: [{ name, value, domain, path: '/', secure: true }] })));
} else if (action === 'nav') {
  const t = await send('Target.createTarget', { url: process.argv[4] });
  const a = await send('Target.attachToTarget', { targetId: t.targetId, flatten: true });
  console.log(await send('Page.navigate', { url: process.argv[4] }));
  console.log('session', a.sessionId, 'target', t.targetId);
}
ws.close();
setTimeout(() => process.exit(0), 200);

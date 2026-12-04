// 用 CDP 往一个已打开的 Edge 里塞 cookie（只用于验证“抓 cookie”链路，不参与真实登录）
// usage: node cdp_cookie.mjs <port> <name> <value> [domain=.unipus.cn]
const port = process.argv[2];
const name = process.argv[3] || 'jwt';
const value = process.argv[4] || 'test';
const domain = process.argv[5] || '.unipus.cn';

const list = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
const page = list.find(t => t.type === 'page' && /^https?:/.test(t.url)) || list.find(t => t.type === 'page');
if (!page) { console.log('no page target', JSON.stringify(list.map(t => [t.type, t.url]))); process.exit(1); }

const ws = new WebSocket(page.webSocketDebuggerUrl);
let id = 0;
const send = (method, params) => new Promise((res, rej) => {
  const my = ++id;
  const onMsg = ev => {
    const m = JSON.parse(ev.data);
    if (m.id === my) { ws.removeEventListener('message', onMsg); m.error ? rej(new Error(JSON.stringify(m.error))) : res(m.result); }
  };
  ws.addEventListener('message', onMsg);
  ws.send(JSON.stringify({ id: my, method, params }));
});
await new Promise((res, rej) => { ws.addEventListener('open', res); ws.addEventListener('error', rej); });
await send('Network.enable', {});
const r = await send('Network.setCookie', { name, value, domain, path: '/', secure: true });
console.log('setCookie', name, domain, JSON.stringify(r));
ws.close();
setTimeout(() => process.exit(0), 100);

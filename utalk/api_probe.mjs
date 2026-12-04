// 用真实 UTF-8 请求验证 studio 的 /api/envs/create、/api/ai、/api/groups
const base = process.argv[2] || 'http://127.0.0.1:8805';
const j = async (p, opt) => {
  const r = await fetch(base + p, opt);
  const t = await r.text();
  let v; try { v = JSON.parse(t); } catch { v = { raw: t }; }
  return { status: r.status, body: v };
};
const post = (p, b) => j(p, { method: 'POST', headers: { 'Content-Type': 'application/json; charset=utf-8' }, body: JSON.stringify(b) });

const created = await post('/api/envs/create', { name: '账号B' });
console.log('create', created.status, JSON.stringify(created.body));
const id = created.body.id;
const ai = await post('/api/ai', { env: id, base: 'https://api.openai.com/v1', model: 'gpt-4o-mini', key: 'sk-demo-abcdefgh1234' });
console.log('ai post', ai.status, JSON.stringify(ai.body));
console.log('ai get', JSON.stringify((await j('/api/ai?env=' + id)).body));
console.log('envs', JSON.stringify((await j('/api/envs')).body).slice(0, 300));
const g = await j('/api/groups?env=' + id);
console.log('groups', g.status, 'units=' + ((g.body.units || []).length), 'first=' + JSON.stringify(((g.body.units || [])[0] || {}).caption));

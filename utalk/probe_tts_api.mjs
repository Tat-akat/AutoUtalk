// UTF-8 直接打本机 HTTP（避开 PowerShell 编码坑）：node probe_api.mjs
import http from 'node:http';

const PORT = Number(process.argv[2] || 8830);
const req = (path, method = 'GET', body) => new Promise((res, rej) => {
  const data = body ? Buffer.from(JSON.stringify(body), 'utf8') : null;
  const r = http.request({ host: '127.0.0.1', port: PORT, path, method, headers: data ? { 'Content-Type': 'application/json', 'Content-Length': data.length } : {} }, s => {
    let b = '';
    s.on('data', d => b += d);
    s.on('end', () => { try { res({ code: s.statusCode, j: JSON.parse(b) }); } catch { res({ code: s.statusCode, text: b.slice(0, 300) }); } });
  });
  r.on('error', rej);
  if (data) r.write(data);
  r.end();
});

const health = await req('/api/health');
console.log('health', health.code, health.j && health.j.version);
const envs = await req('/api/envs');
const env = (envs.j.envs || [])[0];
if (!env) { console.log('no env'); process.exit(0); }
console.log('env', env.id, env.name);
const t0 = await req('/api/tts?env=' + env.id);
console.log('GET /api/tts', t0.code, JSON.stringify(t0.j).slice(0, 400));
const bad = await req('/api/tts', 'POST', { env: env.id, provider: 'mimo', mimo: { model: 'mimo-v2.5-tts-voiceclone', voice: 'C:\\nope\\none.wav' } });
console.log('POST bad sample', bad.code, JSON.stringify(bad.j).slice(0, 200));
const ok = await req('/api/tts', 'POST', { env: env.id, provider: 'mimo', mimo: { model: 'mimo-v2.5-tts-voiceclone', voice: 'C:\\Users\\Administrator\\Desktop\\Workspace\\utalk\\tts\\d1230ce592f44885.wav' } });
console.log('POST ok sample', ok.code, JSON.stringify(ok.j));
const t1 = await req('/api/tts?env=' + env.id);
console.log('GET again', t1.code, JSON.stringify(t1.j).slice(0, 400));

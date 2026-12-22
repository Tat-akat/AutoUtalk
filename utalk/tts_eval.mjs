// MiMo TTS -> 16k mono PCM16 -> Unipus clio evaluation, for Utalk speaking questions.
// usage: node tts_eval.mjs <jobs.json> <out.json>   (jobs: [{id, text, type?, voice?, style?}])
import { readFileSync, writeFileSync, mkdirSync, existsSync, statSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { loadCookies, makeClient, sleep } from './utalk_api.mjs';
import { getSig, evalPCM } from './clio_eval.mjs';
import { resolveTtsConfig, synth as ttsSynth, ttsFingerprint, describeTts, checkSample, sampleDataUri } from './tts_provider.mjs';
import { sapiWav, listVoices } from './sapi_tts.mjs';

// ffmpeg 解析顺序：UTALK_FFMPEG → FFMPEG → 技能自带 bin/ → 运行时目录 → PATH 里的 ffmpeg。
// 不写死开发机路径：换机器后只要把 ffmpeg.exe 放进 bin/ 或配好环境变量就能跑。
const HERE = dirname(fileURLToPath(import.meta.url));
export const FFMPEG_CANDIDATES = [
  process.env.UTALK_FFMPEG,
  process.env.FFMPEG,
  join(HERE, '..', 'bin', 'ffmpeg.exe'),
  join(HERE, '..', 'bin', 'ffmpeg'),
  join(HERE, '..', '..', 'runtime', 'ffmpeg.exe'),
].filter(Boolean);
export const FFMPEG = FFMPEG_CANDIDATES.find((p) => { try { return existsSync(p); } catch { return false; } }) || 'ffmpeg';
const FFMPEG_HINT = '按顺序找：环境变量 UTALK_FFMPEG → FFMPEG → 技能目录 bin\\ffmpeg.exe → PATH 里的 ffmpeg。装一个 ffmpeg，或把 ffmpeg.exe 放到技能目录的 bin\\ 下，或设 UTALK_FFMPEG 指向它。';
export function ffmpegVersion() {
  const out = execFileSync(FFMPEG, ['-version'], { encoding: 'utf8', timeout: 15000, stdio: ['ignore', 'pipe', 'ignore'] });
  return String(out).split(/\r?\n/)[0].trim();
}
export function ensureFfmpeg() {
  try { return ffmpegVersion(); } catch (e) {
    throw new Error(`找不到可用的 ffmpeg（当前尝试：${FFMPEG}）：${e.message}。${FFMPEG_HINT}`);
  }
}
const TTS_DIR = process.env.UTALK_TTS_DIR || (process.env.UTALK_HOME ? process.env.UTALK_HOME + '/tts' : 'utalk/tts');
// TTS 后端配置：<UTALK_HOME>/tts.json → utalk/tts.json → 环境变量 → 默认(sapi)
export const TTS_CFG = resolveTtsConfig(process.env.UTALK_HOME);
export const PROVIDER = process.env.TTS_PROVIDER || TTS_CFG.provider || 'sapi';
export { describeTts, checkSample, sampleDataUri };
const DEFAULT_STYLE = process.env.MIMO_STYLE || TTS_CFG.mimo?.style || 'Speak clearly and naturally at a moderate pace, like a college student answering in an English oral exam. Neutral American accent.';
const DEFAULT_VOICE = process.env.TTS_VOICE || process.env.MIMO_VOICE || (PROVIDER === 'sapi' ? (TTS_CFG.sapi?.voice || 'Microsoft Zira Desktop') : (TTS_CFG.mimo?.voice || 'Chloe'));
const PACE = Number(process.env.PACE || 6);

const ENTITIES = { nbsp: ' ', amp: '&', lt: '<', gt: '>', quot: '"', '#39': "'", rsquo: "'", lsquo: "'", ldquo: '"', rdquo: '"', ndash: '–', mdash: '—', hellip: '…', times: '×', middot: '·', bull: '•', copy: '©', reg: '®', eacute: 'é', egrave: 'è' };
export function stripHtml(s) {
  if (!s) return '';
  return String(s).replace(/<[^>]+>/g, ' ').replace(/&([a-z#0-9]+);/gi, (m, e) => (e in ENTITIES ? ENTITIES[e] : m)).replace(/\s+/g, ' ').trim();
}
export function evalText(s) { return stripHtml(s).replace(/ˈ/g, '').replace(/[“”]/g, '"').replace(/[‘’]/g, "'").trim(); }
export function wordCount(s) { return (s.match(/[A-Za-z0-9']+/g) || []).length; }
// Mirror the SPA: sentence (type 1) longer than 15 words becomes paragraph (type 0).
export function normalizeType(text, type) { if (type === undefined || type === null) type = 1; if (type === 1 && wordCount(text) > 15) type = 0; return type; }

async function tts(text, { voice, style, rate = 0, provider = PROVIDER, log = console.log } = {}) {
  mkdirSync(TTS_DIR, { recursive: true });
  const cfg = provider && provider !== TTS_CFG.provider ? { ...TTS_CFG, provider } : TTS_CFG;
  const cf = cachePath(cfg, text, { voice, style, rate });
  if (existsSync(cf) && statSync(cf).size > 1000) return readFileSync(cf);
  const wav = await ttsSynth(text, { cfg, voice: voice || DEFAULT_VOICE, style, rate, log });
  writeFileSync(cf, wav);
  return wav;
}

// 缓存键：provider/模型/音色/风格/语速 + 文本指纹（克隆时音色已含样本哈希）
function cachePath(cfg, text, { voice, style, rate } = {}) {
  const fp = ttsFingerprint(cfg, { voice, style, rate });
  const th = createHash('sha1').update(text).digest('hex').slice(0, 12);
  return `${TTS_DIR}/tts_${fp}_${th}.wav`;
}

function ttsCacheFile(text, voice, style, rate = 0, provider = PROVIDER) {
  const cfg = provider && provider !== TTS_CFG.provider ? { ...TTS_CFG, provider } : TTS_CFG;
  return cachePath(cfg, text, { voice, style, rate });
}

// 纯 JS 把 WAV 转成 clio 要的 16 kHz / 单声道 / 16-bit LE PCM。
// SAPI（sapi_tts.mjs）产出的就是 16k 单声道 16-bit → 这里零转码直接切出 data 块，
// 没装 ffmpeg 也能跑语音题；其它采样率做线性插值重采样；非 PCM16（float/adpcm/mp3）返回 null 交给 ffmpeg。
export function wavToPcm16k(buf) {
  if (!buf || buf.length < 44) return null;
  if (buf.toString('latin1', 0, 4) !== 'RIFF' || buf.toString('latin1', 8, 12) !== 'WAVE') return null;
  let off = 12, fmt = null, dataStart = -1, dataSize = 0;
  while (off + 8 <= buf.length) {
    const id = buf.toString('latin1', off, off + 4);
    const size = buf.readUInt32LE(off + 4);
    const body = off + 8;
    if (id === 'fmt ' && size >= 16) {
      fmt = { format: buf.readUInt16LE(body), channels: buf.readUInt16LE(body + 2), rate: buf.readUInt32LE(body + 4), bits: buf.readUInt16LE(body + 14) };
    } else if (id === 'data') {
      dataStart = body; dataSize = Math.min(size || (buf.length - body), buf.length - body); break;
    }
    off = body + size + (size % 2);
  }
  if (!fmt || dataStart < 0 || fmt.format !== 1 || fmt.bits !== 16 || !fmt.channels || !fmt.rate) return null;
  const ch = fmt.channels, n = Math.floor(dataSize / 2 / ch);
  if (n <= 0) return null;
  const mono = new Int16Array(n);
  for (let i = 0; i < n; i++) {
    let s = 0;
    for (let c = 0; c < ch; c++) s += buf.readInt16LE(dataStart + (i * ch + c) * 2);
    mono[i] = Math.max(-32768, Math.min(32767, Math.round(s / ch)));
  }
  if (fmt.rate === 16000) return Buffer.from(mono.buffer, mono.byteOffset, mono.byteLength);
  const outN = Math.max(1, Math.round(n * 16000 / fmt.rate));
  const out = Buffer.alloc(outN * 2);
  for (let i = 0; i < outN; i++) {
    const x = i * fmt.rate / 16000, i0 = Math.floor(x), i1 = Math.min(n - 1, i0 + 1), t = x - i0;
    const v = i0 < n ? mono[i0] * (1 - t) + mono[i1] * t : 0;
    out.writeInt16LE(Math.max(-32768, Math.min(32767, Math.round(v))), i * 2);
  }
  return out;
}

export function toPcm16k(wav, name) {
  mkdirSync(TTS_DIR, { recursive: true });
  const h = name || createHash('sha1').update(wav).digest('hex').slice(0, 16);
  const wf = `${TTS_DIR}/${h}.wav`, pf = `${TTS_DIR}/${h}.pcm`;
  if (!existsSync(wf) || !existsSync(pf)) {
    if (!existsSync(wf)) writeFileSync(wf, wav);
    // 1) 纯 JS：WAV PCM16 → 16k 单声道（SAPI 默认走这条，不需要 ffmpeg）
    const direct = wavToPcm16k(wav);
    if (direct && direct.length >= 320) {
      writeFileSync(pf, direct);
    } else {
      // 2) 其它格式（mp3 / 非 16-bit PCM / 非常规 WAV）才用 ffmpeg
      try {
        execFileSync(FFMPEG, ['-y', '-loglevel', 'error', '-i', wf, '-ac', '1', '-ar', '16000', '-sample_fmt', 's16', '-f', 's16le', pf], { stdio: ['ignore', 'pipe', 'pipe'], timeout: 120000 });
      } catch (e) {
        if (e && (e.code === 'ENOENT' || /ENOENT/.test(String(e.message)))) {
          throw new Error(`音频转码需要 ffmpeg，但找不到（当前尝试：${FFMPEG}）。${FFMPEG_HINT} 注意：Windows 内置 SAPI 的 WAV 不需要 ffmpeg，换 SAPI 语音即可。`);
        }
        throw new Error(`ffmpeg 转码失败（当前使用：${FFMPEG}）：${e.stderr ? String(e.stderr).trim() : e.message}。${FFMPEG_HINT}`);
      }
    }
    if (!existsSync(pf) || statSync(pf).size < 320) throw new Error(`没有产出有效 PCM（${pf}）。${FFMPEG_HINT}`);
  }
  return { pcm: readFileSync(pf), pcmFile: pf, wavFile: wf };
}

const MIN_SCORE = Number(process.env.MIN_SCORE || 0); // retry TTS with style variants when total < MIN_SCORE (0 = off)
const STYLE_VARIANTS = ['', 'Speak slowly and clearly with distinct pronunciation of every word.', 'Use a lively, expressive tone with crisp articulation.']; // mimo only
export const NET_RETRY = Number(process.env.NET_RETRY || 5);

// TTS backend: 'sapi' (Windows built-in, no network) or 'mimo' (api.xiaomimimo.com)
// PROVIDER is exported at the top of this module.
// SAPI retries slow the voice down (ASR scores a slow, distinct reading higher)
const SAPI_RATE_VARIANTS = [0, -2, -4];

// retry helper for transient network failures ("fetch failed", ECONNRESET, DNS)
export async function withRetry(fn, { tries = NET_RETRY, base = 2500, log = console.log, what = 'request' } = {}) {
  let err;
  for (let i = 1; i <= tries; i++) {
    try { return await fn(); }
    catch (e) { err = e; const transient = /fetch failed|ECONN|ENOTFOUND|ETIMEDOUT|EAI_AGAIN|socket|ws error|network/i.test(e.message + ' ' + (e.cause && e.cause.code)); if (!transient || i === tries) break; log(`[net] ${what} failed (${e.message}${e.cause ? ' / ' + (e.cause.code || e.cause.message) : ''}) — retry ${i}/${tries - 1}`); await sleep(base * i); }
  }
  throw err;
}

/** returns [{id, text, type, score, smooth, completed, correctness, recordUrl, recordId, scoreDetails, audioSeconds}]
 *  onResult(rec, index) is called after each finished job (for incremental persistence). */
export async function runJobs(jobs, { voice, style, rate, provider = PROVIDER, log = console.log, keepResults = null, minScore = MIN_SCORE, onResult = null } = {}) {
  const ck = loadCookies();
  const client = makeClient(ck);
  const out = [];
  let sig = await withRetry(() => getSig(client.req), { log, what: 'clio sig' });
  let sigTime = Date.now();
  const useSapi = provider === 'sapi';
  for (let ji = 0; ji < jobs.length; ji++) {
    const job = jobs[ji];
    if (keepResults && keepResults[job.id] && keepResults[job.id].recordUrl) { out.push({ ...job, ...keepResults[job.id] }); onResult && onResult(out[out.length - 1], ji); continue; }
    const text = evalText(job.text);
    const type = normalizeType(text, job.type);
    let best = null, err;
    const attempts = minScore ? 3 : 1;
    for (let attempt = 0; attempt < attempts; attempt++) {
      // mimo: style variants; sapi: slower rate variants
      const st = useSapi ? '' : (style || job.style || DEFAULT_STYLE) + (STYLE_VARIANTS[attempt] ? ' ' + STYLE_VARIANTS[attempt] : '');
      const rt = useSapi ? (rate !== undefined ? rate : SAPI_RATE_VARIANTS[attempt] ?? 0) : 0;
      log(`[tts] ${job.id} type=${type}${attempt ? ' retry#' + attempt : ''}${useSapi ? ' rate=' + rt : ''} "${text.slice(0, 60)}${text.length > 60 ? '…' : ''}"`);
      const wav = await tts(text, { voice: voice || job.voice || DEFAULT_VOICE, style: st, rate: rt, provider, log });
      const { pcm, pcmFile } = toPcm16k(wav, ttsCacheFile(text, voice || job.voice || DEFAULT_VOICE, st, rt, provider).replace(/.*[\\\/]/, '').replace(/\.wav$/, ''));
      const seconds = pcm.length / 32000;
      if (Date.now() - sigTime > 5 * 60_000) { sig = await withRetry(() => getSig(client.req), { log, what: 'clio sig' }); sigTime = Date.now(); }
      log(`[clio] ${job.id} ${seconds.toFixed(1)}s audio`);
      let r;
      for (let k = 1; k <= 3; k++) {
        try { r = await withRetry(() => evalPCM(pcm, { text, type, userId: ck.userId, sig: sig.sig, timestamp: sig.timestamp, pace: PACE, log: () => {} }), { log, what: 'clio eval' }); break; }
        catch (e) { err = e; log(`[clio] attempt ${k} failed: ${e.message}`); sig = await withRetry(() => getSig(client.req), { log, what: 'clio sig' }); sigTime = Date.now(); await sleep(1500); }
      }
      if (!r) throw err;
      const fr = r.finalResult, a = fr.result, l = a.fluency || {};
      const rec = { id: job.id, text, type, score: a.total, smooth: l.overall, completed: a.completeness, correctness: a.accuracy, recordUrl: fr.url, recordId: fr.uuid, scoreDetails: a.details || [], audioSeconds: +seconds.toFixed(2), pcmFile, provider, voice: voice || job.voice || DEFAULT_VOICE };
      log(`[ok] ${job.id} total=${rec.score} fluency=${rec.smooth} completeness=${rec.completed} accuracy=${rec.correctness}`);
      if (!best || rec.score > best.score) best = rec;
      if (best.score >= minScore) break;
      await sleep(300);
    }
    out.push(best);
    onResult && onResult(best, ji);
    await sleep(300);
  }
  return out;
}

if (process.argv[1] && process.argv[1].endsWith('tts_eval.mjs') && process.argv.length >= 4) {
  const jobs = JSON.parse(readFileSync(process.argv[2], 'utf8'));
  const outFile = process.argv[3];
  const prev = existsSync(outFile) ? JSON.parse(readFileSync(outFile, 'utf8')) : null;
  const keep = prev && prev.results ? Object.fromEntries(prev.results.map(r => [r.id, r])) : {};
  const results = await runJobs(jobs, { keepResults: keep });
  writeFileSync(outFile, JSON.stringify({ results }, null, 1));
  console.log('wrote', outFile, results.length);
}

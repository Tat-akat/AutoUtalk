// 直接测试 TTS 后端：node tts_test.mjs "<text>" [provider] [voice-or-sample] [out.wav]
import { writeFileSync } from 'node:fs';
import { resolveTtsConfig, synth, describeTts, checkSample, ttsFingerprint } from './tts_provider.mjs';

const [text = 'Hello, this is a voice clone test.', provider, voice, out = 'utalk/tts/_test.wav'] = process.argv.slice(2);
const cfg = resolveTtsConfig(process.env.UTALK_HOME);
if (provider) cfg.provider = provider;
if (voice) {
  if (cfg.provider === 'mimo') cfg.mimo.voice = voice; else if (cfg.provider === 'openai') cfg.openai.voice = voice; else if (cfg.provider === 'sapi') cfg.sapi.voice = voice;
}
console.log('cfg:', describeTts(cfg));
if (cfg.provider === 'mimo' && /\.(mp3|wav)$/i.test(String(cfg.mimo.voice || ''))) {
  const c = checkSample(cfg.mimo.voice);
  console.log('sample:', c.ok ? c.msg : 'FAIL ' + c.msg);
  if (!c.ok) process.exit(1);
}
console.log('fingerprint:', ttsFingerprint(cfg, { voice, style: undefined, rate: undefined }));
const t0 = Date.now();
const wav = await synth(text, { cfg });
writeFileSync(out, wav);
console.log(`wrote ${out} ${wav.length} bytes in ${((Date.now() - t0) / 1000).toFixed(1)}s`);

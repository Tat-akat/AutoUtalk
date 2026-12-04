import { sapiWav, listVoices } from './sapi_tts.mjs';
const text = process.argv[2] || 'Good morning. My name is Wang Hua. I am a freshman.';
const voice = process.argv[3] || 'Microsoft Zira Desktop';
console.log(listVoices());
const t0 = Date.now();
const b = sapiWav(text, { voice, keepWav: 'utalk/tts/sapi_cli.wav' });
console.log('wav bytes', b.length, 'seconds', ((b.length - 44) / 32000).toFixed(2), 'ms', Date.now() - t0);

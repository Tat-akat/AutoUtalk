import http from 'node:http';
const keys = ['ttsModelSel', 'mimo-v2.5-tts-voiceclone（音频样本克隆）', 'ttsHint', 'TTS_HINTS', '音色克隆模型', 'voicedesign（文本设计音色）'];
http.get('http://127.0.0.1:8831/', s => {
  let b = '';
  s.on('data', c => b += c);
  s.on('end', () => { for (const k of keys) console.log(k, b.includes(k)); });
});

// 极简 UI：单页，无框架。只暴露必要信息：账号、任务、当前状态、得分、进度、历史。
pub const PAGE: &str = r#"<!doctype html><html lang="zh-CN"><head><meta charset="utf-8">
<title>Utalk Studio</title><meta name="viewport" content="width=device-width,initial-scale=1">
<style>
*{box-sizing:border-box}body{margin:0;font:13px/1.5 "Segoe UI","Microsoft YaHei",sans-serif;background:#0f1216;color:#d8dee6}
header{display:flex;gap:10px;align-items:center;padding:10px 14px;border-bottom:1px solid #222a33;background:#131920}
h1{font-size:14px;margin:0 8px 0 0;font-weight:600;letter-spacing:.5px}
select,input,button{font:inherit;color:#d8dee6;background:#1a222c;border:1px solid #2c3742;border-radius:6px;padding:5px 8px;outline:none}
button{cursor:pointer}button:hover{background:#22303d}button.primary{background:#1f6feb;border-color:#1f6feb;color:#fff}button.primary:hover{background:#2a7cf5}
button.ghost{background:transparent}.dot{width:8px;height:8px;border-radius:50%;background:#3d4753;display:inline-block;margin-right:6px}
.dot.on{background:#3fb950;box-shadow:0 0 6px #3fb950}.dot.run{background:#d29922;box-shadow:0 0 6px #d29922}
main{display:grid;grid-template-columns:minmax(300px,380px) 1fr;gap:1px;background:#222a33;height:calc(100vh - 53px)}
section{background:#0f1216;overflow:auto}
.col{display:grid;grid-template-rows:auto 1fr;height:100%}
.bar{display:flex;gap:6px;padding:8px 10px;border-bottom:1px solid #1c242e;flex-wrap:wrap;align-items:center}
.unit{padding:6px 10px;color:#8b98a8;font-weight:600;border-bottom:1px solid #161d25;position:sticky;top:0;background:#121820;z-index:2}
.node{padding:4px 10px 4px 14px;color:#9fb0c3;font-size:12px}
.g{display:flex;justify-content:space-between;gap:8px;padding:4px 10px 4px 22px;cursor:pointer;border-left:2px solid transparent}
.g:hover{background:#161f28}.g.sel{background:#17222e;border-left-color:#1f6feb}
.g .nm{color:#c6d2de;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.g .sc{font-variant-numeric:tabular-nums;color:#8b98a8;min-width:40px;text-align:right}
.g.done .nm::before{content:"✓ ";color:#3fb950}.g.done .sc{color:#3fb950}
#log{font:12px/1.45 Consolas,monospace;white-space:pre-wrap;padding:8px 10px;color:#9fb0c3;margin:0}
.panel{padding:10px 12px;border-bottom:1px solid #1c242e;display:flex;gap:18px;flex-wrap:wrap}
.kv{min-width:110px}.kv b{display:block;color:#6f7d8c;font-weight:500;font-size:11px;text-transform:uppercase;letter-spacing:.4px}
.kv span{font-size:15px;font-variant-numeric:tabular-nums}
table{width:100%;border-collapse:collapse;font-size:12px}
th,td{padding:4px 10px;border-bottom:1px solid #1a222b;text-align:left}
th{color:#6f7d8c;font-weight:500;position:sticky;top:0;background:#121820}
td.n{font-variant-numeric:tabular-nums;text-align:right}
.empty{padding:16px;color:#5c6a78}
#aibar{display:flex;gap:8px;align-items:center;padding:8px 14px;border-bottom:1px solid #232c36;background:#12181f;flex-wrap:wrap}
#aibar input{font-size:12px;padding:4px 8px}
.tag{font-size:11px;letter-spacing:.12em;color:#7d8b9a;border:1px solid #2c3742;border-radius:4px;padding:2px 6px}
</style></head><body>
<header>
  <h1>UTALK STUDIO</h1>
  <span class="dot" id="dot"></span><span id="state">空闲</span>
  <select id="env"></select>
  <button onclick="newEnv()">＋ 新环境</button>
  <button id="loginBtn" onclick="doLogin()">登录 / 重登</button>
  <span id="loginInfo" style="color:#6f7d8c"></span>
  <span style="flex:1"></span>
  <button class="primary" onclick="run({groups:sel})">跑选中</button>
  <button onclick="run({unit:curUnit})">跑当前章</button>
  <button onclick="run({all:true})">全部未完成</button>
  <button class="ghost" onclick="stop()">停止</button>
  <button class="ghost" onclick="checkUpdate()" id="updBtn">检查更新</button>
  <span id="verTag" style="color:#5c6a78;font-size:12px"></span>
</header>
<div id="aibar">
  <span class="tag">内置浏览器</span>
  <button onclick="openShell()">打开内置浏览器</button>
  <button class="ghost" onclick="harvestShell()">已登录，抓取登录态</button>
  <span id="loginState" style="color:#8b98a8">未登录</span>
  <span id="shellName" style="color:#8b98a8;max-width:300px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap">—</span>
  <span id="loginMsg" style="color:#7fd1a0;flex:1;min-width:200px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap"></span>
</div>
<div id="aibar">
  <span class="tag">课程</span>
  <span id="courseName" style="color:#c6d2de;min-width:120px">—</span>
  <input id="courseUrl" placeholder="粘贴课程/课时链接（浏览器地址栏整条）" style="flex:1;min-width:260px">
  <button onclick="setCourse()">切换课程</button>
  <span id="courseState" style="color:#6f7d8c"></span>
</div>
<div id="aibar">
  <span class="tag">AI</span>
  <input id="aiBase" placeholder="接口地址 例如 https://api.openai.com/v1">
  <input id="aiModel" placeholder="模型 例如 gpt-4o-mini" style="width:170px">
  <input id="aiKey" placeholder="API Key（只存本机 ai.json）" type="password" style="width:240px">
  <button onclick="saveAI()">保存</button>
  <span id="aiState" style="color:#6f7d8c">—</span>
  <span style="color:#5c6a78;font-size:12px">陈述题 / 双人互动题会调模型生成答案；朗读题直接读原文</span>
</div>
<div id="aibar">
  <span class="tag">语音合成</span>
  <select id="ttsProvider" onchange="ttsProv()" style="font-size:12px;padding:4px 6px"
    title="选择语音合成后端：&#10;• Windows 内置 (SAPI)：离线、零密钥、免费，用系统装的中/英文语音，音质一般但最稳&#10;• MiMo TTS：小米开放平台，支持预置音色、文本设计音色、音频样本克隆，需 API Key&#10;• OpenAI 兼容：任何 /audio/speech 接口（OpenAI、Fish Audio、本地 TTS 网关…），需 base+model+voice+key">
    <option value="sapi" title="Windows 内置语音（SAPI5）。不需要联网和 Key，用系统里已安装的语音，默认 Microsoft Zira Desktop（英文女声）。配置：选这个后端 → 音色填系统语音名（如 Microsoft Zira Desktop / Microsoft David Desktop）→ 保存。缺点：音色少、机械感，SAPI 没有英文语音时会静默回退导致分数偏低。">Windows 内置 (SAPI)</option>
    <option value="mimo" title="小米 MiMo TTS。三种模型：&#10;• mimo-v2.5-tts —— 预置音色（Chloe / Mia / Milo / Dean / 冰糖 / 茉莉 / 苏打 / 白桦），英文题推荐 Chloe&#10;• mimo-v2.5-tts-voicedesign —— 用一句话描述音色，模型现场设计（不支持预置音色）&#10;• mimo-v2.5-tts-voiceclone —— 传一段 mp3/wav 样本（≤10 MB）克隆音色&#10;配置：选这个后端 → 选模型 → 填音色或样本路径 → Key 填 MiMo API Key（sk-…，也可留空沿用已保存的）→ 保存。接口默认 https://api.xiaomimimo.com/v1。">MiMo TTS</option>
    <option value="openai" title="任何 OpenAI 兼容的语音合成接口（POST {base}/audio/speech，返回音频二进制）。&#10;配置：选这个后端 → 模型填服务商的 TTS 模型名（如 gpt-4o-mini-tts）→ 音色填 voice 名（alloy / nova / echo…）→ Key 填该服务的密钥 → 保存。&#10;base 由 tts.json 的 openai.base 决定（默认 https://api.openai.com/v1），本地网关可在 tts.json 里改。">OpenAI 兼容</option>
  </select>
  <select id="ttsModelSel" onchange="ttsModel()" style="font-size:12px;padding:4px 6px;width:230px"
    title="MiMo 的合成模型：&#10;• mimo-v2.5-tts：用预置音色说话，最省事，英文题用 Chloe&#10;• mimo-v2.5-tts-voicedesign：用自然语言描述你想要的声音，由模型设计音色（user 消息里写描述）&#10;• mimo-v2.5-tts-voiceclone：上传/指定一段真实录音当音色，克隆出同一个人声（推荐先剪 10–30 秒干净人声；只支持 mp3/wav；Base64 后 ≤10 MB）&#10;选 voiceclone 后，「音色」一栏要填样本文件的完整路径。">
    <option value="mimo-v2.5-tts" title="预置音色模型：直接用官方音色（Chloe / Mia / Milo / Dean / 冰糖 / 茉莉 / 苏打 / 白桦），无需样本。配置：音色栏填音色名，如 Chloe。">mimo-v2.5-tts（预置音色）</option>
    <option value="mimo-v2.5-tts-voicedesign" title="音色设计模型：不给样本，用一句自然语言描述生成音色，例如「温柔的女声，语速偏慢，美式发音」。配置：音色栏可留空；描述写在 tts.json 的 mimo.style 里（或 --style 参数），程序会作为 user 消息发给模型。">mimo-v2.5-tts-voicedesign（文本设计音色）</option>
    <option value="mimo-v2.5-tts-voiceclone" title="音色克隆模型：传一段参考音频，克隆成同一个声音来说目标文本。&#10;配置步骤：&#10;1) 准备 10–30 秒干净人声，存成 .wav 或 .mp3（≤10 MB，无背景音乐）&#10;2) 「音色」栏填完整路径，例如 C:\samples\me.wav&#10;3) Key 填 MiMo API Key → 保存（界面会显示「克隆音色 · me.wav · 53 KB」）&#10;4) 跑课时日志确认 tts=mimo · voiceclone · me.wav&#10;原理：程序把样本转成 data:audio/wav;base64,… 填进 audio.voice。">mimo-v2.5-tts-voiceclone（音频样本克隆）</option>
  </select>
  <input id="ttsModel" placeholder="模型（OpenAI 兼容：gpt-4o-mini-tts）" style="width:230px;display:none"
    title="OpenAI 兼容后端的 TTS 模型名，例如 gpt-4o-mini-tts / tts-1 / fish-speech-1.5。填服务商文档里的模型 ID。">
  <input id="ttsVoice" placeholder="音色（Chloe / 冰糖 / Zira）或克隆样本路径 *.wav" style="flex:1;min-width:240px"
    title="音色 / 样本路径：&#10;• SAPI：系统语音名，如 Microsoft Zira Desktop&#10;• MiMo 预置模型：Chloe / Mia / Milo / Dean / 冰糖 / 茉莉 / 苏打 / 白桦&#10;• MiMo voiceclone：样本音频的完整路径（C:\samples\me.wav；mp3/wav；≤10 MB）&#10;• OpenAI 兼容：服务商的 voice 名，如 alloy / nova">
  <input id="ttsKey" placeholder="API Key（可留空沿用）" type="password" style="width:200px"
    title="该后端的密钥：&#10;• SAPI 不需要&#10;• MiMo：小米开放平台 API Key（sk-…），也可用环境变量 XIAOMI_API_KEY&#10;• OpenAI 兼容：服务商密钥&#10;留空表示沿用已保存的 Key（只存在本机 环境目录\tts.json）。">
  <button onclick="saveTTS()" title="把当前选择写入 环境目录\tts.json：provider、模型、音色/样本路径、Key。保存时会先校验克隆样本是否存在、格式（mp3/wav）与大小（≤10 MB），失败会在右侧红字说明。">保存</button>
  <span class="tag" style="cursor:help;background:#1d2733"
    title="怎么配：&#10;1) 选后端（SAPI 免配置；MiMo 需 Key；OpenAI 兼容需 base 可写 tts.json）&#10;2) MiMo 选模型：预置音色 / 文本设计 / 样本克隆&#10;3) 填音色或样本路径、填 Key&#10;4) 保存 → 右侧显示当前生效配置&#10;5) 跑任意课时，日志首行会打印 tts=…&#10;配置文件：&lt;环境&gt;\tts.json；模板 utalk\tts.example.json；命令行等价参数 --tts / --tts-model / --tts-clone / --tts-base / --tts-key">?</span>
  <span id="ttsState" style="color:#6f7d8c">—</span>
</div>
<div id="ttsHint" style="padding:0 14px 6px;color:#5c6a78;font-size:11px;background:#0f141a;border-bottom:1px solid #232c36">—</div>
<main>
  <section class="col">
    <div class="bar"><input id="filter" placeholder="筛选任务…" oninput="render()" style="flex:1">
      <label style="color:#8b98a8"><input type="checkbox" id="force"> 强制重跑</label></div>
    <div id="list"></div>
  </section>
  <section class="col">
    <div class="panel">
      <div class="kv"><b>当前组</b><span id="curGid">—</span></div>
      <div class="kv"><b>当前题目</b><span id="curQ">—</span></div>
      <div class="kv"><b>状态</b><span id="curSt">空闲</span></div>
      <div class="kv"><b>最近得分</b><span id="curSc">—</span></div>
      <div class="kv"><b>进度</b><span id="prog">—</span></div>
    </div>
    <div style="display:grid;grid-template-rows:1fr 220px;height:100%">
      <pre id="log"></pre>
      <div style="overflow:auto;border-top:1px solid #1c242e">
        <table><thead><tr><th>时间</th><th>组</th><th>状态</th><th class="n">得分</th></tr></thead><tbody id="hist"></tbody></table>
      </div>
    </div>
  </section>
</main>
<script>
let envs=[],units=[],sel='',curUnit='',curGid='',since=0,timer=null,groupsIndex={};
const $=id=>document.getElementById(id);
const q=new URLSearchParams(location.search);
async function api(p,opt){const r=await fetch(p,opt);return r.json()}
async function boot(){
  const d=await api('/api/envs');
  envs=d.envs||[];
  if(!envs.length){await api('/api/envs/create',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({name:'默认账号'})});return boot()}
  const saved=localStorage.getItem('env')||envs[0].id;
  $('env').innerHTML=envs.map(e=>`<option value="${e.id}" ${e.id===saved?'selected':''}>${e.name}${e.expired?' (过期)':''}</option>`).join('');
  $('env').onchange=()=>{localStorage.setItem('env',$('env').value);refresh(true);aiLoad();ttsLoad();courseLoad()};
  refresh(true);aiLoad();ttsLoad();courseLoad();loginPoll();bootUpdate();setInterval(refresh,1600);setInterval(shellPoll,2500);shellPoll();
}
async function courseLoad(){
  if(!curEnv())return;
  try{
    const c=await api('/api/course?env='+curEnv());
    $('courseName').textContent=c.name||(c.courseId||'').replace('course-v1:','');
    $('courseState').textContent=c.courseId?('classId '+c.classId):'';
  }catch(e){}
}
// 内置浏览器：app 模式窗口负责登录/选课；这里只"看"它在哪个课程/课时
let shellBusy=false, lastShellUrl='', lastShellCourse='';
async function openShell(){
  if(!curEnv())return;
  $('shellName').textContent='正在打开内置浏览器…';
  const r=await api('/api/shell',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({env:curEnv()})});
  if(!r.ok){$('shellName').textContent=r.error||'打开失败';return}
  $('shellName').textContent='已打开，请在里面登录 / 选课';
  shellBusy=true;
}
async function harvestShell(){
  if(!curEnv())return;
  $('loginMsg').style.color='#c6d2de';
  $('loginMsg').textContent='正在读取内置浏览器的登录态…（最多 15 秒）';
  const r=await api('/api/shell/harvest',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({env:curEnv()})});
  $('loginMsg').style.color=r.ok?'#7fd1a0':'#e08b7a';
  $('loginMsg').textContent=r.ok?(r.msg||'已抓取'):(r.error||'抓取失败');
  if(r.ok){refresh(true);courseLoad();loginPoll();}
}
async function loginPoll(){
  if(!curEnv())return;
  try{
    const st=await api('/api/login/status?env='+curEnv());
    if(st.busy){$('loginState').textContent='等待登录…';$('loginState').style.color='#e0c07a'}
    else if(st.logged){$('loginState').textContent='已登录'+(st.userId?' · uid '+st.userId:'');$('loginState').style.color='#7fd1a0'}
    else{$('loginState').textContent='未登录';$('loginState').style.color='#e08b7a'}
  }catch(e){}
}
async function shellPoll(){
  if(!curEnv())return;
  loginPoll();
  try{
    const s=await api('/api/shell?env='+curEnv());
    if(!s.open){$('shellName').textContent='窗口未打开';return}
    const u=s.url||'';
    if(u.includes('courseware/')) $('shellName').textContent='课时页 · '+(s.courseId||'')+(s.classId?' / '+s.classId:'');
    else if(u.includes('utalk')) $('shellName').textContent='Utalk 首页 / 课程页';
    else if(u) $('shellName').textContent=u.slice(0,90);
    // 检测到课程变了就自动切（不用再手动粘链接）；同一 URL 只尝试一次，避免失败刷屏
    if(s.courseId && s.courseId!==lastShellCourse && s.url!==lastShellUrl){
      lastShellUrl=s.url; lastShellCourse=s.courseId;
      const c=await api('/api/course?env='+curEnv());
      if(c.courseId!==s.courseId){
        $('courseState').textContent='检测到新课程，正在切换…';
        const r=await api('/api/course',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({env:curEnv(),url:u})});
        if(r.ok){$('courseState').textContent='已自动切换 · '+r.units+' 个单元';refresh(true)}
        else{$('courseState').textContent=r.error||'自动切换失败'}
      }
    }
  }catch(e){}
}
async function setCourse(){
  const u=$('courseUrl').value.trim();
  if(!u)return;
  $('courseState').textContent='读取目录…';
  const r=await api('/api/course',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({env:curEnv(),url:u})});
  if(r.ok){$('courseUrl').value='';$('courseState').textContent='已切换 · '+r.units+' 个单元';await courseLoad();refresh(true)}
  else{$('courseState').textContent=r.error||'切换失败'}
}
async function bootUpdate(){
  try{
    const st=await api('/api/update/status');
    if(st.version)$('verTag').textContent='v'+st.version;
    if(st.busy){updBox('正在更新到 '+(st.tag||'新版本'),st.stage||'…',false);updPoll(st.tag);return}
    if(st.pending&&st.pending.version&&st.version&&st.pending.version===st.version){
      $('verTag').textContent='v'+st.version+' · 刚更新';
      updBox('已更新到 v'+st.version,'旧进程已退出，新版本已经起来（v'+st.pending.from+' → v'+st.version+'）。',false);
      document.getElementById('updBar').style.width='100%';
      await api('/api/update/pending/clear',{method:'POST',headers:{'Content-Type':'application/json'},body:'{}'});
      setTimeout(()=>{const b=document.getElementById('updBox');if(b)b.remove()},6000);
    }else if(st.pending&&st.pending.version&&st.version&&st.pending.version!==st.version){
      updBox('更新没有生效','当前还在 v'+st.version+'，本来要更新到 v'+st.pending.version+'。请手动解压覆盖，或把 updates\\apply.log 发我。',true);
    }
  }catch(e){}
}
async function checkUpdate(){
  $('updBtn').textContent='检查中…';
  try{
    const r=await api('/api/update/check');
    $('updBtn').textContent='检查更新';
    if(!r.ok){updBox('检查更新失败',r.error||'网络不通（企业代理可能拦了 GitHub）',true);return}
    if(!r.newer){updBox('已是最新版本','当前 v'+r.current+'，GitHub 上没有更新的发布。',false);return}
    const sz=r.size?(' · '+(r.size/1048576).toFixed(1)+' MB'):'';
    if(confirm('发现新版本 v'+r.latest+'（当前 v'+r.current+'）'+sz+'\n\n'+(r.notes||'').slice(0,400)+'\n\n现在下载并更新？下载完成后应用会自动重启。')){
      const a=await api('/api/update/apply',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({url:r.url,tag:r.tag})});
      if(!a.ok){updBox('更新没能开始',a.error||'服务端拒绝',true);return}
      updBox('正在更新到 v'+r.latest,'准备下载…',false);
      updPoll(r.tag);
    }
  }catch(e){$('updBtn').textContent='检查更新';updBox('检查更新失败','连不上本地服务：'+e,true)}
}
let updTimer=null, updTarget='';
function updBox(title,text,err){
  let b=document.getElementById('updBox');
  if(!b){
    b=document.createElement('div');b.id='updBox';
    b.style.cssText='position:fixed;left:50%;top:14%;transform:translateX(-50%);z-index:99;width:460px;max-width:92vw;background:#151b22;border:1px solid #2a3440;border-radius:10px;padding:18px 20px;box-shadow:0 18px 48px rgba(0,0,0,.55);font-size:14px';
    b.innerHTML='<div id="updTitle" style="font-weight:600;margin-bottom:8px"></div><div id="updText" style="color:#9aa7b4;line-height:1.6;word-break:break-all"></div><div style="height:10px;background:#0d1218;border-radius:6px;margin:12px 0 6px"><div id="updBar" style="height:10px;width:0;background:#2f81f7;border-radius:6px;transition:width .3s"></div></div><div style="display:flex;justify-content:space-between;align-items:center"><span id="updPct" style="color:#5c6a78;font-size:12px"></span><button class="ghost" onclick="document.getElementById(\'updBox\').remove()">关闭</button></div>';
    document.body.appendChild(b);
  }
  document.getElementById('updTitle').textContent=title;
  document.getElementById('updTitle').style.color=err?'#e08b7a':'#c6d2de';
  document.getElementById('updText').textContent=text||'';
  if(err){document.getElementById('updBar').style.width='0';document.getElementById('updPct').textContent='';}
}
function updPoll(tag){
  updTarget=tag; if(updTimer)clearInterval(updTimer);
  let lastSee=Date.now(), down=false;
  updTimer=setInterval(async()=>{
    try{
      const st=await api('/api/update/status');
      down=false; lastSee=Date.now();
      updBox('正在更新到 '+(st.tag||updTarget||'新版本'), st.stage||'…', !!st.error);
      const pct=st.total>0?st.pct:(st.busy?0:100);
      document.getElementById('updBar').style.width=Math.max(0,Math.min(100,pct))+'%';
      document.getElementById('updPct').textContent=st.total>0?pct.toFixed(0)+'%':'';
      if(st.error){clearInterval(updTimer);updTimer=null;alert('更新失败：'+st.error);return}
      if(st.pending && st.pending.version && st.version && st.pending.version===st.version){
        clearInterval(updTimer);updTimer=null;
        updBox('已更新到 v'+st.version,'新版本已启动，正在刷新页面…',false);
        document.getElementById('updBar').style.width='100%';
        await api('/api/update/pending/clear',{method:'POST',headers:{'Content-Type':'application/json'},body:'{}'});
        setTimeout(()=>location.reload(),900);
      }
    }catch(e){
      if(!down){down=true;updBox('应用正在重启…','旧进程已退出，等待新版本起来（最多 30 秒）…',false)}
      if(Date.now()-lastSee>45000){clearInterval(updTimer);updTimer=null;updBox('没等到应用重启','升级脚本可能没跑起来。手动启动 utalk-studio.exe 即可；详情见 updates\\apply.log',true)}
    }
  },500);
}
async function aiLoad(){
  if(!curEnv())return;
  try{
    const a=await api('/api/ai?env='+curEnv());
    $('aiBase').value=a.base||'';$('aiModel').value=a.model||'';
    $('aiKey').value='';
    $('aiKey').placeholder=a.hasKey?('已保存 '+a.keyMask+'（留空不改）'):'API Key（只存本机 ai.json）';
    const on=!!(a.hasKey&&a.base&&a.model);
    $('aiState').textContent=on?('已配置 · '+a.model):'未配置 · 陈述/互动题回退课程原文';
    $('aiState').style.color=on?'#3fb950':'#d29922';
  }catch(e){}
}
async function saveAI(){
  const body={env:curEnv(),base:$('aiBase').value.trim(),model:$('aiModel').value.trim(),key:$('aiKey').value.trim()};
  const r=await api('/api/ai',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)});
  if(r.ok){$('aiKey').value='';aiLoad()}else alert(r.error||'保存失败');
}
function curEnv(){return $('env').value}
async function ttsLoad(){
  if(!curEnv())return;
  try{
    const t=await api('/api/tts?env='+curEnv());
    $('ttsProvider').value=t.provider||'sapi';
    const m=t.mimo||{},o=t.openai||{},s=t.sapi||{};
    if((t.provider||'sapi')==='openai'){$('ttsModelSel').style.display='none';$('ttsModel').style.display='';$('ttsModel').value=o.model||'';$('ttsVoice').value=o.voice||'';$('ttsKey').placeholder=o.hasKey?('已保存 '+o.keyMask+'（留空不改）'):'API Key';}
    else if(t.provider==='mimo'){$('ttsModelSel').style.display='';$('ttsModel').style.display='none';$('ttsModelSel').value=m.model||'mimo-v2.5-tts';$('ttsVoice').value=m.voice||'';$('ttsKey').placeholder=m.hasKey?('已保存 '+m.keyMask+'（留空不改）'):'MiMo API Key';}
    else {$('ttsModelSel').style.display='none';$('ttsModel').style.display='none';$('ttsVoice').value=s.voice||'';$('ttsKey').placeholder='SAPI 不需要 Key';}
    $('ttsKey').value='';
    let msg='';
    if(t.provider==='sapi') msg='Windows 内置语音 · 不联网 · 零密钥';
    else if(t.provider==='mimo') msg=t.clone?('克隆音色 · '+t.sample):('MiMo · '+(m.model||''));
    else msg='OpenAI 兼容 · '+(o.model||'');
    if(t.sample&&String(t.sample).startsWith('!')){$('ttsState').textContent=t.sample; $('ttsState').style.color='#e08b7a';}
    else {$('ttsState').textContent=msg+'（保存后生效）'; $('ttsState').style.color='#8b98a8';}
    ttsProv();
  }catch(e){}
}
const TTS_HINTS={
  sapi:'SAPI：离线免费，音色用系统语音名（Microsoft Zira Desktop / Microsoft David Desktop）。系统没有英文语音会静默回退，分数会掉 —— 这种情况改用 MiMo。',
  'mimo-v2.5-tts':'mimo-v2.5-tts：预置音色，最省事。英文口语题推荐 Chloe（女声）/ Milo（男声），中文可用 冰糖、苏打。配置：音色填音色名 + 填 MiMo Key → 保存。',
  'mimo-v2.5-tts-voicedesign':'voicedesign：不给样本，用一句话描述想要的声音（如「温柔女声、语速偏慢、美式发音」）。描述写在 tts.json 的 mimo.style 或命令行 --style；音色栏可留空。',
  'mimo-v2.5-tts-voiceclone':'voiceclone：音色栏填一段真实录音的完整路径（C:\\samples\\me.wav，mp3/wav，≤10 MB，10–30 秒干净人声最佳）。保存后状态显示「克隆音色 · me.wav · 53 KB」，跑课日志为 tts=mimo · voiceclone · me.wav。',
  openai:'OpenAI 兼容：模型填服务商的 TTS 模型（gpt-4o-mini-tts 等），音色填 voice 名（alloy/nova…），Key 填该服务密钥；base 在 tts.json 的 openai.base 改。',
};
function ttsProv(){
  const p=$('ttsProvider').value;
  const hint=$('ttsHint'), vm=$('ttsModelSel'), vi=$('ttsModel');
  if(p==='sapi'){
    vm.style.display='none';vi.style.display='none';
    $('ttsVoice').placeholder='音色（Microsoft Zira Desktop / Microsoft David Desktop）';
    $('ttsVoice').title='SAPI 音色：填系统已安装的语音名。英文题用 Microsoft Zira Desktop（女）/ Microsoft David Desktop（男）；中文用 Microsoft Huihui Desktop。';
    hint.textContent=TTS_HINTS.sapi;
  } else if(p==='mimo'){
    vm.style.display='';vi.style.display='none';
    ttsModel();
  } else {
    vm.style.display='none';vi.style.display='';
    if(!vi.value) vi.value='gpt-4o-mini-tts';
    $('ttsVoice').placeholder='音色（alloy / nova / echo …）';
    $('ttsVoice').title='OpenAI 兼容后端的 voice 名，例如 alloy / nova / shimmer（OpenAI），或服务商自定义的声音 ID。';
    hint.textContent=TTS_HINTS.openai;
  }
}
function ttsModel(){
  const model=$('ttsModelSel').value, hint=$('ttsHint'), vi=$('ttsVoice');
  if(model==='mimo-v2.5-tts-voiceclone'){
    vi.placeholder='克隆样本路径 C:\\samples\\me.wav（mp3/wav，≤10 MB）';
    vi.title='voiceclone 需要样本音频：填 mp3/wav 的完整路径（10–30 秒干净人声最佳，≤10 MB）。程序会转成 data:audio/wav;base64,… 传给 MiMo。点保存会先校验文件。';
  } else if(model==='mimo-v2.5-tts-voicedesign'){
    vi.placeholder='音色描述（可留空，写在 tts.json 的 mimo.style）';
    vi.title='voicedesign 不用样本：这里可留空；声音描述写在 tts.json 的 mimo.style（或 --style），作为 user 消息发给模型。';
  } else {
    vi.placeholder='音色（Chloe / Mia / Milo / Dean / 冰糖 …）';
    vi.title='预置音色：Chloe（英文女）/ Mia（英文女）/ Milo（英文男）/ Dean（英文男）/ 冰糖、茉莉（中文女）/ 苏打、白桦（中文男）。';
  }
  hint.textContent=TTS_HINTS[model]||'';
}
async function saveTTS(){
  const p=$('ttsProvider').value;
  const body={env:curEnv(),provider:p};
  if(p==='sapi') body.sapi={voice:$('ttsVoice').value.trim()};
  else if(p==='mimo'){
    const v=$('ttsVoice').value.trim();
    const model=$('ttsModelSel').value||'mimo-v2.5-tts';
    if(model.includes('voiceclone')&&!/\.(mp3|wav)$/i.test(v)){$('ttsState').textContent='选 voiceclone 时「音色」要填样本音频的完整路径（.wav/.mp3）';$('ttsState').style.color='#e08b7a';return}
    body.mimo={model,voice:v};
    const k=$('ttsKey').value.trim(); if(k) body.mimo.key=k;
    if(model.includes('voiceclone')) $('ttsState').textContent='检查样本…';
  } else {
    body.openai={model:$('ttsModel').value.trim(),voice:$('ttsVoice').value.trim()};
    const k=$('ttsKey').value.trim(); if(k) body.openai.key=k;
  }
  const r=await api('/api/tts',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)});
  if(r.ok){$('ttsKey').value='';ttsLoad()}else{$('ttsState').textContent=r.error||'保存失败';$('ttsState').style.color='#e08b7a'}
}
async function refresh(reset){
  if(!curEnv())return;
  const st=await api('/api/login/status?env='+curEnv());
  $('loginInfo').textContent=st.logged?('已登录 · 到期 '+new Date(st.expire*1000).toLocaleDateString()):(st.busy?('等待登录… '+(st.msg||'')):(st.msg||'未登录'));
  if(reset){const g=await api('/api/groups?env='+curEnv());units=g.units||[];render();const h=await api('/api/history?env='+curEnv());renderHist(h.rows||[]);since=0}
  const l=await api('/api/log?env='+curEnv()+'&since='+since);
  if(l.lines&&l.lines.length){$('log').textContent+=(l.lines.join('\n')+'\n');since=l.total;$('log').scrollTop=$('log').scrollHeight;parse(l.lines)}
  $('dot').className='dot'+(l.active?' run':(st.logged?' on':''));
  $('state').textContent=l.active?'运行中':'空闲';
  $('curSt').textContent=l.active?'音频生成 / 评测中':'空闲';
}
function parse(lines){
  for(const s of lines){
    const m=s.match(/(u\d+g\d+)/);if(m){curGid=m[1];$('curGid').textContent=curGid}
    const qm=s.match(/\[(\d+)\/(\d+)\]/);if(qm){$('curQ').textContent=qm[1]+' / '+qm[2];$('prog').textContent=Math.round(qm[1]/qm[2]*100)+'%'}
    const sm=s.match(/(?:score_avg|均分|score)\s*[=:]\s*([\d.]+)/i);if(sm){$('curSc').textContent=sm[1];$('curSc').style.color=Number(sm[1])>=85?'#3fb950':'#d29922'}
    const em=s.match(/^\[exit (\d+)\]$/);if(em){setTimeout(()=>refresh(true),400)}
  }
}
function render(){
  const f=$('filter').value.toLowerCase();
  let html='';
  for(const u of units){
    let body='';
    for(const n of u.nodes){
      const gs=(n.groups||[]).filter(g=>!f||(g.gid+' '+(g.name||'')).toLowerCase().includes(f));
      if(!gs.length)continue;
      body+=`<div class="node">${(n.name||'').trim()}</div>`;
      for(const g of gs){
        groupsIndex[g.gid]=g;
        body+=`<div class="g ${g.done?'done':''} ${g.gid===sel?'sel':''}" data-g="${g.gid}" data-u="${u.id}" onclick="pick('${g.gid}','${u.id}')">
          <span class="nm">${g.name||''} · ${g.gid}</span><span class="sc">${g.score!=null?g.score:(g.done?'✓':'')}</span></div>`;
      }
    }
    if(body)html+=`<div class="unit">${u.caption||u.id}</div>${body}`;
  }
  $('list').innerHTML=html||'<div class="empty">还没有目录，先在环境里跑一次（会自动拉取课时表）</div>';
}
function pick(g,u){sel=g;curUnit=u;render()}
function renderHist(rows){
  $('hist').innerHTML=rows.length?rows.map(r=>`<tr><td>${new Date((r.t||0)*1000).toLocaleString()}</td><td>${r.gid||''}</td><td>${r.status||''}</td><td class="n">${r.score??''}</td></tr>`).join(''):'<tr><td colspan="4" class="empty">暂无记录</td></tr>';
}
async function doLogin(){
  const d=await api('/api/login',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({env:curEnv()})});
  if(d.busy)$('loginInfo').textContent='已打开浏览器，请登录后自动完成…';
}
async function run(o){
  if(o.groups!==undefined&&!o.groups)return alert('先选一个任务');
  const body={env:curEnv(),force:$('force').checked,...o};
  $('log').textContent='';since=0;
  const d=await api('/api/run',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)});
  if(!d.ok){
    $('log').textContent='[启动失败] '+(d.error||'未知原因')+'\n';
    alert(d.error||'启动失败');
  }else{
    $('log').textContent='已启动，正在等第一行日志…\n';
  }
}
async function stop(){await api('/api/stop',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({env:curEnv()})})}
async function newEnv(){
  const n=prompt('环境名称（例如 账号A）');if(!n)return;
  const d=await api('/api/envs/create',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({name:n})});
  if(d.ok){localStorage.setItem('env',d.id);location.reload()}
}
boot();
</script></body></html>"#;

// 单页 UI，无框架。分区固定为：顶部（账号 / 运行状态 / 更新）→ 准备三步（登录 / 课程 / 语音·AI）→ 左任务、右运行。
// 设置（课程 / AI / 语音合成）收进右侧抽屉，默认不占主界面。接口与行为与旧版一致。
pub const PAGE: &str = r##"<!doctype html><html lang="zh-CN"><head><meta charset="utf-8">
<title>Utalk Studio</title><meta name="viewport" content="width=device-width,initial-scale=1">
<style>
:root{--bg:#0f1216;--panel:#131920;--panel2:#151d26;--line:#222a33;--line2:#1a222b;--txt:#d8dee6;--dim:#8b98a8;--mute:#5c6a78;--acc:#1f6feb;--ok:#3fb950;--warn:#d29922;--bad:#e08b7a}
*{box-sizing:border-box}
html,body{height:100%}
body{margin:0;font:13px/1.5 "Segoe UI","Microsoft YaHei",sans-serif;background:var(--bg);color:var(--txt);display:flex;flex-direction:column;overflow:hidden}
select,input,button{font:inherit;color:var(--txt);background:#1a222c;border:1px solid #2c3742;border-radius:6px;padding:5px 9px;outline:none}
button{cursor:pointer}
button:hover:not(:disabled){background:#22303d}
button:disabled{opacity:.4;cursor:not-allowed}
button.primary{background:var(--acc);border-color:var(--acc);color:#fff}
button.primary:hover:not(:disabled){background:#2a7cf5}
button.ghost{background:transparent}
button.danger{color:#f0a79a;border-color:#4a2f2b;background:transparent}
button.danger:hover:not(:disabled){background:#2b1d1c}
input:focus,select:focus,button:focus-visible{border-color:#3d5a80}
header{display:flex;gap:12px;align-items:center;padding:9px 14px;border-bottom:1px solid var(--line);background:var(--panel);flex:none}
.brand{display:flex;align-items:baseline;gap:8px}
.brand b{font-size:14px;letter-spacing:.6px}
.brand span{color:var(--mute);font-size:12px}
.hsep{width:1px;height:18px;background:var(--line);flex:none}
.field{display:flex;align-items:center;gap:7px;min-width:0}
.field>span.lbl{color:var(--dim);font-size:12px;white-space:nowrap}
.dot{width:8px;height:8px;border-radius:50%;background:#3d4753;display:inline-block;flex:none}
.dot.on{background:var(--ok);box-shadow:0 0 6px var(--ok)}
.dot.run{background:var(--warn);box-shadow:0 0 6px var(--warn)}
#state{font-weight:600;white-space:nowrap}
#loginInfo{color:var(--dim);font-size:12px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
#guide{display:none;padding:9px 14px;background:#172030;border-bottom:1px solid #2a3a4d;color:#c6d2de;font-size:12.5px;gap:6px 16px;flex-wrap:wrap;align-items:center;flex:none}
body.needlogin #guide{display:flex}
#guide b{color:#fff}
#guide i{font-style:normal;color:#8fb4ff;font-weight:600;margin-right:4px}
#prep{display:grid;grid-template-columns:1.5fr 1fr 1fr;gap:1px;background:var(--line);border-bottom:1px solid var(--line);flex:none}
#prep>div{background:var(--panel2);padding:7px 12px;display:flex;align-items:center;gap:8px;flex-wrap:wrap;min-height:44px}
.step .n{width:18px;height:18px;border-radius:50%;background:#263241;color:#9fb0c3;font-size:11px;display:inline-flex;align-items:center;justify-content:center;flex:none}
.step.ok .n{background:var(--ok);color:#06130a}
.step.bad .n{background:#6b3730;color:#ffd9d0}
.step.wait .n{background:var(--warn);color:#1a1203}
.step>b{font-weight:600;white-space:nowrap;margin-right:2px}
.st{color:var(--dim);font-size:12px;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
#shellName{max-width:240px}
#loginMsg{flex:1;min-width:140px}
main{flex:1;min-height:0;display:grid;grid-template-columns:minmax(320px,400px) 1fr;gap:1px;background:var(--line)}
section{background:var(--bg);min-height:0;display:flex;flex-direction:column;overflow:auto}
.colhead{display:flex;align-items:center;gap:10px;padding:8px 12px;border-bottom:1px solid var(--line2);flex:none}
.colhead b{font-size:13px}
.colhead span{color:var(--dim);font-size:12px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.bar{display:flex;gap:6px;padding:8px 12px;border-bottom:1px solid var(--line2);flex-wrap:wrap;align-items:center;flex:none}
.bar input#filter{flex:1;min-width:120px}
.chk{color:var(--dim);font-size:12px;display:flex;align-items:center;gap:5px;cursor:pointer;white-space:nowrap}
.progline{height:3px;background:#161d25;flex:none}
#progBar{height:3px;width:0;background:var(--ok);transition:width .3s}
#list{flex:1;overflow:auto}
.unit{padding:6px 12px;color:#8b98a8;font-weight:600;border-bottom:1px solid #161d25;position:sticky;top:0;background:#121820;z-index:2}
.node{padding:4px 12px 4px 16px;color:#9fb0c3;font-size:12px}
.g{display:flex;justify-content:space-between;gap:8px;padding:4px 12px 4px 24px;cursor:pointer;border-left:2px solid transparent}
.g:hover{background:#161f28}
.g.sel{background:#17222e;border-left-color:var(--acc)}
.g .nm{color:#c6d2de;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.g .sc{font-variant-numeric:tabular-nums;color:#8b98a8;min-width:40px;text-align:right}
.g.done .nm::before{content:"✓ ";color:var(--ok)}
.g.done .sc{color:var(--ok)}
.panel{display:grid;grid-template-columns:repeat(5,minmax(0,1fr));gap:12px;padding:10px 12px;border-bottom:1px solid var(--line2);flex:none}
.kv{min-width:0}
.kv b{display:block;color:#6f7d8c;font-weight:500;font-size:11px;letter-spacing:.4px}
.kv span{font-size:15px;font-variant-numeric:tabular-nums}
.split{flex:1;min-height:0;display:grid;grid-template-rows:minmax(90px,1fr) 200px}
.pane{display:flex;flex-direction:column;min-height:0}
.pane+.pane{border-top:1px solid var(--line2)}
.panehead{padding:6px 12px;color:#6f7d8c;font-size:11px;letter-spacing:.4px;border-bottom:1px solid var(--line2);background:var(--panel);flex:none}
#log{flex:1;overflow:auto;font:12px/1.45 Consolas,monospace;white-space:pre-wrap;padding:8px 12px;color:#9fb0c3;margin:0}
.tblwrap{flex:1;overflow:auto}
table{width:100%;border-collapse:collapse;font-size:12px}
th,td{padding:4px 12px;border-bottom:1px solid var(--line2);text-align:left}
th{color:#6f7d8c;font-weight:500;position:sticky;top:0;background:var(--panel)}
td.n{font-variant-numeric:tabular-nums;text-align:right}
.empty{padding:16px;color:var(--mute)}
#mask{display:none;position:fixed;inset:0;background:rgba(0,0,0,.45);z-index:40}
#mask.open{display:block}
#drawer{position:fixed;top:0;right:0;bottom:0;width:540px;max-width:94vw;background:var(--panel);border-left:1px solid var(--line);z-index:41;display:none;flex-direction:column;box-shadow:-16px 0 40px rgba(0,0,0,.5)}
#drawer.open{display:flex}
.dhead{display:flex;align-items:center;gap:10px;padding:10px 14px;border-bottom:1px solid var(--line);flex:none}
.tabs{display:flex;gap:2px;padding:0 10px;border-bottom:1px solid var(--line);flex:none}
.tabs button{border:0;border-bottom:2px solid transparent;border-radius:0;background:transparent;padding:8px 12px;color:var(--dim)}
.tabs button:hover:not(:disabled){background:transparent;color:#fff}
.tabs button.on{color:#fff;border-bottom-color:var(--acc)}
.dbody{flex:1;overflow:auto;padding:14px}
.tab{display:none}
.row{display:flex;gap:8px;align-items:center;margin-bottom:10px;flex-wrap:wrap}
.row>label{width:88px;color:var(--dim);font-size:12px;flex:none}
.row>input,.row>select{flex:1;min-width:180px}
.row>button{flex:none}
.hint{color:var(--mute);font-size:12px;line-height:1.65;margin:10px 0 0;word-break:break-all}
.hint b{color:var(--dim);font-weight:600}
.tag{font-size:11px;letter-spacing:.12em;color:#7d8b9a;border:1px solid #2c3742;border-radius:4px;padding:2px 6px}
</style></head><body>
<header>
  <div class="brand"><b>UTALK STUDIO</b><span id="verTag"></span></div>
  <span class="hsep"></span>
  <div class="field"><span class="lbl">账号</span><select id="env"></select>
    <button onclick="newEnv()" title="新增一个账号环境。每个环境的登录态、课程、语音与 AI 配置互相独立。">＋ 新账号</button></div>
  <span class="hsep"></span>
  <div class="field"><span class="dot" id="dot"></span><span id="state">空闲</span><span id="loginInfo"></span></div>
  <span style="flex:1"></span>
  <button class="ghost" onclick="checkUpdate()" id="updBtn">检查更新</button>
  <button onclick="openSettings('tts')" title="课程 / AI / 语音合成 都在这里">设置</button>
</header>

<div id="guide">
  <b>三步开跑</b>
  <span><i>①</i>「打开内置浏览器」并在里面登录 Utalk（滑块手动过一次）</span>
  <span><i>②</i>回这里点「抓取登录态」，第 1 步变绿</span>
  <span><i>③</i>左侧点任务 → 右侧点「跑选中」</span>
</div>

<div id="prep">
  <div class="step" id="stLogin">
    <span class="n">1</span><b>登录</b>
    <button onclick="openShell()" title="打开一个独立的内置浏览器窗口（自己的 profile），在里面登录 / 选课">打开内置浏览器</button>
    <button onclick="harvestShell()" title="在内置浏览器里登录完成后点这个：把 cookie 与登录态存到当前账号环境">抓取登录态</button>
    <button class="ghost" onclick="doLogin()" title="用系统默认浏览器走一遍登录（旧方式）。内置浏览器抓取更稳，一般用左边两个按钮。">系统浏览器登录</button>
    <span class="st" id="loginState">未登录</span>
    <span class="st" id="shellName">—</span>
    <span class="st" id="loginMsg"></span>
  </div>
  <div class="step" id="stCourse">
    <span class="n">2</span><b>课程</b>
    <span class="st" id="courseName">—</span>
    <span class="st" id="courseState"></span>
    <span style="flex:1"></span>
    <button class="ghost" onclick="openSettings('course')">切换课程</button>
  </div>
  <div class="step" id="stVoice">
    <span class="n">3</span><b>语音 / AI</b>
    <span class="st" id="cfgVoice">语音：—</span>
    <span class="st" id="cfgAI">AI：—</span>
    <span style="flex:1"></span>
    <button class="ghost" onclick="openSettings('tts')">配置</button>
  </div>
</div>

<main>
  <section>
    <div class="colhead"><b>任务</b><span id="progTxt">—</span></div>
    <div class="bar"><input id="filter" placeholder="筛选任务（组号或名称）" oninput="render()"></div>
    <div class="progline"><div id="progBar"></div></div>
    <div id="list"></div>
  </section>
  <section>
    <div class="colhead"><b>运行</b><span id="selInfo">未选择任务</span></div>
    <div class="bar">
      <button class="primary" id="btnSel" onclick="run({groups:sel})" disabled title="只跑左侧选中的那一个任务组">跑选中</button>
      <button id="btnUnit" onclick="run({unit:curUnit})" disabled title="跑选中任务所在的整章">跑当前章</button>
      <button onclick="run({all:true})" title="跑课程里所有还没完成的任务组">全部未完成</button>
      <button class="danger" onclick="stop()">停止</button>
      <span style="flex:1"></span>
      <label class="chk" title="勾上后，已经做过的任务也会重做并覆盖原分数"><input type="checkbox" id="force"> 强制重跑</label>
    </div>
    <div class="panel">
      <div class="kv"><b>当前组</b><span id="curGid">—</span></div>
      <div class="kv"><b>当前题目</b><span id="curQ">—</span></div>
      <div class="kv"><b>状态</b><span id="curSt">空闲</span></div>
      <div class="kv"><b>最近得分</b><span id="curSc">—</span></div>
      <div class="kv"><b>本题进度</b><span id="prog">—</span></div>
    </div>
    <div class="split">
      <div class="pane"><div class="panehead">运行日志</div><pre id="log"></pre></div>
      <div class="pane"><div class="panehead">历史记录</div>
        <div class="tblwrap"><table><thead><tr><th>时间</th><th>组</th><th>状态</th><th class="n">得分</th></tr></thead><tbody id="hist"></tbody></table></div>
      </div>
    </div>
  </section>
</main>

<div id="mask" onclick="closeSettings()"></div>
<aside id="drawer">
  <div class="dhead"><b>设置</b><span class="st">只影响当前账号环境</span><span style="flex:1"></span>
    <button class="ghost" onclick="closeSettings()">关闭</button></div>
  <div class="tabs">
    <button id="tabBtn-course" onclick="showTab('course')">课程</button>
    <button id="tabBtn-ai" onclick="showTab('ai')">AI</button>
    <button id="tabBtn-tts" onclick="showTab('tts')">语音合成</button>
  </div>
  <div class="dbody">
    <div class="tab" id="tab-course">
      <div class="row"><label>当前课程</label><span class="st" id="courseInfo" style="white-space:normal">—</span></div>
      <div class="row"><label>课程链接</label><input id="courseUrl" placeholder="粘贴课程/课时链接（浏览器地址栏整条）"></div>
      <div class="row"><label></label><button class="primary" onclick="setCourse()">切换课程</button><span class="st" id="courseMsg"></span></div>
      <div class="hint">
        <b>怎么换课：</b>在内置浏览器里打开目标课程的任意一个课时，程序会自动识别并切换；也可以把地址栏整条链接粘到上面手动切。<br>
        链接里要有 <b>course-v1:…</b> 和 <b>cid=…</b>，只粘其中一段会沿用另一段的旧值。
      </div>
    </div>
    <div class="tab" id="tab-ai">
      <div class="row"><label>接口地址</label><input id="aiBase" placeholder="例如 https://api.openai.com/v1"></div>
      <div class="row"><label>模型</label><input id="aiModel" placeholder="例如 gpt-4o-mini"></div>
      <div class="row"><label>API Key</label><input id="aiKey" placeholder="只存本机 ai.json" type="password"></div>
      <div class="row"><label></label><button class="primary" onclick="saveAI()">保存</button><span class="st" id="aiState">—</span></div>
      <div class="hint">
        只有<b>陈述题 / 双人互动题</b>（要自己组织答案的）会调模型生成；朗读题永远直接读原文，不花钱。<br>
        接口地址要带版本段（如 <b>/v1</b>），不要带 <b>/chat/completions</b>。留空 Key 表示沿用已保存的。
      </div>
    </div>
    <div class="tab" id="tab-tts">
      <div class="row"><label>后端</label>
        <select id="ttsProvider" onchange="ttsProv()"
          title="选择语音合成后端：&#10;• Windows 内置 (SAPI)：离线、零密钥、免费，用系统装的中/英文语音，音质一般但最稳&#10;• MiMo TTS：小米开放平台，支持预置音色、文本设计音色、音频样本克隆，需 API Key&#10;• OpenAI 兼容：任何 /audio/speech 接口（OpenAI、Fish Audio、本地 TTS 网关…），需 base+model+voice+key">
          <option value="sapi" title="Windows 内置语音（SAPI5）。不需要联网和 Key，用系统里已安装的语音，默认 Microsoft Zira Desktop（英文女声）。配置：选这个后端 → 音色填系统语音名（如 Microsoft Zira Desktop / Microsoft David Desktop）→ 保存。缺点：音色少、机械感，SAPI 没有英文语音时会静默回退导致分数偏低。">Windows 内置 (SAPI)</option>
          <option value="mimo" title="小米 MiMo TTS。三种模型：&#10;• mimo-v2.5-tts —— 预置音色（Chloe / Mia / Milo / Dean / 冰糖 / 茉莉 / 苏打 / 白桦），英文题推荐 Chloe&#10;• mimo-v2.5-tts-voicedesign —— 用一句话描述音色，模型现场设计（不支持预置音色）&#10;• mimo-v2.5-tts-voiceclone —— 传一段 mp3/wav 样本（≤10 MB）克隆音色&#10;配置：选这个后端 → 选模型 → 填音色或样本路径 → Key 填 MiMo API Key（sk-…，也可留空沿用已保存的）→ 保存。接口默认 https://api.xiaomimimo.com/v1。">MiMo TTS</option>
          <option value="openai" title="任何 OpenAI 兼容的语音合成接口（POST {base}/audio/speech，返回音频二进制）。&#10;配置：选这个后端 → 模型填服务商的 TTS 模型名（如 gpt-4o-mini-tts）→ 音色填 voice 名（alloy / nova / echo…）→ Key 填该服务的密钥 → 保存。&#10;base 由 tts.json 的 openai.base 决定（默认 https://api.openai.com/v1），本地网关可在 tts.json 里改。">OpenAI 兼容</option>
        </select></div>
      <div class="row"><label>模型</label>
        <select id="ttsModelSel" onchange="ttsModel()"
          title="MiMo 的合成模型：&#10;• mimo-v2.5-tts：用预置音色说话，最省事，英文题用 Chloe&#10;• mimo-v2.5-tts-voicedesign：用自然语言描述你想要的声音，由模型设计音色（user 消息里写描述）&#10;• mimo-v2.5-tts-voiceclone：上传/指定一段真实录音当音色，克隆出同一个人声（推荐先剪 10–30 秒干净人声；只支持 mp3/wav；Base64 后 ≤10 MB）&#10;选 voiceclone 后，「音色」一栏要填样本文件的完整路径。">
          <option value="mimo-v2.5-tts" title="预置音色模型：直接用官方音色（Chloe / Mia / Milo / Dean / 冰糖 / 茉莉 / 苏打 / 白桦），无需样本。配置：音色栏填音色名，如 Chloe。">mimo-v2.5-tts（预置音色）</option>
          <option value="mimo-v2.5-tts-voicedesign" title="音色设计模型：不给样本，用一句自然语言描述生成音色，例如「温柔的女声，语速偏慢，美式发音」。配置：音色栏可留空；描述写在 tts.json 的 mimo.style 里（或 --style 参数），程序会作为 user 消息发给模型。">mimo-v2.5-tts-voicedesign（文本设计音色）</option>
          <option value="mimo-v2.5-tts-voiceclone" title="音色克隆模型：传一段参考音频，克隆成同一个声音来说目标文本。&#10;配置步骤：&#10;1) 准备 10–30 秒干净人声，存成 .wav 或 .mp3（≤10 MB，无背景音乐）&#10;2) 「音色」栏填完整路径，例如 C:\samples\me.wav&#10;3) Key 填 MiMo API Key → 保存（界面会显示「克隆音色 · me.wav · 53 KB」）&#10;4) 跑课时日志确认 tts=mimo · voiceclone · me.wav&#10;原理：程序把样本转成 data:audio/wav;base64,… 填进 audio.voice。">mimo-v2.5-tts-voiceclone（音频样本克隆）</option>
        </select>
        <input id="ttsModel" placeholder="模型（OpenAI 兼容：gpt-4o-mini-tts）" style="display:none"
          title="OpenAI 兼容后端的 TTS 模型名，例如 gpt-4o-mini-tts / tts-1 / fish-speech-1.5。填服务商文档里的模型 ID。"></div>
      <div class="row"><label>音色 / 样本</label>
        <input id="ttsVoice" placeholder="音色（Chloe / 冰糖 / Zira）或克隆样本路径 *.wav"
          title="音色 / 样本路径：&#10;• SAPI：系统语音名，如 Microsoft Zira Desktop&#10;• MiMo 预置模型：Chloe / Mia / Milo / Dean / 冰糖 / 茉莉 / 苏打 / 白桦&#10;• MiMo voiceclone：样本音频的完整路径（C:\samples\me.wav；mp3/wav；≤10 MB）&#10;• OpenAI 兼容：服务商的 voice 名，如 alloy / nova"></div>
      <div class="row"><label>API Key</label>
        <input id="ttsKey" placeholder="API Key（可留空沿用）" type="password"
          title="该后端的密钥：&#10;• SAPI 不需要&#10;• MiMo：小米开放平台 API Key（sk-…），也可用环境变量 XIAOMI_API_KEY&#10;• OpenAI 兼容：服务商密钥&#10;留空表示沿用已保存的 Key（只存在本机 环境目录\tts.json）。"></div>
      <div class="row"><label></label>
        <button class="primary" onclick="saveTTS()" title="把当前选择写入 环境目录\tts.json：provider、模型、音色/样本路径、Key。保存时会先校验克隆样本是否存在、格式（mp3/wav）与大小（≤10 MB），失败会在右边红字说明。">保存</button>
        <span class="tag" style="cursor:help;background:#1d2733"
          title="怎么配：&#10;1) 选后端（SAPI 免配置；MiMo 需 Key；OpenAI 兼容需 base 可写 tts.json）&#10;2) MiMo 选模型：预置音色 / 文本设计 / 样本克隆&#10;3) 填音色或样本路径、填 Key&#10;4) 保存 → 右边显示当前生效配置&#10;5) 跑任意课时，日志首行会打印 tts=…&#10;配置文件：&lt;环境&gt;\tts.json；模板 utalk\tts.example.json；命令行等价参数 --tts / --tts-model / --tts-clone / --tts-base / --tts-key">?</span>
        <span class="st" id="ttsState">—</span></div>
      <div class="hint" id="ttsHint">—</div>
    </div>
  </div>
</aside>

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
  $('env').onchange=()=>{localStorage.setItem('env',$('env').value);sel='';curUnit='';selInfo();refresh(true);aiLoad();ttsLoad();courseLoad()};
  refresh(true);aiLoad();ttsLoad();courseLoad();loginPoll();bootUpdate();setInterval(refresh,1600);setInterval(shellPoll,2500);shellPoll();
  document.addEventListener('keydown',e=>{if(e.key==='Escape')closeSettings()});
}
// 设置抽屉
function openSettings(t){$('drawer').classList.add('open');$('mask').classList.add('open');showTab(t||'tts')}
function closeSettings(){$('drawer').classList.remove('open');$('mask').classList.remove('open')}
function showTab(t){
  for(const n of ['course','ai','tts']){
    $('tab-'+n).style.display=(n===t)?'block':'none';
    $('tabBtn-'+n).className=(n===t)?'on':'';
  }
}
function setStep(id,cls){const e=$(id);if(e)e.className='step '+cls}
async function courseLoad(){
  if(!curEnv())return;
  try{
    const c=await api('/api/course?env='+curEnv());
    const nm=c.name||(c.courseId||'').replace('course-v1:','');
    $('courseName').textContent=nm||'—';
    $('courseState').textContent=c.courseId?('classId '+c.classId):'';
    $('courseInfo').textContent=c.courseId?(nm+' · '+c.courseId+' · classId '+c.classId):'还没有课程，按下面两种方式之一设置';
    setStep('stCourse',c.courseId?'ok':'bad');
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
        courseMsg('检测到新课程，正在切换…');
        const r=await api('/api/course',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({env:curEnv(),url:u})});
        if(r.ok){courseMsg('已自动切换 · '+r.units+' 个单元');courseLoad();refresh(true)}
        else{courseMsg(r.error||'自动切换失败')}
      }
    }
  }catch(e){}
}
function courseMsg(t){$('courseState').textContent=t;$('courseMsg').textContent=t}
async function setCourse(){
  const u=$('courseUrl').value.trim();
  if(!u)return;
  courseMsg('读取目录…');
  const r=await api('/api/course',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({env:curEnv(),url:u})});
  if(r.ok){$('courseUrl').value='';courseMsg('已切换 · '+r.units+' 个单元');await courseLoad();refresh(true)}
  else{courseMsg(r.error||'切换失败')}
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
    $('cfgAI').textContent=on?('AI：'+a.model):'AI：未配置';
    $('cfgAI').style.color=on?'#3fb950':'#d29922';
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
    $('cfgVoice').textContent='语音：'+msg;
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
  $('loginInfo').textContent=st.logged?('已登录'+(st.expire?(' · 到期 '+new Date(st.expire*1000).toLocaleDateString()):'')):(st.busy?('等待登录… '+(st.msg||'')):(st.msg||'未登录'));
  const ok=!!st.logged&&!st.busy;
  document.body.classList.toggle('needlogin',!ok);
  setStep('stLogin',ok?'ok':(st.busy?'wait':'bad'));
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
function unitCaption(id){const u=units.find(x=>x.id===id);return u?(u.caption||u.id):''}
function selInfo(){
  $('selInfo').textContent=sel?('已选 '+sel+(curUnit?(' · '+unitCaption(curUnit)):'')):'未选择任务（在左侧点一个）';
  $('btnSel').disabled=!sel;
  $('btnUnit').disabled=!curUnit;
  $('btnUnit').textContent=curUnit?('跑当前章（'+unitCaption(curUnit)+'）'):'跑当前章';
}
function render(){
  const f=$('filter').value.toLowerCase();
  let html='',total=0,done=0;
  for(const u of units){
    let body='';
    for(const n of (u.nodes||[])){
      const all=(n.groups||[]);
      for(const g of all){total++;if(g.done)done++}
      const gs=all.filter(g=>!f||(g.gid+' '+(g.name||'')).toLowerCase().includes(f));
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
  $('list').innerHTML=html||'<div class="empty">还没有目录：先在「登录」里完成登录与抓取，程序会自动拉取课时表</div>';
  $('progTxt').textContent=total?('已完成 '+done+' / '+total):'—';
  $('progBar').style.width=total?(done/total*100)+'%':'0';
}
function pick(g,u){sel=g;curUnit=u;render();selInfo()}
function renderHist(rows){
  $('hist').innerHTML=rows.length?rows.map(r=>`<tr><td>${new Date((r.t||0)*1000).toLocaleString()}</td><td>${r.gid||''}</td><td>${r.status||''}</td><td class="n">${r.score??''}</td></tr>`).join(''):'<tr><td colspan="4" class="empty">暂无记录</td></tr>';
}
async function doLogin(){
  const d=await api('/api/login',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({env:curEnv()})});
  if(d.busy)$('loginInfo').textContent='已打开浏览器，请登录后自动完成…';
}
async function run(o){
  if(o.groups!==undefined&&!o.groups)return alert('先在左侧点一个任务');
  if(o.unit!==undefined&&!o.unit)return alert('先在左侧点一个任务（用它所在的章）');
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
  const n=prompt('账号名称（例如 账号A）');if(!n)return;
  const d=await api('/api/envs/create',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({name:n})});
  if(d.ok){localStorage.setItem('env',d.id);location.reload()}
}
boot();
</script></body></html>"##;

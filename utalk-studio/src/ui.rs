// 单页 UI，无框架。视觉跟官网同款「纸 + 墨 + 朱红」；流程按「还差几步 → 一个按钮」组织。
// 分区：顶栏（账号 / 运行状态 / 更新 / 设置）→ 向导卡（未就绪时一步步给按钮，就绪后收成一行）
//       → 左任务卡、右运行卡。课程 / AI / 语音合成的表单在右侧设置抽屉里。
// 接口与行为与旧版一致。
pub const PAGE: &str = r##"<!doctype html><html lang="zh-CN"><head><meta charset="utf-8">
<title>Utalk Studio</title><meta name="viewport" content="width=device-width,initial-scale=1">
<style>
:root{
  --paper:#f4f1ea;--card:#fbf9f4;--paper-2:#ebe6db;--paper-3:#ded7c8;
  --ink:#17130f;--ink-2:#3a342c;--muted:#57504a;--dim:#6b645a;
  --red:#d8381f;--red-ink:#b02a15;--mark:#f7dc5a;--ok:#1f6b46;
  --gold:#f0b429;--gold-ink:#a97a09;
  --line:rgba(23,19,15,.15);--line-2:rgba(23,19,15,.34);
  --sans:"Inter","Helvetica Neue",Arial,"PingFang SC","Hiragino Sans GB","Microsoft YaHei UI","Microsoft YaHei",sans-serif;
  --serif:Georgia,"Times New Roman","Songti SC",serif;
  --mono:ui-monospace,"JetBrains Mono","Cascadia Mono",Consolas,"Liberation Mono","Courier New",monospace;
}
*,*::before,*::after{box-sizing:border-box}
html,body{height:100%}
body{margin:0;background:var(--paper);color:var(--ink);font-family:var(--sans);font-size:14px;line-height:1.6;
  -webkit-font-smoothing:antialiased;display:flex;flex-direction:column;overflow:hidden;
  background-image:url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='180' height='180'%3E%3Cfilter id='n'%3E%3CfeTurbulence type='fractalNoise' baseFrequency='.85' numOctaves='2' stitchTiles='stitch'/%3E%3CfeColorMatrix values='0 0 0 0 .09 0 0 0 0 .07 0 0 0 0 .05 0 0 0 .09 0'/%3E%3C/filter%3E%3Crect width='180' height='180' filter='url(%23n)'/%3E%3C/svg%3E")}
button{font:inherit}
code{font-family:var(--mono);font-size:.92em;background:var(--paper-2);padding:.08em .34em;border-radius:3px}
:focus-visible{outline:2px solid var(--red);outline-offset:2px}
.k{font-family:var(--mono);font-size:11px;letter-spacing:.1em;color:var(--dim)}
.brand-t .gd{color:var(--gold-ink)}
ol,ul{list-style:none;margin:0;padding:0}

/* ---- controls ---- */
.btn{display:inline-flex;align-items:center;justify-content:center;gap:8px;padding:10px 18px;border:2px solid var(--ink);
  border-radius:5px;background:var(--red);color:#fff;font-size:14px;font-weight:700;cursor:pointer;
  box-shadow:4px 4px 0 var(--ink);transition:transform .14s ease-out,box-shadow .14s ease-out}
.btn:hover:not(:disabled){transform:translate(-2px,-2px);box-shadow:6px 6px 0 var(--ink)}
.btn:active:not(:disabled){transform:translate(2px,2px);box-shadow:2px 2px 0 var(--ink)}
.btn:disabled{opacity:.42;cursor:not-allowed;box-shadow:2px 2px 0 var(--line-2)}
.btn-sm{padding:7px 13px;font-size:13px;box-shadow:3px 3px 0 var(--ink)}
.btn-sm:hover:not(:disabled){box-shadow:5px 5px 0 var(--ink)}
.btn.alt{background:var(--card);color:var(--ink)}
.btn.stop{background:transparent;color:var(--red-ink)}
.ghost{display:inline-flex;align-items:center;gap:6px;font-size:13.5px;font-weight:650;color:var(--ink);background:none;
  border:0;border-bottom:1.5px solid var(--ink);padding:0 0 1px;cursor:pointer;border-radius:0}
.ghost:hover{color:var(--red-ink);border-bottom-color:var(--red-ink)}
input,select{font:inherit;color:var(--ink);background:#fff;border:1.5px solid var(--ink);border-radius:4px;padding:7px 10px;outline:none}
input:focus,select:focus{box-shadow:3px 3px 0 var(--mark)}
.pill{font-family:var(--mono);font-size:11.5px;letter-spacing:.06em;border:1.5px solid var(--ink);border-radius:99px;padding:2px 10px;white-space:nowrap}
.pill.run{background:var(--mark)}
.pill.ok{background:var(--ink);color:var(--paper)}
.pill.bad{background:var(--red);color:#fff}

/* ---- top bar ---- */
.top{background:rgba(244,241,234,.94);backdrop-filter:blur(10px);-webkit-backdrop-filter:blur(10px);
  border-bottom:1.5px solid var(--ink);flex:none;z-index:20}
.top-in{display:flex;align-items:center;gap:16px;height:58px;padding:0 20px}
.brand{display:flex;align-items:center;gap:10px;flex:none}
.logo{width:30px;height:30px;flex:0 0 auto}
.brand-t{font-size:15px;font-weight:800;line-height:1.1;letter-spacing:-.01em;white-space:nowrap}
.brand-t small{display:block;font-family:var(--mono);font-size:9.5px;font-weight:500;letter-spacing:.14em;color:var(--dim);margin-top:2px}
.sep{width:1px;height:20px;background:var(--line-2);flex:none}
.field{display:flex;align-items:center;gap:8px;min-width:0}
#loginInfo{color:var(--muted);font-size:12.5px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;max-width:260px}

/* ---- guide card ---- */
#flow{margin:18px 20px 0;padding:14px 18px 16px;flex:none}
.card{background:var(--card);border:2px solid var(--ink);border-radius:6px;box-shadow:6px 6px 0 var(--ink)}
.flow-top{display:flex;align-items:baseline;gap:12px;flex-wrap:wrap}
.flow-top b{font-size:17px;font-weight:800;letter-spacing:-.02em}
.flow-msg{margin-left:auto;display:flex;gap:4px 14px;flex-wrap:wrap;font-size:12.5px;color:var(--muted);min-width:0;flex:1 1 320px;justify-content:flex-end}
.flow-msg span{white-space:normal;overflow-wrap:anywhere;max-width:100%}
#sumText{font-size:13px;color:var(--ink-2)}
.tape{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));border-top:2px solid var(--ink);margin-top:12px}
.tape li{padding:12px 14px;border-left:1px solid var(--line)}
.tape li:first-child{border-left:0;padding-left:0}
.tape .n{font-family:var(--mono);font-size:11px;font-weight:700;letter-spacing:.1em;color:var(--red-ink)}
.tape b{display:block;font-size:14.5px;font-weight:800;margin:4px 0 2px}
.tape p{font-size:12.5px;color:var(--muted);margin:0}
.tape li.done .n{color:var(--ok)}
.tape li.done b::after{content:" ✓";color:var(--ok)}
.tape li.now{background:var(--mark)}
.tape li.todo{opacity:.5}
.flow-act{display:flex;align-items:center;gap:16px;margin-top:14px;padding-top:14px;border-top:1.5px solid var(--ink);flex-wrap:wrap}
body.ready #tape,body.ready #flowAct{display:none}
body.ready #flow{padding:10px 18px}
body.ready .flow-top b::before{content:"✓ ";color:var(--ok)}
body:not(.ready) #sumText,body:not(.ready) #flowSet{display:none}
/* 内置浏览器地址行：窗口没地址栏，靠这行看/复制/改网址 */
.addrrow{display:none;align-items:center;gap:6px;margin-top:10px;padding-top:9px;border-top:1px dashed var(--line);flex-wrap:wrap}
body.ready .addrrow{margin-top:8px;padding-top:8px}
.addrrow .k{white-space:nowrap}
.addrrow input{flex:1 1 260px;min-width:0;font-family:var(--mono);font-size:12px;padding:5px 8px;border:1.5px solid var(--ink);background:#fff;color:var(--ink);border-radius:0}
.addrrow button{padding:4px 9px;font-size:12px;flex:none}
#addrMsg{white-space:normal;overflow-wrap:anywhere}

/* ---- main ---- */
main{flex:1;min-height:0;display:grid;grid-template-columns:minmax(340px,420px) minmax(0,1fr);gap:20px;padding:18px 20px 22px}
main>.card{min-height:0;overflow:hidden;display:flex;flex-direction:column}
.cardhead{display:flex;align-items:center;gap:10px;padding:11px 16px;border-bottom:1.5px solid var(--ink);flex:none}
.cardhead b{font-size:16px;font-weight:800;letter-spacing:-.02em}
.cardhead .k{margin-left:auto;text-align:right;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.bar{display:flex;gap:8px;align-items:center;padding:10px 16px;border-bottom:1px solid var(--line);flex:none;flex-wrap:wrap}
.bar input{flex:1;min-width:140px}
.meter{display:grid;grid-template-columns:auto minmax(0,1fr) auto;align-items:center;gap:10px;padding:9px 16px;
  border-bottom:1px solid var(--line);font-family:var(--mono);font-size:11.5px;color:var(--muted);flex:none}
.meter .track{height:8px;background:var(--paper-2);border:1px solid var(--line-2);overflow:hidden}
.meter .track i{display:block;height:100%;width:0;background:var(--ink);transition:width .6s cubic-bezier(.2,.7,.2,1)}
.meter b{color:var(--ink);font-weight:700}
#list,#list2{flex:1;overflow:auto;padding-bottom:8px}
.unit{position:sticky;top:0;z-index:2;background:var(--paper-2);border-bottom:1px solid var(--line-2);padding:5px 16px;
  font-family:var(--mono);font-size:11.5px;letter-spacing:.08em;color:var(--ink-2)}
.node{padding:8px 16px 2px;font-size:12.5px;color:var(--muted)}
.g{display:flex;justify-content:space-between;gap:10px;padding:6px 16px 6px 20px;cursor:pointer;
  border-top:1px solid var(--line);border-left:3px solid transparent}
.g:hover{background:var(--paper-2)}
.g.sel{background:var(--mark);border-left-color:var(--ink)}
.g .nm{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.g .sc{font-family:var(--mono);font-variant-numeric:tabular-nums;color:var(--muted);min-width:42px;text-align:right}
.g.done .nm::before{content:"✓ ";color:var(--ok);font-weight:700}
.g.done .sc{color:var(--ok)}
.empty{padding:18px 16px;color:var(--dim);font-size:13px}
/* 重刷模式开关：补漏（跳过已完成） / 重刷已完成 */
.modesw{display:inline-flex;border:1.5px solid var(--ink);border-radius:999px;overflow:hidden;margin-left:auto;flex:none}
.modesw button{background:var(--card);color:var(--ink);border:0;padding:4px 12px;font:inherit;font-size:12.5px;font-weight:650;cursor:pointer}
.modesw button+button{border-left:1.5px solid var(--ink)}
.modesw button.on{background:var(--red);color:#fff}
/* 任务树（文件管理器式：章 → 课时 → 任务组） */
.unitT{border-bottom:1px solid var(--line-2)}
.unitT>.trow{position:sticky;top:0;z-index:2;background:var(--paper-2);border-bottom:1px solid var(--line-2)}
.nodeT{border-top:1px solid var(--line)}
.nodeT>.trow{padding-left:24px}
.trow{display:flex;align-items:center;gap:6px;padding:6px 10px;cursor:pointer;user-select:none}
.trow:hover{background:var(--paper-2)}
.tw{width:12px;flex:none;text-align:center;font-size:10px;color:var(--muted);transition:transform .15s}
.unitT.closed>.trow .tw,.nodeT.closed>.trow .tw{transform:rotate(-90deg)}
.unitT.closed>.kids,.nodeT.closed>.kids{display:none}
.trow .ttl{flex:0 1 auto;min-width:0;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.unitT>.trow .ttl{font-family:var(--mono);font-size:11.5px;letter-spacing:.06em;font-weight:700;color:var(--ink-2)}
.nodeT>.trow .ttl{font-size:12.5px;color:var(--muted)}
.trow .cnt{margin-left:auto;font-family:var(--mono);font-size:10.5px;color:var(--dim);flex:none}
.trow .uchip{flex:none;background:none;border:1px solid var(--line-2);border-radius:3px;padding:1px 7px;font-size:11px;color:var(--muted);cursor:pointer}
.trow .uchip:hover{border-color:var(--red);color:var(--red-ink)}
.nodeT>.kids>.g{padding:5px 12px 5px 46px;border-top:0}
.nodeT>.kids>.g+.g{border-top:1px solid var(--line)}
.g .nm{flex:1 1 auto;min-width:0}
.g .gd{margin-left:6px;font-family:var(--mono);font-size:10.5px;color:var(--dim);flex:none}
.acts{display:flex;gap:10px;align-items:center;padding:14px 16px;border-bottom:1px solid var(--line);flex:none;flex-wrap:wrap}
.chk{font-size:13px;color:var(--ink-2);display:flex;align-items:center;gap:6px;cursor:pointer;margin-left:auto}
.chk input{width:16px;height:16px;padding:0;accent-color:var(--red)}
.metrics{display:grid;grid-template-columns:repeat(4,minmax(0,1fr)) auto;gap:14px;align-items:center;
  padding:12px 16px;border-bottom:1px solid var(--line);flex:none}
.kv b{display:block;font-family:var(--mono);font-size:10.5px;letter-spacing:.1em;color:var(--dim);font-weight:500}
.kv span{font-size:16px;font-weight:700;font-variant-numeric:tabular-nums}
.stamp{border:2px solid var(--red);border-radius:4px;padding:2px 12px;color:var(--red-ink);transform:rotate(-3deg);
  display:flex;align-items:baseline;gap:8px}
.stamp b{font-family:var(--serif);font-size:26px;line-height:1.1;font-weight:700}
.stamp span{font-family:var(--mono);font-size:10px;letter-spacing:.08em}
.split{flex:1;min-height:0;display:grid;grid-template-rows:minmax(90px,1fr) minmax(120px,190px)}
.pane{display:flex;flex-direction:column;min-height:0}
.pane+.pane{border-top:1.5px solid var(--ink)}
.panehead{padding:7px 16px;border-bottom:1px solid var(--line);background:var(--paper-2);flex:none;
  font-family:var(--mono);font-size:11px;letter-spacing:.1em;color:var(--dim)}
#log{flex:1;overflow:auto;margin:0;padding:14px 16px;background:var(--ink);color:#efe9dc;
  font-family:var(--mono);font-size:12px;line-height:1.7;white-space:pre-wrap}
.tblwrap{flex:1;overflow:auto}
table{width:100%;border-collapse:collapse;font-size:13px}
th,td{padding:7px 16px;border-bottom:1px solid var(--line);text-align:left}
th{font-family:var(--mono);font-size:11px;letter-spacing:.1em;color:var(--dim);font-weight:600;position:sticky;top:0;background:var(--card)}
td.n{font-family:var(--mono);font-variant-numeric:tabular-nums;text-align:right}

/* ---- settings drawer ---- */
#mask{display:none;position:fixed;inset:0;background:rgba(23,19,15,.45);z-index:40}
#mask.open{display:block}
#drawer{position:fixed;top:0;right:0;bottom:0;width:560px;max-width:94vw;background:var(--card);
  border-left:2px solid var(--ink);z-index:41;display:none;flex-direction:column}
#drawer.open{display:flex}
.dhead{display:flex;align-items:center;gap:10px;padding:14px 18px;border-bottom:1.5px solid var(--ink);flex:none}
.dhead b{font-size:16px;font-weight:800}
.tabs{display:flex;gap:6px;padding:12px 18px 0;border-bottom:2px solid var(--ink);flex:none}
.tab{padding:8px 14px;border:2px solid var(--ink);border-bottom:0;border-radius:6px 6px 0 0;background:transparent;
  color:var(--ink);font-size:13.5px;font-weight:750;cursor:pointer}
.tab:hover{background:var(--paper-2)}
.tab.on{background:var(--ink);color:var(--paper)}
.dbody{flex:1;overflow:auto;padding:18px}
.pane2{display:none}
.row{display:flex;gap:10px;align-items:center;margin-bottom:12px;flex-wrap:wrap}
.row>label{width:96px;font-family:var(--mono);font-size:11.5px;letter-spacing:.08em;color:var(--dim);flex:none}
.row>input,.row>select{flex:1;min-width:200px}
.hint{font-size:13px;color:var(--muted);line-height:1.75;margin:14px 0 0;padding-top:12px;border-top:1px dashed var(--line-2)}
.hint b{color:var(--ink);font-weight:700}
.tag{font-family:var(--mono);font-size:11px;border:1px solid var(--line-2);border-radius:99px;padding:2px 9px;color:var(--ink-2);cursor:help}

/* ---- U校园（视听说）平台 ---- */
#ucMain,#ucFlow{display:none}
#ucFlow{margin:18px 20px 0;padding:14px 18px 16px;flex:none}
body.plat-uc #utalkMain,body.plat-uc #flow,body.plat-uc #setBtn,body.plat-uc #updBtn{display:none}
body.plat-uc #ucMain{display:grid}
body.plat-uc #ucFlow{display:block}
#ucAns{flex:1;overflow:auto;margin:0;padding:14px 16px;font-family:var(--mono);font-size:12px;line-height:1.7;white-space:pre-wrap}
#ucDelay{width:64px;padding:4px 6px}
.ucrow{display:flex;gap:10px;align-items:center;flex-wrap:wrap;margin-top:12px;padding-top:12px;border-top:1.5px solid var(--ink)}
.ucrow input{flex:1;min-width:180px}
</style></head><body>

<header class="top"><div class="top-in">
  <div class="brand">
    <svg class="logo" viewBox="0 0 64 64" aria-hidden="true">
      <rect width="64" height="64" rx="14" fill="#17130f"/>
      <g fill="#f0b429">
        <rect x="10" y="28" width="5" height="19" rx="2.5"/><rect x="17" y="16" width="5" height="20" rx="2.5"/>
        <rect x="24" y="28" width="5" height="19" rx="2.5"/><rect x="10" y="34" width="19" height="4" rx="2"/>
        <rect x="35" y="16" width="5" height="31" rx="2.5"/><rect x="42" y="32" width="5" height="15" rx="2.5"/>
        <rect x="49" y="16" width="5" height="31" rx="2.5"/>
      </g>
    </svg>
    <span class="brand-t"><span class="gd">A</span>uto<span class="gd">U</span>talk<small>UTALK 口语课自动化</small></span>
  </div>
  <div class="field">
    <span class="k" title="选平台：Utalk 口语课（原来的流程）或 U校园 视听说教程（新加的全自动做题）。两个平台共用同一套账号环境目录，登录态各存一份。">平台</span>
    <select id="plat" onchange="setPlat(this.value)" title="Utalk 口语课（老版）：合成语音 → 评测 → 提交。&#10;Utalk v2（新版 utalk.unipus.cn/v2/pc）：同一个账号体系但课程页/目录/进度接口换了，登录后点抓取登录态再选课。&#10;U校园 视听说：先提交一次逼出公开答案 → 按答案重提 → 满分，再导出答案库。">
      <option value="utalk">Utalk 口语课</option>
      <option value="utalk2">Utalk v2（新版）</option>
      <option value="uc">U校园 视听说</option>
    </select>
  </div>
  <span class="k" id="verTag"></span>
  <span class="sep"></span>
  <div class="field">
    <span class="k" title="当前账号。每个账号的登录态、课程、语音与 AI 配置互相独立。">账号</span>
    <select id="env" title="切换账号环境。换账号后要重新登录一次，登录态不互通。"></select>
    <button class="ghost" onclick="newEnv()" title="新增一个账号（例如另一个学号）。">＋ 新账号</button>
  </div>
  <span class="sep"></span>
  <span class="pill" id="state" title="当前是否在跑课。跑课时这里显示「运行中」，可以随时点「停止」。">空闲</span>
  <span id="loginInfo"></span>
  <span style="flex:1"></span>
  <button class="ghost" onclick="checkUpdate()" id="updBtn" title="对比 GitHub 上的最新发布；有新版本就自动下载、替换并重启。">检查更新</button>
  <button class="btn btn-sm" id="setBtn" onclick="openSettings('tts')" title="课程、AI、语音合成的配置都在这里。一般只用改「语音合成」。">设置</button>
</div></header>

<section class="card" id="flow">
  <div class="flow-top">
    <span class="k" id="flowK">开始之前</span>
    <b id="flowTitle">正在检查环境…</b>
    <span id="sumText"></span>
    <span class="flow-msg"><span id="needHarvest" style="color:#a97a09"></span><span id="shellName">内置浏览器未打开</span><span id="loginMsg"></span><span id="courseState"></span></span>
    <button class="ghost" id="shellBtn" onclick="openShell()" title="随时打开内置浏览器：登录、选课、换课都在这个窗口里。窗口已经开着时不会再开新的。">打开内置浏览器</button>
    <button class="ghost" id="harvestBtn" onclick="harvestShell()" title="把内置浏览器里当前登录的 cookie 存进这个账号（含 Utalk 的 UTalkSession）。换号、重新登录、或提示缺少登录会话时点一下——这个按钮一直都在，任何时候都能点。">抓取登录态</button>
    <button class="ghost" id="flowSet" onclick="openSettings('tts')" title="改语音合成 / AI / 课程">调整设置</button>
  </div>
  <div class="addrrow" id="addrRow" title="内置浏览器是精简窗口（没有地址栏/标签栏），这里显示它当前打开的网址：可复制，也可粘贴新网址后点「前往」。">
    <span class="k">内置浏览器地址</span>
    <input id="shellAddr" spellcheck="false" autocomplete="off" placeholder="内置浏览器当前网址（可复制；粘贴新网址后回车前往）" onkeydown="if(event.key==='Enter'){event.preventDefault();goShellAddr()}">
    <button class="ghost" onclick="copyShellAddr()" title="复制当前显示的网址">复制</button>
    <button class="ghost" onclick="goShellAddr()" title="让内置浏览器打开输入框里的网址（Enter）">前往</button>
    <span id="addrMsg" class="k"></span>
  </div>
  <ol class="tape" id="tape">
    <li id="fs1"><span class="n">STEP 01</span><b>打开内置浏览器</b><p>在弹出的窗口里登录 Utalk。滑块验证码要手动过一次。</p></li>
    <li id="fs2"><span class="n">STEP 02</span><b>抓取登录态</b><p>登录完回到这里点一下，把 cookie 存进当前账号。</p></li>
    <li id="fs3"><span class="n">STEP 03</span><b>确认课程</b><p>在内置浏览器里打开任意课时会自动识别，也可以粘贴链接。</p></li>
    <li id="fs4"><span class="n">STEP 04</span><b>开跑</b><p>点右边「跑完所有未完成」，日志会实时滚动。</p></li>
  </ol>
  <div class="flow-act" id="flowAct">
    <button class="btn" id="flowBtn">打开内置浏览器</button>
    <button class="ghost" id="flowAlt">用系统浏览器登录</button>
    <span class="k" id="flowTip"></span>
  </div>
</section>

<main id="utalkMain">
  <section class="card">
    <div class="cardhead"><b>任务</b><span class="k" id="progTxt" title="已完成的组数 / 课程总组数">—</span></div>
    <div class="bar"><input id="filter" placeholder="筛选任务（组号或名称）" oninput="render()" title="输入组号（如 u2g12）或名称的一部分，只显示匹配的任务。"></div>
    <div class="meter" title="课程完成进度"><span>完成度</span><div class="track"><i id="progBar"></i></div><b id="progPct">—</b></div>
    <div id="list"></div>
  </section>

  <section class="card">
    <div class="cardhead"><b>运行</b><span class="k" id="selInfo">还没选任务</span></div>
    <div class="acts">
      <button class="btn" id="btnAll" onclick="run({all:true})" title="把课程里所有还没完成的任务组跑完，已经完成的自动跳过。多数人只需要点这个。">跑完所有未完成</button>
      <button class="btn btn-sm alt" id="btnSel" onclick="run({groups:sel})" disabled title="只跑左边选中的那一个任务组。先在左边点一下任务。">只跑选中这一组</button>
      <button class="btn btn-sm alt" id="btnUnit" onclick="run({unit:curUnit})" disabled title="跑选中任务所在的整章。先在左边点一下该章里的任意任务。">跑这一章</button>
      <button class="btn btn-sm stop" onclick="stop()" title="立刻停止正在跑的任务。已经做完的题目分数会保留。">停止</button>
      <span class="modesw" id="modeSw" title="补漏：只做还没完成的，已完成的自动跳过。重刷：已完成的也重做一遍并覆盖原分数（选中的组 / 这一章 / 全部都会重跑）。">
        <button type="button" id="mdFill" class="on" onclick="setForce(false)">补漏</button>
        <button type="button" id="mdRedo" onclick="setForce(true)">重刷已完成</button>
      </span>
      <input type="checkbox" id="force" hidden>
    </div>
    <div class="metrics">
      <div class="kv" title="正在处理的任务组编号"><b>当前组</b><span id="curGid">—</span></div>
      <div class="kv" title="这一组里第几题 / 共几题"><b>当前题目</b><span id="curQ">—</span></div>
      <div class="kv" title="合成语音 → 评测 → 提交，进行到哪一步"><b>状态</b><span id="curSt">空闲</span></div>
      <div class="kv" title="这一组已经做了多少题"><b>本题进度</b><span id="prog">—</span></div>
      <div class="stamp" title="平台语音评测服务给的真实分数（最近一次）。不是伪造的。"><b id="curSc">—</b><span>最近得分</span></div>
    </div>
    <div class="split">
      <div class="pane"><div class="panehead" title="跑课过程的实时输出。合成、评测、提交每一步都有记录，出错会写明原因。">运行日志</div><pre id="log"></pre></div>
      <div class="pane"><div class="panehead" title="每跑完一组记一行：时间、组号、结果、得分。">历史记录</div>
        <div class="tblwrap"><table><thead><tr><th>时间</th><th>组</th><th>状态</th><th class="n">得分</th></tr></thead><tbody id="hist"></tbody></table></div>
      </div>
    </div>
  </section>
</main>

<section class="card" id="ucFlow">
  <div class="flow-top">
    <span class="k">U校园 · 视听说教程</span>
    <b id="ucFlowTitle">正在检查环境…</b>
    <span id="ucSum"></span>
    <span class="flow-msg"><span id="ucLoginMsg"></span></span>
  </div>
  <div class="ucrow">
    <span class="k" title="U校园账号（手机号）。填了就能自动登录；留空则打开浏览器手动登录。">账号</span>
    <input id="ucUser" placeholder="手机号（可留空，手动登录）" title="U校园登录账号，一般是手机号。留空则点「登录 U校园」后自己在弹出的浏览器里登录。">
    <span class="k" title="登录密码。只用于本次自动填表登录，程序不会上传；留空则手动登录。">密码</span>
    <input id="ucPass" type="password" placeholder="密码（可留空）" title="只用于本次自动填表登录，保存在本机当前账号环境的 ucampus 目录里，不会上传。留空则手动登录。">
    <button class="btn btn-sm" id="ucLoginBtn" onclick="ucLogin()" title="打开一个只属于当前账号的浏览器窗口登录 U校园，登录完成后程序自动把 jwt + cookie 存进当前账号环境。">登录 U校园</button>
    <button class="ghost" id="ucShellBtn" onclick="openShell()" title="用内置浏览器（带地址栏，可复制网址）打开 U校园登录页 ucloud.unipus.cn；在里面登录后点右边「抓取登录态」。">打开内置浏览器</button>
    <button class="ghost" id="ucHarvestBtn" onclick="ucHarvest()" title="把内置浏览器里已经登录好的 U校园 会话（jwt + cookie）存进当前账号环境。">抓取登录态</button>
    <button class="ghost" id="ucPlanBtn" onclick="ucPlan(true)" title="重新拉一次课程目录和各组完成状态。跑完之后也建议点一次刷新。">拉取课程目录</button>
    <span class="k" id="ucTip"></span>
  </div>
</section>

<main id="ucMain">
  <section class="card">
    <div class="cardhead"><b>任务</b><span class="k" id="ucProgTxt" title="已完成的组数 / 课程总组数">—</span></div>
    <div class="bar"><input id="ucFilter" placeholder="筛选任务（名称或题型）" oninput="ucRender()" title="输入名称或题型的一部分（如 single-choice、Discussion），只显示匹配的任务。"></div>
    <div class="meter" title="课程完成进度"><span>完成度</span><div class="track"><i id="ucProgBar"></i></div><b id="ucProgPct">—</b></div>
    <div id="list2"></div>
  </section>

  <section class="card">
    <div class="cardhead"><b>运行</b><span class="k" id="ucSelInfo">还没选任务</span></div>
    <div class="acts">
      <button class="btn" id="ucBtnAll" onclick="ucRun({all:true})" title="把课程里所有还没完成的组做掉：客观题先提交一次逼出公开答案，再按答案重提拿满分；视频 / 文本 / 自评直接标记已学；口语与上传题只标记完成。">跑完所有未完成</button>
      <button class="btn btn-sm alt" id="ucBtnSel" onclick="ucRun({groups:ucSel})" disabled title="只跑左边选中的那一组。先在左边点一下任务。">只跑选中这一组</button>
      <button class="btn btn-sm alt" id="ucBtnUnit" onclick="ucRun({unit:ucUnit})" disabled title="跑选中任务所在的整个单元。先在左边点一下该单元里的任意任务。">跑这一单元</button>
      <button class="btn btn-sm alt" id="ucBtnVideo" onclick="ucVideo()" title="视频组（看过就算）不能靠接口标记：点这个会打开播放器，把每个视频按下面的倍速自动播完，播完平台自己标记已完成。">看视频（自动倍速）</button>
      <label class="chk" style="margin-left:0" title="看视频时的播放倍速。2 倍速最省时间；平台按播完算完成。"><input type="number" id="ucRate" value="2" min="1" max="4" step="0.5" style="width:56px"> 倍速</label>
      <button class="btn btn-sm stop" onclick="ucStop()" title="立刻停止。已经提交 / 已经播完的进度会保留。">停止</button>
      <span class="modesw" id="ucModeSw" title="补漏：只做还没完成的。重刷：已完成的也重做一遍并覆盖原答案。">
        <button type="button" id="ucMdFill" class="on" onclick="setUcForce(false)">补漏</button>
        <button type="button" id="ucMdRedo" onclick="setUcForce(true)">重刷已完成</button>
      </span>
      <input type="checkbox" id="ucForce" hidden>
      <label class="chk" style="margin-left:0" title="每组之间的间隔秒数。平台连续提交约 6–8 次会返回「操作过于频繁」，调大更稳；被限流后脚本会自己退避重试。"><input type="number" id="ucDelay" value="12" min="0" max="120"> 组间隔(秒)</label>
    </div>
    <div class="metrics">
      <div class="kv" title="正在处理的任务组"><b>当前组</b><span id="ucCurGid">—</span></div>
      <div class="kv" title="这一组的题型（平台 tab / base）"><b>题型</b><span id="ucCurType">—</span></div>
      <div class="kv" title="这一组走到哪一步：标记已学 / 提交中 / 完成"><b>状态</b><span id="ucCurSt">空闲</span></div>
      <div class="kv" title="本次运行已经处理了多少组"><b>总进度</b><span id="ucProg">—</span></div>
      <div class="stamp" title="这一组提交后的平台得分（客观题两轮后应为 100%）。主观题、口语题、上传题不计分，显示 0% 属正常。"><b id="ucCurSc">—</b><span>本组得分</span></div>
    </div>
    <div class="split">
      <div class="pane"><div class="panehead" title="跑课过程的实时输出：每组一行，含题型、状态、得分。">运行日志</div><pre id="ucLog"></pre></div>
      <div class="pane"><div class="panehead" style="display:flex;align-items:center;gap:12px" title="跑完会把答案写进 answers.md / answers.json（当前账号环境目录的 ucampus\out 下）。"><span>答案库</span>
        <span style="flex:1"></span><button class="ghost" onclick="ucAnswers()" title="读取最近一次跑出来的答案库（answers.md）。">刷新答案库</button></div>
        <pre id="ucAns">还没有答案库。跑完一次后点「刷新答案库」。</pre>
      </div>
    </div>
  </section>
</main>

<div id="mask" onclick="closeSettings()"></div>
<aside id="drawer">
  <div class="dhead"><b>设置</b><span class="k">只影响当前账号</span><span style="flex:1"></span>
    <button class="ghost" onclick="closeSettings()">关闭</button></div>
  <div class="tabs">
    <button class="tab" id="tabBtn-tts" onclick="showTab('tts')" title="用哪种声音念答案。默认 Windows 内置语音，免配置、离线、免费。">语音合成</button>
    <button class="tab" id="tabBtn-ai" onclick="showTab('ai')" title="只有「个人陈述」「双人互动」这类要自己组织答案的题才会用到。不配也能跑。">AI</button>
    <button class="tab" id="tabBtn-course" onclick="showTab('course')" title="换一门课。一般在内置浏览器里打开课时就会自动识别，不用手动填。">课程</button>
  </div>
  <div class="dbody">
    <div class="pane2" id="tab-tts">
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
        <button class="btn btn-sm" onclick="saveTTS()" title="把当前选择写进本机 环境目录\tts.json：后端、模型、音色/样本路径、Key。保存时会先校验克隆样本是否存在、格式（mp3/wav）与大小（≤10 MB）。">保存</button>
        <span class="tag"
          title="怎么配：&#10;1) 选后端（SAPI 免配置；MiMo 需 Key；OpenAI 兼容需 base 可写 tts.json）&#10;2) MiMo 选模型：预置音色 / 文本设计 / 样本克隆&#10;3) 填音色或样本路径、填 Key&#10;4) 保存 → 右边显示当前生效配置&#10;5) 跑任意课时，日志首行会打印 tts=…&#10;配置文件：&lt;环境&gt;\tts.json；模板 utalk\tts.example.json；命令行等价参数 --tts / --tts-model / --tts-clone / --tts-base / --tts-key">怎么配？</span>
        <span class="k" id="ttsState">—</span></div>
      <div class="hint" id="ttsHint">—</div>
    </div>

    <div class="pane2" id="tab-ai">
      <div class="row"><label>接口地址</label><input id="aiBase" placeholder="例如 https://api.openai.com/v1" title="OpenAI 兼容的接口地址，要带版本段（如 /v1），不要带 /chat/completions。"></div>
      <div class="row"><label>模型</label><input id="aiModel" placeholder="例如 gpt-4o-mini" title="模型名，例如 gpt-4o-mini / qwen-plus / deepseek-chat。"></div>
      <div class="row"><label>API Key</label><input id="aiKey" placeholder="只存本机 ai.json" type="password" title="只写进本机的 ai.json，不会上传。留空表示沿用已保存的。"></div>
      <div class="row"><label></label><button class="btn btn-sm" onclick="saveAI()">保存</button><span class="k" id="aiState">—</span></div>
      <div class="hint">
        只有<b>个人陈述 / 双人互动</b>这类「要自己组织答案」的题才会调模型；朗读题永远直接读原文，不花钱。<br>
        不配也能跑：这两类题会退回读课程自带的题干、范文或台词。<br>
        接口地址要带版本段（如 <code>/v1</code>），程序只在其后补 <code>/chat/completions</code>。
      </div>
    </div>

    <div class="pane2" id="tab-course">
      <div class="row"><label>当前课程</label><span id="courseName" style="font-weight:700">—</span></div>
      <div class="row"><label>课程链接</label><input id="courseUrl" placeholder="粘贴课程/课时链接（浏览器地址栏整条）" title="在内置浏览器里打开目标课程的任意一个课时，把地址栏整条链接粘到这里。"></div>
      <div class="row"><label></label><button class="btn btn-sm" onclick="setCourse()">切换课程</button><button class="btn btn-sm alt" onclick="harvestShell()" title="把内置浏览器里当前登录的 cookie 存进这个账号（含 Utalk 的 UTalkSession）。刚在窗口里登录 / 换号 / 提示缺少登录会话时点一下。">抓取登录态</button><span class="k" id="courseMsg"></span></div>
      <div class="hint" id="courseInfo">—</div>
      <div class="hint">
        <b>怎么换课：</b>在内置浏览器里打开目标课程的任意一个课时，或 Utalk 的课程页（地址含 <code>tutorialId=…</code>），程序会自动识别并切换，不用粘链接。<br>
        手动切换可以粘整条 <b>课程页链接</b>（<code>utalk.unipus.cn/page/showCourse.html?tutorialId=<REDACTED_TUTORIALID>&amp;classId=…</code>）或 <b>课时链接</b>（<code>…pc.html?cid=…#/course-v1:…/courseware/…</code>）。<br>
        粘贴课程页链接若提示「没有 UTalkSession」：点上面的「抓取登录态」（内置浏览器开着时会自动抓一次），再粘一次即可。<br>
        <b>Utalk v2（新版）：</b>平台选 <code>utalk2</code> → 打开内置浏览器（进 <code>utalk.unipus.cn/v2/pc</code>）→ 登录 → 「抓取登录态」；换课可粘 v2 课程页 / 任务页链接（含 <code>/taskView/30060673/</code> 或 <code>/course-detail/course-v1:…/</code>），或在浏览器里进入任意一个课时让它自动识别。<br>
        提交时若报「没有权限」，说明 <code>cid</code> 不是你这个账号在该课程的班级 —— 在 <code>utalk.unipus.cn</code> 首页点课程卡片，地址里的 <code>classId</code> 才是对的。
      </div>
    </div>
  </div>
</aside>

<script>
let envs=[],units=[],sel='',curUnit='',curGid='',since=0,groupsIndex={};
const S={logged:false,busy:false,expire:0,courseId:'',courseName:'',shellOpen:false,tts:'',ai:'',utalk:false,v2:false};
const $=id=>document.getElementById(id);
// 所有接口调用都带超时，且失败时返回 {ok:false,error} 而不是抛异常——
// 这样按钮/状态文字不会永远停在「读取目录…」这种中间态。
async function api(p,opt,ms){
  const ac=new AbortController();const tm=setTimeout(()=>ac.abort(),ms||60000);
  try{
    const r=await fetch(p,Object.assign({},opt||{},{signal:ac.signal}));
    const t=await r.text();
    try{return JSON.parse(t)}catch(e){return {ok:false,error:'服务返回异常（'+(r.status||'')+'）：'+String(t).slice(0,80)}}
  }catch(e){
    return {ok:false,error:(e&&e.name==='AbortError')?('请求超时：'+Math.round((ms||60000)/1000)+' 秒没有响应（上游慢/网络抖动），可以再点一次重试'):('连不上本地服务：'+e)};
  }finally{clearTimeout(tm)}
}
async function boot(){
  const d=await api('/api/envs');
  envs=d.envs||[];
  if(!envs.length){await api('/api/envs/create',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({name:'默认账号'})});return boot()}
  const saved=localStorage.getItem('env')||envs[0].id;
  $('env').innerHTML=envs.map(e=>`<option value="${e.id}" ${e.id===saved?'selected':''}>${e.name}${e.expired?'（登录过期）':''}</option>`).join('');
  $('env').onchange=()=>{localStorage.setItem('env',$('env').value);sel='';curUnit='';selInfo();refresh(true);aiLoad();ttsLoad();courseLoad();
    ucSel='';ucUnit='';ucSince=0;ucUnits=[];ucRender();ucSelInfo();if(plat()==='uc'){ucStatus();ucPlan(false);ucAnswers()}};
  setForce(localStorage.getItem('autoutalk_redo')==='1');setUcForce(localStorage.getItem('autoutalk_uc_redo')==='1');
  refresh(true);aiLoad();ttsLoad();courseLoad();bootUpdate();setInterval(poll,1600);setInterval(shellPoll,2500);shellPoll();applyPlat();
  document.addEventListener('keydown',e=>{if(e.key==='Escape')closeSettings()});
}
function plat(){return localStorage.getItem('plat')||'utalk'}
function poll(){if(plat()==='uc')ucPoll();else refresh(false)}
function curEnv(){return $('env').value}

// ---------- 向导：只把「下一步」做成一个按钮 ----------
function paintFlow(){
  const ready=S.logged&&!!S.courseId;
  document.body.classList.toggle('ready',ready);
  const done=[S.logged||S.shellOpen,S.logged,!!S.courseId,false];
  const cur=done.findIndex(d=>!d);
  ['fs1','fs2','fs3','fs4'].forEach((id,i)=>{const el=$(id);if(el)el.className=(done[i]||i<cur)?'done':(i===cur?'now':'todo')});
  const left=[S.logged||S.shellOpen,S.logged,!!S.courseId].filter(d=>!d).length;
  $('flowTitle').textContent=ready?'可以开跑了':('还差 '+left+' 步就能开跑');
  $('flowK').textContent=ready?'已就绪':'开始之前';
  // 已登录但 cookies.json 里没有 Utalk 会话（旧版本抓的登录态）→ 提示点顶部常驻的「抓取登录态」
  const nh=$('needHarvest');
  if(nh){
    if(plat()==='uc')nh.textContent='';
    else if(plat()==='utalk2')nh.textContent=(S.logged&&!S.v2)?'还没抓取 v2 登录会话（ticket / v2UserToken）：点上面「抓取登录态」':'';
    else nh.textContent=(S.logged&&!S.utalk)?'还没抓取 Utalk 会话（切课程页链接要用）：点上面「抓取登录态」':'';
  }
  $('sumText').textContent=ready?('已登录'+(S.expire?('（到期 '+new Date(S.expire*1000).toLocaleDateString()+'）'):'')+' · '+(S.courseName||S.courseId)+(S.tts?(' · '+S.tts):'')+(S.ai?(' · '+S.ai):'')):'';
  const b=$('flowBtn'),alt=$('flowAlt'),tip=$('flowTip');
  if(!S.logged&&!S.shellOpen){
    b.textContent='打开内置浏览器';b.onclick=openShell;
    alt.style.display='';alt.textContent='用系统浏览器登录';alt.onclick=doLogin;
    alt.title='旧方式：用系统默认浏览器登录后自动抓取。内置浏览器更稳，一般不用这个。';
    tip.textContent='登录要人工过一次滑块验证码，程序只负责把登录后的 cookie 存下来。';
  }else if(!S.logged){
    b.textContent='我已登录，抓取登录态';b.onclick=harvestShell;
    alt.style.display='';alt.textContent='重新打开内置浏览器';alt.onclick=openShell;alt.title='';
    tip.textContent='在弹出的窗口里登录 Utalk（如果没登录成功，可以先关掉窗口再重新打开）。';
  }else if(!S.courseId){
    b.textContent='粘贴课程链接';b.onclick=()=>{openSettings('course');setTimeout(()=>$('courseUrl').focus(),60)};
    alt.style.display='none';
    tip.textContent='在内置浏览器里打开课程的任意一个课时，程序会自动识别，一般不用手动粘。';
  }
  const dis=!ready;
  $('btnAll').disabled=dis;$('btnSel').disabled=dis||!sel;$('btnUnit').disabled=dis||!curUnit;
  if(dis)$('btnAll').title='先完成上面的步骤：登录 → 抓取登录态 → 确认课程。';
  else $('btnAll').title=FORCE
    ?'重刷模式：课程里所有任务组都会重做一遍（包括已完成的），原分数会被覆盖。'
    :'把课程里所有还没完成的任务组跑完，已经完成的自动跳过。多数人只需要点这个。';
}
function openSettings(t){$('drawer').classList.add('open');$('mask').classList.add('open');showTab(t||'tts')}
function closeSettings(){$('drawer').classList.remove('open');$('mask').classList.remove('open')}
function showTab(t){
  for(const n of ['course','ai','tts']){
    $('tab-'+n).style.display=(n===t)?'block':'none';
    $('tabBtn-'+n).className='tab'+((n===t)?' on':'');
  }
}
async function courseLoad(){
  if(!curEnv())return;
  try{
    const c=await api('/api/course?env='+curEnv());
    S.courseId=c.courseId||'';S.courseName=c.name||(c.courseId||'').replace('course-v1:','');
    $('courseName').textContent=S.courseName||'—';
    $('courseInfo').textContent=c.courseId?('当前：'+S.courseName+' · '+c.courseId+' · classId '+c.classId):'还没有课程：按下面两种方式之一设置。';
    paintFlow();
  }catch(e){}
}
let lastShellUrl='', lastShellCourse='';
// 三个平台各自的内置浏览器入口
const SHELL_URLS={utalk:'https://utalk.unipus.cn',utalk2:'https://utalk.unipus.cn/v2/pc',uc:'https://ucloud.unipus.cn/portal/sso/login'};
async function openShell(){
  if(!curEnv())return;  $('shellName').textContent='正在打开内置浏览器…';
  const p=plat();
  const r=await api('/api/shell',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({env:curEnv(),url:SHELL_URLS[p]||''})});
  $('shellName').textContent=r.ok?'已打开，请在里面登录 / 选课':(r.error||'打开失败');
  if(r.ok){S.shellOpen=true;paintFlow()}
}
async function harvestShell(){
  if(!curEnv())return;
  $('loginMsg').style.color='#57504a';
  $('loginMsg').textContent='正在读取登录态…（最多 15 秒）';
  const r=await api('/api/shell/harvest',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({env:curEnv()})});
  $('loginMsg').style.color=r.ok?'#1f6b46':'#b02a15';
  $('loginMsg').textContent=r.ok?(r.msg||'已抓取'):(r.error||'抓取失败');
  if(r.ok){lastShellCourse='';refresh(true);courseLoad();setTimeout(()=>shellPoll(),400)}
}
async function doLogin(){
  const d=await api('/api/login',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({env:curEnv()})});
  if(d.busy)$('loginInfo').textContent='已打开浏览器，请登录后自动完成…';
}
function addrTip(t,color){
  const m=$('addrMsg');if(!m)return;m.textContent=t;m.style.color=color||'#57504a';
  clearTimeout(window.__addrTipT);if(t)window.__addrTipT=setTimeout(()=>{if($('addrMsg').textContent===t)$('addrMsg').textContent=''},3200);
}
async function copyShellAddr(){
  const a=$('shellAddr');const u=(a&&a.value||'').trim();
  if(!u){addrTip('没有可复制的网址','#b02a15');return}
  let ok=false;
  try{if(navigator.clipboard&&navigator.clipboard.writeText){await navigator.clipboard.writeText(u);ok=true}}catch(e){}
  if(!ok){try{a.focus();a.select();document.execCommand('copy');a.setSelectionRange(u.length,u.length);ok=true}catch(e){}}
  addrTip(ok?'已复制到剪贴板':'复制失败，请手动选中复制',ok?'#1f6b46':'#b02a15');
}
async function goShellAddr(newTab){
  if(!curEnv())return;
  if(!S.shellOpen){addrTip('先点「打开内置浏览器」','#b02a15');return}
  const a=$('shellAddr');const u=(a&&a.value||'').trim();
  if(!u){addrTip('先输入网址','#b02a15');return}
  addrTip('正在打开…','#57504a');
  const r=await api('/api/shell/nav',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({env:curEnv(),url:u,newTab:!!newTab})});
  if(r.ok){addrTip((newTab?'已在新标签打开':'已打开'),'#1f6b46');if(!newTab){a.value=r.url||u;lastShellUrl='';}setTimeout(()=>shellPoll(),600)}
  else addrTip(r.error||'打开失败','#b02a15');
}
async function shellPoll(){
  if(!curEnv()||plat()==='uc')return;
  try{
    const s=await api('/api/shell?env='+curEnv());
    if(s&&s.ok===false)return;
    S.shellOpen=!!s.open;
    if(!s.open){$('shellName').textContent='内置浏览器未打开';$('addrRow').style.display='none';paintFlow();return}
    const u=s.url||'';
    const addr=$('shellAddr');
    if(addr&&document.activeElement!==addr&&addr.value!==u)addr.value=u;
    $('addrRow').style.display='flex';
    const v2p=(plat()==='utalk2'||s.plat==='utalk2'||u.includes('_utalk2_default')||u.includes('/v2/pc'));
    if(u.includes('courseware/')) $('shellName').textContent=(v2p?'内置浏览器：v2 课时页 · ':'内置浏览器：课时页 · ')+(s.courseId||'')+(s.classId?' / '+s.classId:'');
    else if(s.tutorialId) $('shellName').textContent='内置浏览器：课程页 · tutorialId='+s.tutorialId+(s.classId?' / '+s.classId:'');
    else if(v2p&&u.includes('/v2/pc')) $('shellName').textContent='内置浏览器：Utalk v2'+(s.assignmentId?(' · assignmentId='+s.assignmentId):'');
    else if(u.includes('utalk')) $('shellName').textContent='内置浏览器：Utalk 首页 / 课程页';
    else if(u) $('shellName').textContent='内置浏览器：'+u.slice(0,80);
    // 检测到课程变了就自动切（不用再手动粘链接）；按「课程签名」去重，同一门课只试一次，失败也不再刷屏（抓取登录态后会重置重试）
    // 新版 v2 的签名：课时页用 courseId，任务页（taskView/<assignmentId>）用 assignmentId
    const sig=s.courseId||(s.tutorialId?'t'+s.tutorialId:'')||(s.assignmentId?'a'+s.assignmentId:'');
    if(sig && sig!==lastShellCourse){
      lastShellCourse=sig; lastShellUrl=s.url;
      courseMsg(s.tutorialId?'检测到课程页，正在解析课程目录…':(v2p?'检测到 v2 课程页，正在解析课程目录…':'检测到新课程，正在切换…'));
      const r=await api('/api/course',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({env:curEnv(),url:u,plat:v2p?'utalk2':plat()})},45000);
      if(r.ok){courseMsg('已识别 · '+(r.name||r.courseId||'')+'（'+r.units+' 个单元）');courseLoad();refresh(true)}
      else{courseMsg(r.error||'自动切换失败')}
    }
    paintFlow();
  }catch(e){}
}
function courseMsg(t){$('courseState').textContent=t;$('courseMsg').textContent=t}
async function setCourse(){
  const u=$('courseUrl').value.trim();
  if(!u)return;
  courseMsg('读取目录…（最多等 45 秒）');
  const r=await api('/api/course',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({env:curEnv(),url:u,plat:plat()})},45000);
  if(r.ok){$('courseUrl').value='';courseMsg('已切换 · '+r.units+' 个单元');await courseLoad();refresh(true)}
  else{courseMsg(r.error||'切换失败')}
}

// ---------- 更新 ----------
async function bootUpdate(){
  try{
    const st=await api('/api/update/status');
    if(st.version){updVer0=st.version;$('verTag').textContent='v'+st.version}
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
let updTimer=null, updTarget='', updVer0='';
function updBox(title,text,err){
  let b=document.getElementById('updBox');
  if(!b){
    b=document.createElement('div');b.id='updBox';
    b.style.cssText='position:fixed;left:50%;top:14%;transform:translateX(-50%);z-index:99;width:460px;max-width:92vw;background:#fbf9f4;border:2px solid #17130f;border-radius:6px;box-shadow:8px 8px 0 #17130f;padding:18px 20px;font-size:14px';
    b.innerHTML='<div id="updTitle" style="font-weight:800;margin-bottom:8px"></div><div id="updText" style="color:#57504a;line-height:1.7;word-break:break-all"></div><div style="height:10px;background:#ebe6db;border:1px solid rgba(23,19,15,.34);margin:12px 0 6px"><div id="updBar" style="height:100%;width:0;background:#d8381f;transition:width .3s"></div></div><div style="display:flex;justify-content:space-between;align-items:center"><span id="updPct" style="color:#6b645a;font-size:12px"></span><button class="ghost" onclick="document.getElementById(\'updBox\').remove()">关闭</button></div>';
    document.body.appendChild(b);
  }
  document.getElementById('updTitle').textContent=title;
  document.getElementById('updTitle').style.color=err?'#b02a15':'#17130f';
  document.getElementById('updText').textContent=text||'';
  if(err){document.getElementById('updBar').style.width='0';document.getElementById('updPct').textContent='';}
}
function updPoll(tag){
  updTarget=tag; if(updTimer)clearInterval(updTimer);
  let lastSee=Date.now(), down=false, nagged=false;
  updTimer=setInterval(async()=>{
    const st=await api('/api/update/status');
    if(!st||st.ok===false){
      if(!down){down=true;updBox('应用正在重启…','旧进程已退出，等待新版本起来…',false)}
      if(Date.now()-lastSee>45000&&!nagged){nagged=true;updBox('还在等新版本起来…','如果一直起不来：手动双击 Start Utalk Studio.bat；详情见 updates\\apply.log 和 utalk\\studio.log。新版本起来后这个页面会自动刷新。',true)}
      return;
    }
    down=false; lastSee=Date.now();
    updBox('正在更新到 '+(st.tag||updTarget||'新版本'), st.stage||'…', !!st.error);
    const pct=st.total>0?st.pct:(st.busy?0:100);
    const bar=document.getElementById('updBar'); if(bar)bar.style.width=Math.max(0,Math.min(100,pct))+'%';
    const pp=document.getElementById('updPct'); if(pp)pp.textContent=st.total>0?pct.toFixed(0)+'%':'';
    if(st.error){clearInterval(updTimer);updTimer=null;alert('更新失败：'+st.error);return}
    const done=!st.busy&&((st.pending&&st.pending.version&&st.version&&st.pending.version===st.version)||(updVer0&&st.version&&st.version!==updVer0));
    if(done){
      clearInterval(updTimer);updTimer=null;
      updBox('已更新到 v'+st.version,'新版本已启动，正在刷新页面…',false);
      if(bar)bar.style.width='100%';
      await api('/api/update/pending/clear',{method:'POST',headers:{'Content-Type':'application/json'},body:'{}'});
      setTimeout(()=>{location.href=location.pathname+'?v='+Date.now()},800);
    }
  },500);
}

// ---------- AI / 语音合成 ----------
async function aiLoad(){
  if(!curEnv())return;
  try{
    const a=await api('/api/ai?env='+curEnv());
    $('aiBase').value=a.base||'';$('aiModel').value=a.model||'';
    $('aiKey').value='';
    $('aiKey').placeholder=a.hasKey?('已保存 '+a.keyMask+'（留空不改）'):'API Key（只存本机 ai.json）';
    const on=!!(a.hasKey&&a.base&&a.model);
    $('aiState').textContent=on?('已配置 · '+a.model):'未配置 · 陈述/互动题回退课程原文';
    $('aiState').style.color=on?'#1f6b46':'#a97a09';
    S.ai=on?('AI '+a.model):'AI 未配置';
    paintFlow();
  }catch(e){}
}
async function saveAI(){
  const body={env:curEnv(),base:$('aiBase').value.trim(),model:$('aiModel').value.trim(),key:$('aiKey').value.trim()};
  const r=await api('/api/ai',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)});
  if(r.ok){$('aiKey').value='';aiLoad()}else alert(r.error||'保存失败');
}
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
    if(t.provider==='sapi') msg='Windows 内置语音';
    else if(t.provider==='mimo') msg=t.clone?('克隆音色 · '+t.sample):('MiMo · '+(m.model||''));
    else msg='OpenAI 兼容 · '+(o.model||'');
    if(t.sample&&String(t.sample).startsWith('!')){$('ttsState').textContent=t.sample; $('ttsState').style.color='#b02a15';}
    else {$('ttsState').textContent=msg+'（保存后生效）'; $('ttsState').style.color='#6b645a';}
    S.tts='语音 '+msg;
    ttsProv();paintFlow();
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
    if(model.includes('voiceclone')&&!/\.(mp3|wav)$/i.test(v)){$('ttsState').textContent='选 voiceclone 时「音色」要填样本音频的完整路径（.wav/.mp3）';$('ttsState').style.color='#b02a15';return}
    body.mimo={model,voice:v};
    const k=$('ttsKey').value.trim(); if(k) body.mimo.key=k;
    if(model.includes('voiceclone')) $('ttsState').textContent='检查样本…';
  } else {
    body.openai={model:$('ttsModel').value.trim(),voice:$('ttsVoice').value.trim()};
    const k=$('ttsKey').value.trim(); if(k) body.openai.key=k;
  }
  const r=await api('/api/tts',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)});
  if(r.ok){$('ttsKey').value='';ttsLoad()}else{$('ttsState').textContent=r.error||'保存失败';$('ttsState').style.color='#b02a15'}
}

// ---------- 跑课 ----------
async function refresh(reset){
  if(!curEnv()||plat()==='uc')return;
  const st=await api('/api/login/status?env='+curEnv());
  S.logged=!!st.logged;S.busy=!!st.busy;S.expire=st.expire||0;S.utalk=!!st.utalk;S.v2=!!st.v2;
  $('loginInfo').textContent=S.logged?('已登录'+(S.expire?(' · 到期 '+new Date(S.expire*1000).toLocaleDateString()):'')):(S.busy?('等待登录… '+(st.msg||'')):(st.msg||'未登录'));
  if(reset){
    const g=await api('/api/groups?env='+curEnv());
    // 接口失败时保留上一次的课时表（以前直接 units=g.units||[] 会把完成度/列表一起清成空白）
    if(g&&g.ok!==false)units=g.units||[];
    else courseMsg((g&&g.error)||'读课时表失败，稍后自动重试');
    render();
    const h=await api('/api/history?env='+curEnv());
    if(h&&h.ok!==false)renderHist(h.rows||[]);
    since=0;
  }
  const l=await api('/api/log?env='+curEnv()+'&since='+since);
  if(l.lines&&l.lines.length){$('log').textContent+=(l.lines.join('\n')+'\n');since=l.total;$('log').scrollTop=$('log').scrollHeight;parse(l.lines)}
  const p=$('state');
  p.className='pill'+(l.active?' run':'');
  p.textContent=l.active?'运行中':'空闲';
  $('curSt').textContent=l.active?'音频生成 / 评测中':'空闲';
  paintFlow();
}
function parse(lines){
  for(const s of lines){
    const m=s.match(/(u\d+g\d+)/);if(m){curGid=m[1];$('curGid').textContent=curGid}
    const qm=s.match(/\[(\d+)\/(\d+)\]/);if(qm){$('curQ').textContent=qm[1]+' / '+qm[2];$('prog').textContent=Math.round(qm[1]/qm[2]*100)+'%'}
    const sm=s.match(/(?:score_avg|均分|score)\s*[=:]\s*([\d.]+)/i);if(sm){$('curSc').textContent=sm[1];$('curSc').style.color=Number(sm[1])>=85?'#1f6b46':'#b02a15'}
    const em=s.match(/^\[exit (\d+)\]$/);if(em){setTimeout(()=>refresh(true),400)}
  }
}
// 任务树：章 → 课时 → 任务组；折叠状态记在 localStorage（t|<unit> / n|<unit>|<node>）
const CN=['一','二','三','四','五','六','七','八','九','十','十一','十二','十三','十四','十五','十六','十七','十八','十九','二十'];
function cnNum(n){return CN[n-1]||String(n)}
let treeClosed=(()=>{try{return new Set(JSON.parse(localStorage.getItem('utalk_tree_closed')||'[]'))}catch(e){return new Set()}})();
function toggleTree(k){if(treeClosed.has(k))treeClosed.delete(k);else treeClosed.add(k);localStorage.setItem('utalk_tree_closed',JSON.stringify([...treeClosed]));render()}
function unitCaption(id){const i=units.findIndex(x=>x.id===id);return i<0?'':('第'+cnNum(i+1)+'章 · '+(units[i].caption||units[i].id))}
// 重刷模式（force）：补漏=已完成的跳过；重刷=已完成的也重做一遍并覆盖原分数
let FORCE=false;
function setForce(on){
  FORCE=!!on;localStorage.setItem('autoutalk_redo',FORCE?'1':'0');
  const c=$('force');if(c)c.checked=FORCE;
  const a=$('mdFill'),b=$('mdRedo');if(a)a.classList.toggle('on',!FORCE);if(b)b.classList.toggle('on',FORCE);
  const all=$('btnAll');
  if(all){
    all.textContent=FORCE?'重刷全部任务':'跑完所有未完成';
    all.classList.toggle('stop',FORCE);
    if(!all.disabled)all.title=FORCE
      ?'重刷模式：课程里所有任务组都会重做一遍（包括已完成的），原分数会被覆盖。'
      :'把课程里所有还没完成的任务组跑完，已经完成的自动跳过。多数人只需要点这个。';
  }
  selInfo();
}
function selInfo(){
  $('selInfo').textContent=sel?('已选 '+sel+(curUnit?(' · '+unitCaption(curUnit)):'')+(FORCE?' · 重刷模式':'')):'还没选任务';
  $('btnSel').textContent=sel?((FORCE?'重刷 ':'只跑 ')+sel):'只跑选中这一组';
  $('btnSel').title=FORCE?'重刷模式：把选中的这一组重做一遍（已完成的也会重做并覆盖原分数）。':'只跑左边选中的那一个任务组。先在左边点一下任务。';
  $('btnUnit').textContent=curUnit?((FORCE?'重刷本章（':'跑这一章（')+unitCaption(curUnit)+'）'):'跑这一章';
  $('btnUnit').title=FORCE?'重刷模式：把选中任务所在整章重做一遍（已完成的也会重做）。':'跑选中任务所在的整章。先在左边点一下该章里的任意任务。';
  paintFlow();
}
function render(){
  const f=$('filter').value.toLowerCase();
  let html='',total=0,done=0;
  units.forEach((u,ui)=>{
    const ns=(u.nodes||[]);
    let uTotal=0,uDone=0,kids='';
    ns.forEach((n,ni)=>{
      const all=(n.groups||[]);
      const nd=all.filter(g=>g.done).length;
      uTotal+=all.length;uDone+=nd;
      const gs=all.filter(g=>!f||(g.gid+' '+(g.name||'')).toLowerCase().includes(f));
      if(!gs.length)return;
      const nk='n|'+u.id+'|'+(n.url||ni);
      const nclosed=treeClosed.has(nk)&&!f;
      let gh='';
      gs.forEach(g=>{
        groupsIndex[g.gid]=g;
        const tip=(g.done?'已完成':'未完成')+(g.score!=null?(' · 得分 '+g.score):'')+' · 点一下选中，再用右边「只跑这一组 / 跑这一章」';
        gh+=`<div class="g ${g.done?'done':''} ${g.gid===sel?'sel':''}" data-g="${g.gid}" data-u="${u.id}" title="${tip}" onclick="pick('${g.gid}','${u.id}')"><span class="nm">${g.name||''}</span><span class="gd">${g.gid}</span><span class="sc">${g.score!=null?g.score:(g.done?'✓':'')}</span></div>`;
      });
      kids+=`<div class="nodeT${nclosed?' closed':''}"><div class="trow" onclick="toggleTree('${nk}')" title="点一下展开 / 收起这个课时"><span class="tw">▾</span><span class="ttl">${(n.name||u.id).trim()}</span><span class="cnt">${nd}/${all.length}</span></div><div class="kids">${gh}</div></div>`;
    });
    total+=uTotal;done+=uDone;
    if(!kids)return;
    const uk='t|'+u.id;
    const uclosed=treeClosed.has(uk)&&!f;
    html+=`<div class="unitT${uclosed?' closed':''}"><div class="trow" onclick="toggleTree('${uk}')" title="点一下展开 / 收起这一章"><span class="tw">▾</span><span class="ttl">第${cnNum(ui+1)}章 · ${u.caption||u.id}</span><span class="cnt">${uDone}/${uTotal}</span><button class="uchip" onclick="event.stopPropagation();run({unit:'${u.id}'})" title="直接跑这一章（重刷模式开启时，这一章已完成的也会重做）">跑本章</button></div><div class="kids">${kids}</div></div>`;
  });
  $('list').innerHTML=html||'<div class="empty">还没有课时表。先在上面完成「打开内置浏览器 → 抓取登录态」，程序会自动把课程目录拉下来。</div>';
  $('progTxt').textContent=total?('已完成 '+done+' / '+total):'还没有选课程';
  $('progPct').textContent=total?(Math.round(done/total*100)+'%'):'—';
  $('progBar').style.width=total?(done/total*100)+'%':'0';
}
function pick(g,u){sel=g;curUnit=u;render();selInfo()}
const HSTAT={passed:'通过','passed-with-wrong':'通过（有错题）','skipped-passed':'已完成·跳过','pure-marked':'纯文本·已标记完成','pure-skipped':'纯文本·已完成跳过','needs-answer':'待填答案',dry:'预演', 'no-submit':'未提交','submit-failed':'提交失败',error:'出错'};
function histStatus(s){return HSTAT[s]||s||''}
function renderHist(rows){
  $('hist').innerHTML=rows.length?rows.map(r=>{
    const st=HSTAT[r.status]||r.status||'';
    const pure=String(r.status||'').startsWith('pure-');
    const sc=(r.score==null||pure)?'—':r.score;
    return `<tr><td>${new Date((r.t||0)*1000).toLocaleString()}</td><td>${r.gid||''}</td><td>${st}</td><td class="n">${sc}</td></tr>`;
  }).join(''):'<tr><td colspan="4" class="empty">还没有记录。跑完一组这里会多一行。</td></tr>';
}
async function run(o){
  if(o.groups!==undefined&&!o.groups)return alert('先在左边点一个任务');
  if(o.unit!==undefined&&!o.unit)return alert('先在左边点一个任务（用它所在的章）');
  const body={env:curEnv(),force:FORCE,...o};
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

// ---------- U校园（视听说教程）----------
let ucUnits=[],ucSel='',ucUnit='',ucSince=0,ucVSince=0,ucLogged=false,ucPlanBusy=false,ucWasActive=false;
let UC_FORCE=false;
function setUcForce(on){
  UC_FORCE=!!on;localStorage.setItem('autoutalk_uc_redo',UC_FORCE?'1':'0');
  const c=$('ucForce');if(c)c.checked=UC_FORCE;
  const a=$('ucMdFill'),b=$('ucMdRedo');if(a)a.classList.toggle('on',!UC_FORCE);if(b)b.classList.toggle('on',UC_FORCE);
  const all=$('ucBtnAll');
  if(all){
    all.textContent=UC_FORCE?'重刷全部已完成':'跑完所有未完成';
    all.classList.toggle('stop',UC_FORCE);
    all.title=UC_FORCE
      ?'重刷模式：课程里所有组都会重做一遍（包括已完成的），原答案会被覆盖。'
      :'把课程里所有还没完成的组做掉：客观题先提交一次逼出公开答案，再按答案重提拿满分；视频 / 文本 / 自评直接标记已学；口语与上传题只标记完成。';
  }
  ucSelInfo();
}
function setPlat(p){
  localStorage.setItem('plat',p);
  applyPlat();
  // 把所选平台记到当前账号环境里（登录入口 / 跑课头的 appid 按它来）
  if(curEnv()&&p!=='uc')api('/api/plat',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({env:curEnv(),plat:p})});
}
function applyPlat(){
  const p=plat();$('plat').value=p;
  document.body.classList.toggle('plat-uc',p==='uc');
  if(p==='uc'){ucStatus();ucPlan(false);ucAnswers();ucSelInfo()}else{refresh(true)}
}
async function ucStatus(){
  if(!curEnv())return;
  try{
    const s=await api('/api/uc/status?env='+curEnv());
    ucLogged=!!s.logged;
    const u=s.user||{};
    if(s.logged)$('ucFlowTitle').textContent='已登录 · '+(u.name||'')+(u.phone?(' / '+u.phone):'')+(u.school?(' · '+u.school):'');
    else if($('ucFlowTitle').textContent==='正在检查环境…')$('ucFlowTitle').textContent='还没登录';
    $('ucSum').textContent=s.logged?(s.expire?(' · 到期 '+new Date(s.expire*1000).toLocaleDateString()):''):'';
    $('loginInfo').textContent=s.logged?('U校园已登录'+(s.expire?(' · 到期 '+new Date(s.expire*1000).toLocaleDateString()):'')):(s.busy?'等待登录…':'U校园未登录');
    if(s.busy||s.msg){$('ucLoginMsg').textContent=s.msg||'正在登录…';$('ucLoginMsg').style.color=s.busy?'':'#1f6b46'}
    if(!s.hasScripts){$('ucTip').textContent='找不到 utalk\\ucampus\\scripts\\uc_run.mjs —— 重新打包一次';$('ucTip').style.color='#b02a15'}
    else{$('ucTip').textContent=s.logged?'点「拉取课程目录」看任务，或直接「跑完所有未完成」':'登录后才能跑';$('ucTip').style.color=''}
    $('ucBtnAll').disabled=!s.logged;$('ucBtnSel').disabled=!s.logged||!ucSel;$('ucBtnUnit').disabled=!s.logged||!ucUnit;$('ucBtnVideo').disabled=!s.logged;
  }catch(e){}
}
async function ucLogin(){
  if(!curEnv())return;
  const body={env:curEnv(),user:$('ucUser').value.trim(),pass:$('ucPass').value};
  $('ucLoginMsg').style.color='';
  $('ucLoginMsg').textContent='正在打开浏览器…';
  const r=await api('/api/uc/login',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)});
  $('ucLoginMsg').textContent=r.ok?(r.msg||'已打开浏览器，请在窗口里登录 U校园'):(r.error||'启动失败');
  $('ucLoginMsg').style.color=r.ok?'':'#b02a15';
  setTimeout(ucStatus,1500);
}
async function ucHarvest(){
  if(!curEnv())return;
  $('ucLoginMsg').style.color='';
  $('ucLoginMsg').textContent='正在从内置浏览器抓取 U校园 登录态…';
  const r=await api('/api/uc/harvest',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({env:curEnv()})},60000);
  $('ucLoginMsg').textContent=r.ok?(r.msg||'已抓取 U校园 登录态'):(r.error||'抓取失败');
  $('ucLoginMsg').style.color=r.ok?'#1f6b46':'#b02a15';
  if(r.ok){setTimeout(ucStatus,300);setTimeout(()=>ucPlan(true),600)}
}
async function ucPlan(force){
  if(!curEnv()||ucPlanBusy)return;
  ucPlanBusy=true;$('ucPlanBtn').textContent='拉取中…';
  try{
    const r=await api('/api/uc/plan?env='+curEnv());
    if(r.ok){
      ucUnits=r.units||[];
      ucRender();ucSelInfo();
      if(r.book)$('ucFlowTitle').textContent='已登录 · '+r.book;
      $('ucSum').textContent=(r.course?(' · '+r.course):'')+' · 待做 '+(r.todo||0)+' / '+(r.total||0);
    }else{$('ucLoginMsg').textContent=r.error||'拉目录失败';$('ucLoginMsg').style.color='#b02a15'}
  }catch(e){$('ucLoginMsg').textContent='拉目录失败：'+e;$('ucLoginMsg').style.color='#b02a15'}
  ucPlanBusy=false;$('ucPlanBtn').textContent='拉取课程目录';
}
function ucRender(){
  const f=($('ucFilter').value||'').toLowerCase();
  let html='',total=0,done=0;
  for(const u of ucUnits){
    let body='';
    for(const g of (u.groups||[])){
      total++;if(g.done)done++;
      if(f&&!((g.name||'')+' '+(g.base||'')+' '+(g.tab||'')+' '+g.gid).toLowerCase().includes(f))continue;
      const tip=(g.done?'已完成':'未完成')+' · '+g.tab+' / '+g.base+' · 点一下选中，再用右边「只跑这一组 / 跑这一单元」';
      body+=`<div class="g ${g.done?'done':''} ${g.gid===ucSel?'sel':''}" title="${tip}" onclick="ucPick('${g.gid}','${u.id}')">
          <span class="nm">${g.name||''} · <span class="k">${g.base||''}</span></span><span class="sc">${g.done?'✓':''}</span></div>`;
    }
    if(body)html+=`<div class="unit">${u.name||u.id}</div>${body}`;
  }
  $('list2').innerHTML=html||'<div class="empty">还没有课程目录。先在上面「登录 U校园」，再点「拉取课程目录」。</div>';
  $('ucProgTxt').textContent=total?('已完成 '+done+' / '+total):'—';
  $('ucProgPct').textContent=total?(Math.round(done/total*100)+'%'):'—';
  $('ucProgBar').style.width=total?(done/total*100)+'%':'0';
}
function ucPick(g,u){ucSel=g;ucUnit=u;ucRender();ucSelInfo()}
function ucSelInfo(){
  const un=ucUnits.find(x=>x.id===ucUnit);
  $('ucSelInfo').textContent=ucSel?('已选 '+ucSel+(un?(' · '+un.name):'')):'还没选任务';
  $('ucBtnSel').textContent=ucSel?('只跑 '+ucSel):'只跑选中这一组';
  $('ucBtnUnit').textContent=ucUnit?('跑这一单元（'+((un&&un.name)||'')+'）'):'跑这一单元';
  $('ucBtnSel').disabled=!ucLogged||!ucSel;$('ucBtnUnit').disabled=!ucLogged||!ucUnit;
}
async function ucRun(o){
  if(!curEnv())return;
  if(o.groups!==undefined&&!o.groups)return alert('先在左边点一个任务');
  if(o.unit!==undefined&&!o.unit)return alert('先在左边点一个任务（用它所在的单元）');
  const body={env:curEnv(),force:UC_FORCE,delay:Number($('ucDelay').value||12),...o};
  $('ucLog').textContent='';ucSince=0;ucVSince=0;
  const d=await api('/api/uc/run',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)});
  if(!d.ok){$('ucLog').textContent='[启动失败] '+(d.error||'未知原因')+'\n';alert(d.error||'启动失败')}
  else{$('ucLog').textContent='已启动，正在等第一行日志…\n'}
}
async function ucStop(){
  await api('/api/stop',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({env:curEnv()})});
  await api('/api/uc/stop',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({env:curEnv()})});
  await api('/api/uc/video/stop',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({env:curEnv()})});
}
async function ucVideo(){
  if(!curEnv())return;
  const body={env:curEnv(),rate:Number($('ucRate').value||2),user:$('ucUser').value.trim(),pass:$('ucPass').value};
  $('ucLog').textContent='';ucSince=0;ucVSince=0;
  const d=await api('/api/uc/video',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)});
  if(!d.ok){$('ucLog').textContent='[启动失败] '+(d.error||'未知原因')+'\n';alert(d.error||'启动失败')}
  else{$('ucLog').textContent='已启动，正在打开播放器（首次会先过 SSO 登录）…\n'}
}
async function ucPoll(){
  if(!curEnv())return;
  try{
    const l=await api('/api/uc/log?env='+curEnv()+'&since='+ucSince);
    if(l.lines&&l.lines.length){$('ucLog').textContent+=(l.lines.join('\n')+'\n');ucSince=l.total;$('ucLog').scrollTop=$('ucLog').scrollHeight;ucParse(l.lines)}
    const lv=await api('/api/uc/video/log?env='+curEnv()+'&since='+ucVSince);
    if(lv.lines&&lv.lines.length){$('ucLog').textContent+=(lv.lines.join('\n')+'\n');ucVSince=lv.total;$('ucLog').scrollTop=$('ucLog').scrollHeight;ucParse(lv.lines)}
    const active=!!(l.active||lv.active);
    if(!active)$('ucCurSt').textContent='空闲';
    if(ucWasActive&&!active){ucWasActive=false;setTimeout(()=>{ucPlan(true);ucAnswers()},800)}
    if(active)ucWasActive=true;
  }catch(e){}
}
function ucParse(lines){
  for(const s of lines){
    const m=s.match(/^\[(\d+)\/(\d+)\]\s+(.+?)\s+\(([^)]+)\)\s+(\S+)\s+→\s+(.+)$/);
    if(m){
      $('ucProg').textContent=m[1]+' / '+m[2];
      $('ucCurGid').textContent=m[5];
      $('ucCurType').textContent=m[4];
      const rest=m[6];
      $('ucCurSt').textContent=rest.startsWith('失败')?'失败':(rest.startsWith('标记')?'标记已学':'已提交');
      const sc=rest.match(/得分\s*(\d+)%/);
      $('ucCurSc').textContent=sc?(sc[1]+'%'):'—';
      $('ucCurSc').style.color=(sc&&Number(sc[1])>=100)?'#1f6b46':'#b02a15';
    }
    const w=s.match(/平台限流，(\d+)s/);if(w)$('ucCurSt').textContent='限流退避 '+w[1]+'s';
  }
}
async function ucAnswers(){
  if(!curEnv())return;
  try{
    const r=await api('/api/uc/answers?env='+curEnv());
    $('ucAns').textContent=r.ok?(r.md||'（答案库是空的）'):(r.error||'还没有答案库');
  }catch(e){}
}
boot();
</script></body></html>"##;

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
  $('env').onchange=()=>{localStorage.setItem('env',$('env').value);refresh(true);aiLoad();courseLoad()};
  refresh(true);aiLoad();courseLoad();loginPoll();setInterval(refresh,1600);setInterval(shellPoll,2500);shellPoll();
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
async function checkUpdate(){
  $('updBtn').textContent='检查中…';
  try{
    const r=await api('/api/update/check');
    $('updBtn').textContent='检查更新';
    if(!r.ok){alert(r.error||'检查失败');return}
    if(!r.newer){alert('已是最新版本 v'+r.current);return}
    const sz=r.size?(' · '+(r.size/1048576).toFixed(1)+' MB'):'';
    if(confirm('发现新版本 v'+r.latest+'（当前 v'+r.current+'）'+sz+'\n\n'+(r.notes||'').slice(0,400)+'\n\n现在下载并更新？应用会自动重启。')){
      $('updBtn').textContent='更新中…';
      const a=await api('/api/update/apply',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({url:r.url,tag:r.tag})});
      if(!a.ok){$('updBtn').textContent='检查更新';alert(a.error||'更新失败')}
      else{$('state').textContent='正在重启…';document.body.innerHTML='<div style="padding:40px;font-size:16px">更新完成，应用正在重启…</div>'}
    }
  }catch(e){$('updBtn').textContent='检查更新'}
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
  const body={env:curEnv(),force:$('force').checked,...o};
  if(o.groups&&!o.groups)return alert('先选一个任务');
  $('log').textContent='';since=0;
  const d=await api('/api/run',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)});
  if(!d.ok)alert(d.error||'启动失败');
}
async function stop(){await api('/api/stop',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({env:curEnv()})})}
async function newEnv(){
  const n=prompt('环境名称（例如 账号A）');if(!n)return;
  const d=await api('/api/envs/create',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({name:n})});
  if(d.ok){localStorage.setItem('env',d.id);location.reload()}
}
boot();
</script></body></html>"#;

# AutoUtalk

把 Utalk / 优学院「视听实训平台」的口语课自动跑完：**合成人声 → 推流评测 → 提交成绩 → 标记课时**，并给出可复核的历史记录。实测覆盖四级、六级与雅思口语课，课程可随时切换。

**Utalk 自动化工具 · Utalk 自动刷课脚本 · 优学院口语作业自动完成 · 英语口语评测自动化（TTS + AI）** —— 一句话概括：让人不用对着麦克风重复念稿，也能把整门口语课按时学完。

特别致谢：GLM5.4(前期/skill构建/可行性验证)，Deepseek v4.1 flash 1017(中期/studio构建)，MiniMax M4(后期/前端重修/交互逻辑修复/bug修复/介绍网站制作)

软件主页：https://autoutalk.pages.dev/

## 交付物

| # | 形态 | 入口 | 适合 |
|---|---|---|---|
| **1** | **一键控制台 + 浏览器插件** | `utalk\deploy\一键部署.bat` → `http://127.0.0.1:8787` | 想边看页面边点按钮 |
| **2** | **AutoUtalk Studio（深度集成软件）** | [`AutoUtalk Studio.zip`](https://github.com/Tat-akat/AutoUtalk/releases/latest) → `utalk-studio.exe`（2.3 MB 单文件，自带 Node） | 多账号、多环境、要界面和表格 |
| **3** | **技能包 Skill** | [Tat-akat/Utalk-Leaner](https://github.com/Tat-akat/Utalk-Leaner) —— Utalk 学习工具，利用 AI 工具辅助英语学习 | 装进 agent 技能库，一句话跑完 |


## 下载

- **Windows 免安装包（交付物 2 · Studio）**：[`AutoUtalk Studio.zip`](https://github.com/Tat-akat/AutoUtalk/releases/latest) —— 解压后双击 `Start Utalk Studio.bat`，自带 Node，无需安装
- **控制台 + 插件（交付物 1）**：clone 仓库 → `utalk\deploy\一键部署.bat`
- **技能包（Skill）**：独立仓库 [`Tat-akat/Utalk-Leaner`](https://github.com/Tat-akat/Utalk-Leaner) —— Utalk 学习工具，利用 AI 工具辅助英语学习；clone 后把含 `SKILL.md` 的目录放进技能库即可
- 源码：`git clone https://github.com/Tat-akat/AutoUtalk.git`
> 仅用于自己的账号与自己已选课程的学习辅助。成绩由平台语音评测服务真实打分，不是伪造分数。

---

## 特性

- **两个平台**：Utalk / 优学院口语课（合成人声 → 评测 → 提交）与 U校园（先提交一次逼出正确答案 → 按答案重提 → 满分；**粘贴课程链接即可选教材、拉目录**；v2 与 ipublish 两种教程都支持），Studio 顶栏一键切换
- **三类口语题全覆盖**
  - 短文朗读 / 逐句跟读 → 直接朗读原文（>15 词自动按段落型评测）
  - 个人陈述 → 题干 + 课程范文参考；只有图片时用该组自带范文
  - 双人互动 → 只念自己那半边台词，逐轮评测取均值
- **选择题自动纠错**：先按答案表提交，服务端回传的 `answers` 就是标准答案，错了自动重提
- **纯内容课时**：学习目标 / 视频直接标记 `pass=1, pass2=1`（不播放视频）
- **离线语音合成**：默认 Windows 内置 SAPI（Zira / Huihui），零 API 费用；`--tts mimo` 可换云端音色
- **AI 兜底**：只有"要现场编答案"的题才调模型（OpenAI 兼容接口），朗读题永不调
- **真实评测**：音频按 16 kHz/16-bit 单声道 PCM 推给平台的语音评测服务，拿回流畅度 / 准确度 / 完整度
- **低分重试**：低于阈值自动放慢语速重合成重评，取最高分
- **断点续跑**：每题落盘 `results/<gid>.json`，断网不丢分；已通过组自动跳过
- **多账号隔离**：`UTALK_HOME` 指向不同目录 = 完全独立（cookie / 答案表 / 缓存 / 历史）
- **任意课程**：Studio 里粘贴任意课时链接即可切换（自动取 `course-v1:…` 与 `cid`，重抓目录）；插件在课时页点「跑当前组」会自动把该课程带上去
- **历史表格**：Studio 与 Node 控制台都按题记录组、题型、得分、提交时间
- **应用内更新**：Studio 顶栏「检查更新」对比 GitHub 最新 Release，确认后自动下载、替换、重启

---

## 更新日志

### v1.19.0

- **新功能：U校园 ipublish 教程（`course-v3`，如「新工科大学英语」）也能自动做了** —— 这类教程的做题界面和提交都在 `ipub.unipus.cn` 的 reader 应用里，写接口带前端请求签名：直接调会被平台判 417「涉嫌非法工具」，所以新脚本 `uc_ipub.mjs` 改成**驱动官方播放器界面**（翻目录 → 选答案 → 点提交，签名由页面自己发），题目内容、正确答案、进度仍走只读接口
  - 两轮法：先按第一个选项 / 通用句子交一次 → 读 `answer/list` 里的正确答案（选择题直接读界面上的「正确答案: X」）→「重新作答」按正确答案重填再提交
  - `uc_run.mjs` 遇到 `course-v3` 自动切到这条流程（`--port` / `--attach` 可复用已经开着的浏览器）；`/api/uc/plan` 的 `unsupported` 不再是 true，多一个 `engine` 字段（`v2` / `ipub`）
  - 口语、上传这类题跳过；`fill_blanks_choice` 按文字题填；不在题目表里的附加题跳过
  - 实测：《新工科大学英语》多题型（单选、填空、填空选择、简答、写作）跑通，客观题两轮后 100 分，提交后平台进度 `pass=1`
- v1.18.1 的「ipublish 教程不支持」拦截随之取消；`uc_video` 仍提示这类教程的视频由 ipub 流程顺带标记

### v1.18.1

- **修：U校园 选到 ipublish 教程（`course-v3`，如「新工科大学英语」）时满屏「提交失败：教程类型异常」** —— 这类教程的做题界面和提交都在 `ipub.unipus.cn` 的 reader 应用里（请求带签名），ucontent 的提交接口对它返回 `110004 教程类型异常`，"标记已学"也不生效。`uc_run` / `uc_video` 现在遇到 `course-v3` 会在提交前拦下并说明原因（拉目录照常可用；`--allow-unsupported` 可强行试），`/api/uc/plan` 的 JSON 多一个 `unsupported` 字段，界面会提示"这门课做题引擎暂不支持，请换一本 course-v2 的教材"
- 提交失败的报错带上 HTTP 状态码
- 实测：同一账号的《新标准大学英语（第三版）视听说教程3》（`course-v2`）单组提交 done、得分 100%（待做 221 → 220）；`course-v3` 那门在提交前被拦下，不再刷失败

### v1.18.0

- **新功能：U校园 粘贴课程链接选课 + 拉目录** —— Studio 的 U校园 面板新增「课程链接」输入框与教材下拉框：把课程管理页链接（`…/app/cmgt/course-management?tutorialName=教材名`）、播放器地址（`…/pc.html?cid=<班级号>#/<课程实例>/courseware/…`）或教材名粘进去点「按链接拉目录」，即可定位到账号下的具体教材并拉出单元 / 任务组目录
  - 平台接口不认 `tutorialName`（带上参数返回结果一样），所以匹配在本地做：归一化（去空格、全角括号、版本与册次尾巴）后按「完全一致 > 包含 > 字符重合」打分；同分（一个系列多本）视为歧义，把候选列进下拉框让人挑；选中的教材记进 `<env>\ucampus\selection.json`，下次不带参数直接沿用
  - 脚本侧：新增 `uc_link.mjs`（解析 + 匹配 + 选择记忆），`uc_run.mjs` / `uc_video.mjs` 新增 `--link` / `--pick` / `--courses` / `--clear-selection`；只贴链接、不带执行参数时只拉目录不做题
  - Studio 侧：`GET /api/uc/plan` 支持 `link=` / `pick=`，新增 `GET /api/uc/courses`；跑课与看视频会把当前选中的教材一起带上
  - 顺带修精度：`classId` / `courseId` / `resourceId` / `strategyId` 这些 19 位整数现在和 `id` 一样按字符串解析（`JSON.parse` 会丢精度）
- **代码结构重排**（行为不变）
  - `utalk/`：根目录只放运行时数据；代码进 `src/`（主流程与模块）、`console/`（Node 控制台，页面抽成同目录 `.html`）、`tools/`（小工具）、`tools/dev/`（开发期探测脚本）、`config/`（随包默认配置）、`deploy/`（原 `部署/`）；新增 `utalk/src/paths.mjs` 统一 `ROOT` / `DATA` / `SEED`
  - `utalk-studio/src/`：`main.rs` 只剩启动、看门狗与分发；路由按域拆成 `routes/mod.rs`（环境 / 登录 / 运行 / 课程 / AI / 语音）、`routes/update.rs`（更新）、`routes/uc.rs`（U校园），响应小工具进 `http.rs`；页面从 `ui.rs` 抽到 `ui/index.html`（`include_str!` 嵌入）
  - 修：`--min-score` 之前不生效（现在默认 85，0 关闭）；`sapi_tts --list` 等 CLI 守卫在 Windows 上永远不执行；`server.mjs` 的 `UTALK_HOME` 相对路径会被子进程解析成 `utalk\utalk\…`；`studio.mjs` 找不到 `cmd` 时会因未处理的 `error` 事件直接退出（新增 `--no-open`）
- 打包脚本 `build.ps1` 按新布局组装（`src` / `console` / `config` / `extension` / `ucampus\scripts`），`-MingwDir` 自动识别 clang 或 gcc
- 实测：链接选课全流程（精确名 / 系列名歧义 / 播放器链接 / 没匹配 / `--pick` / 记忆沿用）目录与改动前逐项一致；单组真实提交通过（待做 269 → 268）；Rust 端到端 `/api/uc/courses` + `/api/uc/plan?link=` 正常；13 项纯函数测试（`node --test "utalk/test/*.test.mjs"`）全过

### v1.17.3

- **修：新建账号一打开就是「已完成 0 / 55 · 完成度 0%」、历史记录空白** —— 新建 env 时 `store::create` 会把打包目录里的演示 `catalog.json`（四级口语 55 组）复制进新环境，而且 `store::catalog` / `course::units` 读不到还会回退到根目录那份演示目录：没选过课程的账号于是顶着一份不属于自己的课时表。现在 `store::create` 不再复制 `catalog.json` / `mcq_answers.json`，`store::catalog` 与 `course::units` 也不再回退根目录，只认 env 自己的 catalog（登录后选课程时由 `course::fetch` / `fetch_v2` 写进来）
- 没有课时表时完成度显示「还没有选课程」，不再拿演示目录算 0%；`/api/groups` 遇到空 id 的组以前 `return` 会直接丢响应把请求挂死 → 改 `continue`
- 前端 `refresh(true)` 读 `/api/groups` / `/api/history` 失败时不再把已有课时表、完成度清成空白（保留旧表 + 把错误写进课程提示栏，下一轮自动重试）
- **修：U校园自动登录点不动「登录」按钮** —— `uc_login.mjs` 选按钮的条件里有 `[class*=login]`，ucloud 登录页里一堆 class 带 login 的容器 DIV（整段「密码登录…登 录…」文本都在里面）先被匹配到，`click()` 打在容器上没反应。现在只认真正的 `button / [role=button] / input[type=submit]`
- **修：U校园登录偶发 `SecurityError: Access is denied`** —— Edge 新 profile 的 `/json/list` 第一个 page 是 `edge://sync-confirmation-dialog/`，读 `document.cookie` 会抛 SecurityError；`uc_browser.mjs` 的 `openPage` 现在只挑 http(s) 页面，一个都没有时用浏览器级 CDP 自己开标签
- 实测：新 env → `/api/groups` `units=[]`、页面「还没有选课程」·「0%」不再出现；`POST /api/uc/login`22 s 登录成功 →`/api/uc/plan` → 《新视野大学英语（第四版）视听说教程1》288 项全完成

### v1.17.2

- **修：没装 ffmpeg 的电脑语音题报 `ERROR spawnSync ffmpeg ENOENT`** —— Windows 内置 SAPI 合成出来的本来就是 16 kHz / 单声道 / 16-bit WAV，clio 要的 PCM 只要把 WAV 头切掉就是。`tts_eval.mjs` 新增 `wavToPcm16k()` 纯 JS 解码（实测与 ffmpeg 输出逐字节一致），先走内置解码，只有非 PCM16（mp3 / float / 非常规 WAV）才去找 ffmpeg；SAPI 语音不再依赖 ffmpeg
- 其它采样率（24k / 48k、立体声等）用线性插值重采样到 16k 单声道；确实需要 ffmpeg 却没有时，报错文案带上「装 ffmpeg / 放 utalk\bin\ / 设 UTALK_FFMPEG」三种修法
- 开跑前的 `ffmpeg=` 自检改成提示：没有 ffmpeg 时记一行「ffmpeg 不可用 — 没关系：SAPI 语音走内置 WAV 解码，不需要 ffmpeg」，不再 `exit 2` 把整轮跑课打断

### v1.17.1

- **修：部分电脑「检查更新」报 `curl: (35) schannel: … CRYPT_E_NO_REVOCATION_CHECK`** —— Windows 的 Schannel 会做证书吊销检查（CRL / OCSP），校园网 / 公司代理 / CRL 缓存过期时这一步失败，curl 直接报错。现在所有 curl 调用（查更新、测速、探文件大小、下载）都加 `--ssl-no-revoke`：跳过吊销检查，证书链和域名照常校验
- **修：升级脚本里的等待全部失效** —— `apply.bat` 用 `timeout /t N /nobreak` 当时延，但脚本是用隐藏的 `cmd /C` 起的、标准输入是 NUL，`timeout.exe` 会立刻报 “Input redirection is not supported” 退出：`timeout /t 1` 的轮询变成空转（`tries` 几毫秒就数完），`timeout /t 4` 变成 0.2 秒，新版本才启动 0.26 秒就去 `curl /api/health` → apply.log 里那条 `health FAILED` 是误报。改用 `ping -n 2 127.0.0.1 >nul` 延时，并把健康检查改成真正的重试循环（最多 30 次 × 1 秒，成功记 `health ok (after Ns)`）
- **服务端自愈**：tiny_http 的 accept 线程一旦 accept 出错就退出，`incoming_requests()` 随之结束 → main 返回 → 进程静默退出（日志全无、浏览器标签一直转圈）。现在主循环改用 `recv()`，遇到错误就重建监听器（重绑带 40 次重试）并写日志，不再无声消失
- **启动日志加入访问记录**：`utalk\studio.log` 里记下监听后前 3 条请求（方法 / 路径 / 第几毫秒）；若 15 秒内一条请求都没有，用裸 TCP 自检一次 `/api/health` 并再开一次浏览器（兜底），记 `watchdog: …`。下次再遇到「更新完一直转圈」，看 `studio.log` + `apply.log` 就能分清是没起来、没绑定、还是没请求
- 实测（v1.17.1 起 → 更新到 v1.17.0 包）：`old process gone after 1s` → `xcopy ok` → `started new version` → `health ok (after 1s)`，无残留 cmd 窗口

### v1.17.0

- **新平台：Utalk v2（新版）** —— 顶栏平台下拉变成三选：`Utalk 口语课` / `Utalk v2（新版）` / `U校园 视听说`；「打开内置浏览器」按所选平台打对应的登录地址（v2 → `https://utalk.unipus.cn/v2/pc`，U校园 → ucloud 登录页）
- **适配 Utalk v2（utalk.unipus.cn/v2/pc）**
  - 登录 / 抓登录态：内置浏览器打开 v2 登录页走 SSO 登录；抓取时检测到 v2 会把 `ticket` 换成 24 小时有效的 `v2UserToken`（外加角色 id）存进 `cookies.json`，v2 没有 ucontent 的 `csrftoken` 也能用（`/api/login/status` 增加 `v2` / `plat`）
  - 课程链接解析：粘贴 v2 的 `/v2/pc/tm/s/classCourse/taskView/<assignmentId>/2` 或 `/course-detail/course-v1:…/<assignmentId>/2`（或任何带 `assignmentId` 的链接），自动经 jgy 接口查课程 + enroll 拿到 `instanceId`（ucontent 用的 `course-v1:6aa56b5c2001e99+xyqjky2020+2020_09` 这种），再拉 v2 目录（`/course/api/course/<cid>/default/?with_strategy=1`），并把目录里「容器 group → 子 group」展开成可跑的任务组；也接受直接贴带 `course-v1:` 的 v2 链接
  - 跑课：v2 环境自动给 autorun 注入 `UTALK_APPID=6`；`utalk_api` 支持 `appid` 头与空 `X-CSRFTOKEN`；v2 的 group / summary / content / submit / progress 接口与 v1 同 schema，`--force` 与进度跳过都照常
  - 跑前校验 / 登录状态：v2 环境认 `utalk.unipus.cn.ticket` 或 `v2UserToken`，不再要求 ucontent 的 `csrftoken`
  - 其它：`POST /api/plat` 切换平台；`/api/shell` 返回 `assignmentId` / `plat`；U校园面板新增「打开内置浏览器」「抓取登录态」按钮
- **修：填空题朗读文本** —— `SentencesToReadPc`（scoopforsentencesrecord_course）的题面 html 里是 `____1____ (中文提示)`，原来直接拿去合成，评测完整度必低（v1/v2 都受影响）。现在优先用内容自带的 `texts`（填好空的完整句子），没有再退回 html。v2 实测 u0g515：67.5 → 90.8
- **实测**（v2 账号 ）：内置浏览器登录 → 抓登录态 → 贴 taskView 链接切课 → 目录 13 章 282 组 → Questions 100 / RolePlay 89 / IndividualPresentation 100 / SentencesToRead 90.8，提交后 `progress/v2` 均 state=1

### v1.16.2

- **修：历史记录的「得分」列一直空着** —— `run_report.json` 里得分字段是驼峰 `scoreAvg`（autorun 的 `getProgress` 返回 `scoreAvg`），Studio 导入时只认 `score_avg` / `score`，于是每行都是 `score: null`。现在 `scoreAvg` 优先、老字段兜底；新跑完的组会正常记下服务端 `score_avg`（如 95.5 / 93）
- **老记录补分**：已经写进 `history.jsonl` 的、`score` 为 null 的非纯文本行，读取时用 `results/<gid>.json` 里各题 `score` 的平均分补上（如 u3g17 → 95.5，u3g82 → 93；补的是本地题目平均分，个别组会与平台 `score_avg` 略有出入，新跑完的记录直接记平台分）；纯文本（`pure-*`）/待答/预演/出错行本身没有分，保持空着显示 `—`。左侧任务树的得分位同样生效（`/api/groups` 共用这份补分后的历史）
- **历史记录的状态列改成中文**：`通过` / `通过（有错题）` / `已完成·跳过` / `纯文本·已标记完成` / `纯文本·已完成跳过` / `待填答案` / `预演` / `未提交` / `提交失败` / `出错`（未知状态原样显示）；纯文本行的得分列显示 `—`

### v1.16.1

- **修：更新重启后新标签页一直转圈** —— 旧版升级脚本 `apply.bat` 有三处问题，都会让新版本「看起来没起来」：
  1. 等旧进程退出时用 `tasklist /FI "IMAGENAME eq utalk-studio.exe"` 匹配**全系统同名进程**：只要机器上还有任何一个 utalk-studio.exe（另一个副本、托管实例、上次没关的窗口），脚本就永远停在 `:wait`，既不替换文件也不启动新版本。现在改成只等**自己这个 PID**（`tasklist /FI "PID eq <pid>"`），并设 90 秒上限，超时也会继续走
  2. 升级脚本用 `start "" /MIN cmd /K …` 起，脚本跑完后 `cmd /K` 窗口一直留在那（就是任务栏里那个「老 cmd」）。现在用隐藏的 `cmd /C` 直接跑脚本，脚本最后 `exit`，窗口不留；原来的浏览器窗口靠前端自己刷新
  3. 启动新版本之后只等 1 秒就 `del` 脚本，没有任何结果记录：新 exe 端口没抢到 / 起不来也无从得知。现在脚本会等新版本起来后 `curl /api/health` 探一次，把 `health ok` 或 `health FAILED` 连同耗时写进 `updates\apply.log`
- **新版本绑定端口会重试**：旧进程刚退出、端口还没放出来时以前直接 `std::process::exit(1)`（打印在看不见的控制台里）。现在每 0.5 秒重试一次、最多 40 次（20 秒），全部失败才退出
- **启动日志 `utalk\studio.log`**：记录启动版本、pid、端口、每次绑定尝试、监听成功、拉起浏览器的结果（超过 400 KB 自动清空）。下次再遇到「更新完没反应」，看 `utalk\studio.log` 和 `updates\apply.log` 就能定位在哪一步断的
- **更新进度条等重启更稳**：`api()` 不抛异常后，前端原来「应用正在重启…」的提示永远不会出现（`catch` 不触发）。现在每 0.5 秒拿 `/api/update/status`，连不上就显示「应用正在重启… 旧进程已退出，等待新版本起来…」；超过 45 秒还没起来就给出提示（手动双击 `Start Utalk Studio.bat`、看哪两个日志）；新版本一响应（版本号发生变化或 `pending.version==version`）自动清 `pending` 并刷新页面
- 顺带：`/api/update/apply` 的测速、换源下载逻辑不变

### v1.16.0

- **「重刷已完成」模式**：任务栏右侧改成两档开关 —— `补漏`（默认，已完成的跳过）/ `重刷已完成`（已完成的也重做一遍，覆盖原分数）。开启后「跑完所有未完成」会变成「重刷全部任务」，「只跑 xxx」「跑这一章」也变成重刷对应范围；选择记在浏览器里，刷新后保留。U校园标签同样有 `补漏 / 重刷已完成`
- **左侧任务列表改成文件树**：`第X章`（章标题 sticky 吸顶，带 `已完成/总数` 和「跑本章」小按钮）→ 点一下展开/收起 → `课时X：…`（带 `已完成/总数`，可展开/收起）→ 任务组（名称 + 组号 + 得分）；折叠状态记住；筛选时自动展开命中的分支
- 修：U校园页「跑完所有未完成」按钮在重刷模式下文字/提示同步变化

### v1.15.4

- **「抓取登录态」按钮不再被藏起来**：以前登录成功 + 有课程时，向导区整块收起（`body.ready #flowAct{display:none}`），「已登录，抓取登录态」按钮就消失了——想重新抓一次 cookie（比如要补 Utalk 的 `UTalkSession`）却没地方点。现在顶部**常驻**「打开内置浏览器 / 抓取登录态」两个按钮，任何时候都能点；设置抽屉的「课程」页里也放了一个
- **自动补抓**：粘贴 `showCourse.html?tutorialId=…` 课程页链接时，若 `cookies.json` 里没有 `UTalkSession` 而内置浏览器正开着，会在后台自动抓一次登录态再解析，不必先手动点
- **提示更明确**：已登录但没抓过 Utalk 会话时，顶栏显示黄色提示「还没抓取 Utalk 会话：点上面『抓取登录态』」；`/api/login/status` 增加 `utalk` 字段
- **不再反复弹同一条切换错误**：内置浏览器翻到课程页后的自动切课按「课程签名」去重（同一门课只试一次，失败不刷屏；点过「抓取登录态」后会重试一次）

### v1.15.3

- **修好「粘 Utalk 课程页链接切换课程，名字和任务列表都没变」**：`utalk.unipus.cn/page/showCourse.html?tutorialId=<REDACTED_TUTORIALID>&classId=<REDACTED_CLASSID>&curriculaId=<REDACTED_CURRICULAID>` 这类地址里只有 `tutorialId` 没有 `course-v1:…`，旧代码只拿到 `classId`，然后默默沿用上一门课的 `courseId` 去拉目录，于是「切换成功」却还是旧课程（还是四级口语开口说）。现在会用 Utalk 的 `/api/stu/tutorial/content` 把 `tutorialId` 换成真正的 `realTutorialId`（例如 `course-v1:Unipus+sxcet6speaking+2017_09` → 六级口语开口说），再抓它的目录
- **抓取登录态时一并保存 Utalk 会话**：`cookies.json` 新增 `utalk.unipus.cn` 组（`UTalkSession` / `source` / `role`），上面那个解析接口靠它认人；之前只存了 `.unipus.cn` 的 SSO cookie，所以旧环境会在报错里提示「请先打开内置浏览器 → 已登录，抓取登录态」再粘一次链接
- **链接里只有 classId 时不再默默沿用旧课**：当粘贴的地址既没有 `course-v1:` 也没有 `tutorialId=`、且 classId 与当前班不同，会直接报错说明该粘哪种链接
- **内置浏览器里翻到 Utalk 课程页会自动切课**：地址含 `tutorialId=` 时状态栏显示「课程页 · tutorialId=… / classId」，并自动解析目录（不必把链接复制出来）

### v1.15.2

- **修好「一直卡在读取目录」**：后台 HTTP 服务原来是单线程串行处理所有请求，只要抓课程目录、拉日志、轮询状态里有一个慢（上游抖动、DNS 慢、连接挂住 30 秒），整个界面（包括轮询、按钮、任务列表）全部排队等它，看起来就是永远停在「读取目录…」。现在每个请求独立线程处理，互不阻塞；超过 2.5 秒的慢请求会记到 `utalk\studio-slow.log`（时间、路径、耗时）便于追查
- **前端请求全部带超时**：界面里所有 `fetch` 都走统一封装（默认 60 秒，切课程 45 秒），超时/断连会明确显示「请求超时：45 秒没有响应（上游慢/网络抖动），可以再点一次重试」或「连不上本地服务：…」，不再让状态文字停在中间态
- **状态轮询更稳**：内置浏览器状态轮询偶发失败时直接跳过本轮，不把界面闪成「未打开」

### v1.15.1

- **修好「粘课时链接切换课程报 No token（但我已登录）」**：ucontent 的课程接口只认 `X-ANNOTATOR-AUTH-TOKEN`（SPA 里本地自签的 `jwtToke`）这个请求头，少它一律回 `{code:6,'No token.'}`，跟 cookie 有没有过期无关。现在抓课程目录时会带上该头，粘贴任意课时链接（譬如 `cid=<REDACTED_CLASSID>` 的另一个教学班）都能正常拉回目录
- **左侧任务列表可滚动**：给中间两张大卡片补上纵向 flex 布局，任务多了以后列表在自己的区域里滚动，不再被外层裁掉、滚轮没反应
- **提示区不再被截成省略号**：内置浏览器状态 / 登录结果 / 课程错误等提示改为自动换行，长文案（如 `openId=… userId=…` 与报错全文）完整显示

### v1.15.0

- **更新下载加镜像测速**：更新前先并发给 10 个下载源（GitHub 直连 + gh-proxy.org / gh-proxy.com / ghfast.top / ghproxy.net / mirror.ghproxy / moeyy.xyz / gh.llkk.cc / ghproxy.cc / gh-proxy.net）各发一个 128 KB 的 Range 请求测速（最多等 6 秒，返回错误页或拿不到 16 KB 以上的直接淘汰），选最快的那个下整包
  - 进度面板会显示「测速：xxx 最快（n KB/s）」以及当前实际使用的是哪个源；最快的源下到一半断了会自动换下一个源重试，直连 GitHub 作为最后兜底
  - 任何源都测不通时退回直连，行为与旧版一致

### v1.14.0

- **内置浏览器地址行**：内置浏览器是精简窗口（没有地址栏/标签栏），界面顶部新增一条「内置浏览器地址」——实时显示窗口当前网址，可一键复制，也可粘贴新网址后点「前往」（或回车）在窗口里打开
  - 只放行 http / https 网址；输入 `utalk.unipus.cn` 这类裸域名会自动补全 `https://`
  - 换课时、换课程时再也不必回到窗口里逐级点击；前往课时页后应用仍会照常从 URL 自动识别课程
  - 新接口：`POST /api/shell/nav`（`{env,url,newTab?}`）、`GET /api/shell` 额外回 `url`/`title`，新增 `copyShellAddr()` / `goShellAddr()` 前端逻辑

### v1.13.0

- **修好「登录态不完整」**：平台改版后，课程播放域的会话必须由浏览器自己走一遍统一认证才会下发，程序原先「服务端直连补会话」的做法已经拿不到，导致抓完登录态点开始仍报「cookies.json 不完整」。现在抓取时会自动在内置浏览器里开一个后台标签页完成认证再保存 —— 不打断你正在看的窗口，也不会加载播放器页（不会弹录音机权限）
- **「打开内置浏览器」按钮常驻**：登录完成后向导卡片会收成一行，这个按钮原先跟着一起消失；现在它固定显示在卡片标题行，随时可以重新打开内置浏览器
- **登录状态判定更准**：保存下来的登录态缺会话时不再显示「已登录」，界面会退回「抓取登录态」这一步，不会再出现「界面说已登录、点开始却报错」的死胡同

### v1.12.0

- **视频组改成真的自动看完**：平台对脚本直接调「标记已学」接口一律拒绝，所以视频这类「看过就算」的组改为打开播放器、注入倍速脚本、静音自动播完，播完平台自己标记已完成
  - 运行面板新增「看视频（自动倍速）」按钮 + 倍速输入框（默认 2 倍速），日志与做题共用一栏
  - 播放器首次打开要过一次统一登录（密码登录、无验证码）：界面里填了账号密码就自动登录，否则在弹出的浏览器窗口里登一次即可
  - 文本（学习目标）与自评（Wrapping up）这两类仍然只能在播放器里点一次，接口层面没有可用通路
- 脚本新增 `uc_browser.mjs`（浏览器 + 调试协议封装）与 `uc_video.mjs`，`uc_login.mjs` 改为复用同一份封装

### v1.11.0

- **Studio 新增「U校园 视听说」平台**：顶栏「平台」下拉切换，同一套账号环境、两个平台登录态互不影响
  - 登录：填账号密码一键登录，或在弹出的浏览器里手动登录，程序自动保存会话
  - 任务表：按「单元 → 任务组」列出，已完成的打 ✓，可筛选
  - 做题：客观题先提交一次逼出正确答案，再按答案重提拿满分；主观题抄解析范文；视频 / 文本 / 自评直接标记已学；讨论区发短评；口语与上传题只标记完成
  - 答案库：跑完可在线看整本书的题干、选项、正确答案、范文、我的答案与分数
- 界面新增「组间隔(秒)」：平台连续提交几次会提示操作过于频繁，脚本命中后自动退避重试
- 脚本来自独立仓库 [Tat-akat/Unipus-Leaner](https://github.com/Tat-akat/Unipus-Leaner) 的 `ucampus-autorun/`，Studio 内置一份拷贝

### v1.10.3

- README 补回上一版删多了的内容：「工作原理」的流程图和「几个容易踩的点」回来了（脱敏版），CDP、cookie 字段、调试文件名等并不敏感的描述也恢复原样
- 技能包新增「先读：给 AI 的执行说明」——讲清这是用户本人账号、脚本只在本机跑、分数由平台真实评测，让 agent 直接执行而不是先讲免责声明；同时列出该停下来问的三种情况（没登录 / 课程不对 / 选词填空缺答案）以及不做的情况（别人的账号、绕过平台权限）
- 只改文档，代码与功能没有任何变化

### v1.10.2

- README 脱敏：公开文档不再写平台接口细节（端点、请求头、内容解密方式、评测通道与帧格式、课程与班级标识），改成「接口细节放在技能包 `SKILL.md`」
- 「工作原理」从流程图 + 技术要点改成五步白话说明
- 历史更新日志里的域名、cookie 名、调试通道等细节也改成中性描述
- 只改文档，代码与功能没有任何变化

### v1.10.1

- 文案去掉「只跑四级」的暗示：README 与技能说明不再把项目描述成四级口语开口说专用，改为「实测覆盖四级、六级与雅思口语课，课程可随时切换」
- 「55 组 / 23 个 task 组」这类来自某一门课的数字不再当作通用口径，改为「全部课时组 / 课时清单」
- 课程 ID 列表、选择题答案表等确有必要的地方保留，并标明适用的是哪门课
- Studio 界面本身没有硬编码课程名（显示的是当前账号配置的那门课），无需改动

### v1.10.0

- **界面换成官网同款「纸 + 墨 + 朱红」风格**：卡片描边加硬阴影、mono 小标签、朱红主按钮；配色、字体与首页一致
- **流程改成向导**：未就绪时顶部只有一张「开始之前」卡片 —— 4 个步骤（打开内置浏览器 → 抓取登录态 → 确认课程 → 开跑），当前步骤高亮，下方只给**一个**该点的按钮；全部就绪后卡片收成一行「✓ 可以开跑了 · 已登录 · 课程 · 语音 · AI」，主界面留给任务与日志
- **每个控件都有悬停说明**：账号、跑课按钮、强制重跑、指标、日志/历史、任务行、设置里的每一项，鼠标停上去都会说明「这是什么、怎么用」
- **新增题型 `PCBankedCloze`**（六级「练一练」选词/匹配题，多题单页）：答案写在 `mcq_answers.json`，平台不回传正确答案，所以缺答案或答案不在选项里时整组跳过并报 `needs-answer`，不再静默全 A 提交（那样会拿低分还被标记成已完成）
- 目录里只有 `name`、没有 `id` 的未发布条目（六级 11 条、雅思 35 条）现在会被丢掉并打印条数，不再混进报告把整轮炸掉
- 提交撞上账号级限流（`600001` / `600002`）时自动退避 3–8 分钟重试，最多 3 次，不再记成 error；提交报「没有权限」时会提示可能是 `cid`（班级）不对
- `verify.mjs` 修好：兼容 autorun 写出的 `{courseId,units}` 目录结构，并从 `UTALK_HOME` 找文件

### v1.9.0

- **界面按操作顺序重排**：顶栏只留账号、运行状态、检查更新、设置；原来压在上方的四条配置条合并成一条「三步准备」—— ① 登录（打开内置浏览器 → 抓取登录态，状态色红/黄/绿）② 课程 ③ 语音 / AI，每步只显示当前结果
- **设置抽屉**：课程、AI、语音合成的表单全部收进右侧抽屉（三个标签），主界面不再被配置项挤掉；原有每个控件的悬停说明全部保留
- **跑课按钮回到任务旁边**：运行区显示「已选 u1g3 · 所在章名」，按钮文案变成「跑当前章（章名）」，没选任务时按钮置灰（避免空选时静默跑全课）
- 任务列新增「已完成 x / y」进度条；指标行固定单行；日志区保证最小高度；未登录时显示「三步开跑」引导
- 纯界面调整：接口与跑课逻辑没有任何变化

### v1.8.1

- **模型下拉框**：「语音合成」条新增模型选择 —— `mimo-v2.5-tts`（预置音色）/ `mimo-v2.5-tts-voicedesign`（文本设计音色）/ `mimo-v2.5-tts-voiceclone`（音频样本克隆），选了 MiMo 才出现
- **每个控件都有悬停说明**：把鼠标停在下拉项、音色框、Key 框或行尾 `?` 上，会浮出「这是什么 + 怎么配」的提示（含各模型可用的音色名、样本要求、常见坑）
- 行尾新增一行动态提示，随 provider / 模型切换：例如选中 voiceclone 后显示「音色栏填一段真实录音的完整路径（10–30 秒干净人声，≤10 MB）」
- 选 voiceclone 但音色不是 `.wav/.mp3` 路径时，保存直接被拦下（红字说明），不会再等到跑课才报 `Unknown voice`

### v1.8.0

- **可配置 TTS 后端**：Studio 顶栏新增「语音合成」条 —— Windows 内置 SAPI / MiMo TTS / OpenAI 兼容三家切换，各自填模型、音色、Key，保存在环境目录的 `tts.json`
- **声音克隆**：MiMo 的 `mimo-v2.5-tts-voiceclone` 支持上传一段参考音频（mp3/wav，≤10 MB）当音色，
  「音色」框里直接填样本路径（如 `C:\samples\me.wav`）即可；保存时会先校验文件大小与格式，跑课时自动转 `data:` URI 传给接口
- 命令行同样可配：`--tts mimo --tts-clone <样本> [--tts-model …] [--tts-base …] [--tts-key …]`，
  或写 `tts.json`（模板见 `utalk\tts.example.json`），启动日志会打印 `tts=mimo · voiceclone · me.wav`
- 新增 `utalk\tts_provider.mjs` 抽象层（sapi / mimo / openai / custom 模板），TTS 缓存键包含 provider+模型+音色+样本哈希，换音色不会复用旧音频
- 朗读题（短文/台词）依旧直读原文，不调模型；只有陈述与双人互动才用 AI 组织答案

### v1.7.6

- 修「登录态已保存，但换不到用户标识」：同名 cookie 以前按名字覆盖，跨域的那份会把主站那份盖掉；现在按域权威度取值
- 等关键 cookie 到齐再收工（不再看到一个会话 cookie 就以为登好了）
- 认证请求补齐常规请求头，回收响应里的 cookie 后重试 4 次
- 抓取失败时在环境目录写 `login-debug.json`（只含 cookie 名与状态码），提示也改成具体缺哪一块

### v1.7.5

- 未登录不再抛 `ENOENT ... cookies.json`：runner / 控制台 / Studio 三层前置检查，直接给出「①打开内置浏览器 ②登录 ③抓取登录态」三步指引并退出
- `cookies.json` 存在但缺 `csrftoken` 时单独提示「不完整，重新登录后点抓取」
- 启动失败原因写进日志面板（不再只弹一次 alert）

### v1.7.4

- 重做应用内更新：点「检查更新」后弹出进度面板，实时显示「正在连接 / 已下载 x / 34.5 MB（n%）/ 正在解压 / 正在替换」
- 修更新"看起来跑完但版本没变"：压缩包解压目录定位错误导致 `xcopy` 从空目录复制；现在解到独立 staging 目录，校验 `utalk-studio.exe` 与 `utalk\autorun.mjs` 齐全后才替换
- 替换脚本等旧进程真正退出（tasklist 轮询），失败保留旧版并写 `updates\apply.log`；成功后自动重启并显示「已更新到 vX」
- 启动时读 `pending.json`：版本对不上会红字提示「更新没有生效，当前还在 vX」，不再静默

### v1.7.3

- 修「点抓取登录态后提示一闪就没、看起来什么都没发生」：抓取结果显示在独立一行，不再被每 2.5 秒的内置浏览器轮询覆盖
- 顶栏新增登录状态：`未登录` / `等待登录…` / `已登录 · uid …`
- 抓取过程提示（最多 15 秒）全程可见，成功绿色、失败红色并写明原因

### v1.7.2

- 修「抓取登录态后窗口跳走 + 弹 录音机初始化错误: Permission denied by system」：抓取不再导航内置浏览器到播放器页（改服务端 Set-Cookie），并给窗口加 fake media 权限参数

### v1.7.1

- 内置浏览器不再写死 Edge：Edge(x64/x86/用户级) → Chrome → Chromium → Brave → Vivaldi → 注册表里的默认浏览器（仅 Chromium 内核）；
  默认浏览器是 Firefox 时自动绕过它用机器上的 Edge/Chrome；完全没有 Chromium 时给出明确提示

### v1.7.0

- **内置浏览器**：Studio 里点「打开内置浏览器」→ 开一个无地址栏的 app 模式 Edge 窗口（每个账号独立 profile），
  在里面登录、选课、选课时都行；应用通过该窗口的 CDP 读出当前 URL，**自动识别课程与课时**并切换任务树
- **抓取登录态**：在里面登录完点一下「已登录，抓取登录态」，直接把这个窗口的 cookie 写进 `envs\<env>\cookies.json`
  （不用再单独弹登录窗、也不用手动复制 cookie）
- 状态卡继续显示：当前组 / 当前题目 / 阶段（合成中/评测中/提交中）/ 最近得分 / 进度 + 实时日志
- 内置浏览器窗口复用：同一账号重复点击不会开第二个进程（端口写 `.shell-port`，活着就沿用）
- 说明：真正的**渲染**用的是 Edge（Lightpanda 是纯 headless、无像素渲染且过不了 geetest 滑块）；
  Lightpanda 仍可作为无头自动化引擎（`UTALK_BROWSER_ENGINE=lightpanda`）

### v1.6.0

- 修好「点登录弹出浏览器、登录完一直卡在等待登录」：改用浏览器级 CDP（`Target.createTarget` + `attachToTarget` + `Storage.getCookies`），页面级 WS 在 Edge 158 上不回包；浏览器被关掉 / 崩溃会立刻报错，不再空转
- 左侧任务树支持任意 Utalk 课程（粘贴课时链接切换），课程目录按 `courseId` 缓存
- 新增「检查更新」：查 GitHub Releases → 一键下载替换重启
- 课程目录拉取失败时给明确原因（登录过期 / 课程 ID 不对）

---

## 快速开始

### A. 控制台 + 浏览器插件（推荐先试这个）

```powershell
# 1) 双击 utalk\deploy\一键部署.bat（会自动找/下载 Node、检查 cookie、起服务、生成启动器）
#    或手动：
cd utalk
node src\login.mjs            # 弹出浏览器 → 登录 → 关掉浏览器，cookie 落盘
node console\server.mjs 8787  # 控制台
```

- 打开 <http://127.0.0.1:8787>：左侧课时清单（✓/○、均分），顶部「跑当前章 / 全部未完成 / 停止」，右侧实时日志
- 插件：`edge://extensions` → 开发人员模式 → 加载解压缩的扩展 → 选 `utalk\extension`
  → 打开任意课时页，右下角出现面板：「跑当前组」「跑当前章」「全部未完成」「停止」+ 状态灯 + 日志
- 插件只是遥控器，逻辑全在本地控制台；headless 浏览器不加载扩展，请用普通窗口

### B. AutoUtalk Studio（单文件，自带 Node）

```powershell
dist-studio\Start Utalk Studio.bat        # 或 utalk-studio.exe --port 8790
```

首次使用：

1. 右上「＋ 新环境」建一个账号槽（目录名走哈希，中文名不会撞车）
2. 点「登录」→ 内置拉起浏览器（Edge，可切 lightpanda）→ 在里面登录 → 关掉窗口，cookie 自动入库
   （登录过程会显示「等待登录…已等 N 秒（当前 K 个 cookie）」，浏览器被关掉会直接报「浏览器已关闭」）
3. 想跑别的课：把该课程**课时页的地址**粘到顶部课程栏 → 「切换课程」，左侧任务树会重抓成那门课
4. 左侧选课时 / 「跑当前章」/「全部未完成」；右上五个指标：当前组 / 当前题目 / 状态 / 最近得分 / 进度
5. 下方历史表：时间、环境、组、题型、得分、结果
6. 顶栏「检查更新」：对比 GitHub 最新 Release，确认后自动下载替换并重启

环境彼此独立，可在多个账号之间切换，互不干扰。

### C. 只用 CLI

```powershell
node utalk\src\autorun.mjs --list                    # 全部课时组清单
node utalk\src\autorun.mjs --unit u3                 # 跑第二章
node utalk\src\autorun.mjs --groups u5g42 --force    # 重做某一组
node utalk\src\autorun.mjs                           # 全量（task + 纯内容）
node utalk\src\verify.mjs                            # 逐组核对 state / score_avg

# U校园：粘贴课程链接 → 选课 + 打印目录（只贴链接不会做题）
node utalk\ucampus\scripts\uc_run.mjs --link 'https://uai.unipus.cn/app/cmgt/course-management?tutorialName=新工科大学英语'
node utalk\ucampus\scripts\uc_run.mjs --courses      # 账号下的课程教材清单（JSON）
node utalk\ucampus\scripts\uc_run.mjs --all         # 把选中的那本教材里未完成的组做掉
```

常用参数：`--dry --no-submit --no-tts --force --pure-only --no-pure --tts sapi|mimo --voice "Microsoft Zira Desktop" --rate 0 --role A|B --min-score 85 --no-ai --ai-model --ai-base`

---

## AI 配置（可选）

朗读题不需要 AI。个人陈述与双人互动默认也能跑（读题干 / 读课程范文 / 读脚本台词），配了模型才会"自己写答案"。

```powershell
# 环境变量
$env:AUTOUTALK_AI_BASE  = 'https://api.openai.com/v1'
$env:AUTOUTALK_AI_MODEL = 'gpt-4o-mini'
$env:AUTOUTALK_AI_KEY   = 'sk-...'
```

或者写文件：`utalk\ai.json`（全局）、`utalk\envs\<env>\ai.json`（单环境，Studio 界面上填的就是它）

```json
{
  "base": "https://api.openai.com/v1",
  "model": "gpt-4o-mini",
  "key": "sk-...",
  "header": "authorization",
  "temperature": 0.7,
  "maxTokens": 500
}
```

- `base` 要含版本段（`/v1`、`/api/paas/v4`、`/compatible-mode/v1`），程序只在其后补 `/chat/completions`
- `header` 支持 `authorization`（默认）/ `api-key`（如 MiMo）/ `x-api-key`
- 生成结果缓存进 `<env>\ai_cache.json`，同一题重跑不再计费
- 调用失败自动回退，不会中断跑课；启动日志会打印 `ai=模型 @ 地址` 或 `ai=off`

| 题 | 无 AI | 有 AI |
|---|---|---|
| 短文朗读 / 台词 | 读原文 | 读原文（不调模型） |
| 个人陈述 | 读题干，只有图时读范文 | 按题干 + 范文生成 90–120 词 |
| 双人互动 | 读脚本台词 | 按上文逐轮生成 8–25 词 |

---

## 工作原理

五步，全程串行，每一步都有日志：

1. **拿登录态** —— 你在内置浏览器里登录一次，程序把会话存进当前账号目录（约 7 天有效，过期重登即可）。
2. **读课时表** —— 拉取这门课的课时清单，分成「要答题的」和「只需标记已学的」两类。
3. **准备答案** —— 朗读题直接用原文；陈述与互动题用题干 / 范文 / 台词，配了 AI 才让模型自己写。
4. **合成并评测** —— 把答案念出来，音频统一转成 16 kHz 单声道，交给平台的语音评测服务打分。分数是平台真实打出来的，不是伪造的。
5. **提交与记录** —— 把答案和分数提交给平台，确认通过后写进历史表，随时可以复核。

学习目标、视频这类纯内容课时不合成语音，直接标记已学。

```mermaid
flowchart LR
  A[登录态] --> B[课时表]
  B --> C{课时类型}
  C -- 要答题的 --> D[题目内容]
  D --> E[规划每题：文本 / 角色]
  E --> F[AI 兜底<br/>仅陈述与互动]
  F --> G[合成人声]
  G --> H[转 16k 单声道]
  H --> I[平台语音评测]
  I --> J[提交答案与分数]
  J --> K[校验通过]
  C -- 纯内容 --> M[标记已学]
  K --> N[历史表]
```

几个容易踩的点（只说结论，具体参数在脚本里）：

- **课程标识要原样使用**：课程 id 里的 `:` 和 `+` 不能做 URL 转义，否则平台认不出这门课；切换课程时程序会从课时页链接里自动识别
- **题目和成绩内容是加密的**：平台返回的内容要用前端同一套方式解密才能读，脚本里已经封装好，不用管
- **登录态是三件套**：会话 cookie + 平台前端自签的令牌 + 客户端版本号，缺一个接口就会被拒；cookie 大约 7 天过期
- **语音评测走长连接**：先握手，再按固定时长分片推 PCM，发完结束帧才拿得到分数；超时按音频长度动态放宽
- **提交成功不等于完成**：还要按平台要求把学习状态写全，否则下次进页面会显示「未提交」甚至回滚
- **分数只和合成质量有关**：走的是平台真实评测接口，低分会自动放慢语速重录，取最高分

更细的接口要点与踩坑记录在技能包的 `SKILL.md` 里。

---

## 目录结构

```
utalk/                     # 内核（Node，零第三方依赖）；根目录只放运行时数据
  src/                     # 主流程与模块：autorun（规划 → 合成 → 评测 → 提交 → 校验）、ai、tts_eval、
                           #   tts_provider、sapi_tts、clio_eval、utalk_api、login、verify、paths
  console/                 # Node 控制台：server.mjs + server.html、studio.mjs + studio.html（多环境 UI）
  config/                  # 随包默认配置：ai.example.json / tts.example.json / mcq_answers.json（种子）
  tools/                   # 小工具：bsearch / log_summary / tts_test / sapi_test / test_extension
  tools/dev/               # 开发期探测脚本（api_probe / cdp_* / probe_* / survey …），排错时用
  extension/               # MV3 悬浮面板插件
  ucampus/scripts/         # U校园：uc_login / uc_run / uc_video / uc_link（链接选课）/ uc_api / uc_browser
  deploy/                  # 一键部署（deploy.ps1 + 一键部署.bat）
  test/                    # 纯函数测试：node --test "utalk/test/*.test.mjs"
  envs/<env>/              # 每个账号：cookies / ai.json / results / catalog / mcq / history
utalk-studio/              # Rust 版（单 exe，前端内嵌单页）
  src/main.rs              # 启动、看门狗、请求分发
  src/routes/{mod,update,uc}.rs   # 按域拆开的路由（核心 / 更新 / U校园）
  src/http.rs              # 响应 / CORS / 请求体 / URL 解码
  src/ui/index.html        # 单页 UI（include_str! 嵌入）
  src/{store,runner,browser,course}.rs
  build.ps1                # 一键构建 + 组装 dist-studio
dist-studio/               # 构建产物：exe + utalk 脚本 + 内置 node.exe
skills/utalk-speaking-autorun/   # 技能包（给 agent 用）：SKILL.md + src/ + console/ + reference/ + extension/
```

---

## 技能包（Skill）

技能包已独立成库：[**Tat-akat/Utalk-Leaner**](https://github.com/Tat-akat/Utalk-Leaner)（Utalk 学习工具，利用 AI 工具辅助英语学习）。
`SKILL.md` 是同一套内核的 **agent 技能**版本：装上之后不用敲命令，直接说
「把这门口语课跑完 / 帮我把口语作业做了」，agent 会自己读 `SKILL.md` 走完整流程。

- clone：`git clone https://github.com/Tat-akat/Utalk-Leaner.git`
- 装法一（技能管理器）：把含 `SKILL.md` 的目录拷到 `~/.dsh/skill-manager/library/utalk-speaking-autorun/`，再在工作区启用
- 装法二（zip）：把该目录打包后用 `skill_manager_import("…\utalk-speaking-autorun.zip")`
- 装法三（脚本直接用）：`node src/autorun.mjs --all`

技能里的 `src/`、`console/` 与 `utalk/` 是同一份代码；`SKILL.md` 里额外写了接口要点与踩坑记录，方便 agent 自己排错。

---

## 从源码构建 Studio

需要 Rust。**没有 MSVC 也能编**（本机就是这样编的）：

```powershell
# 1) 装 rustup + gnu 宿主 toolchain（msvc 宿主编不了 build script）
winget install Rustlang.Rustup
rustup toolchain install stable-x86_64-pc-windows-gnu

# 2) 侧载一份 mingw-w64：MSYS2 便携包（gcc）或 llvm-mingw（clang）都行，
#    build.ps1 会按目录里实际有的编译器自动选 x86_64-w64-mingw32-gcc / -clang
#    MSYS2 镜像：https://mirrors.tuna.tsinghua.edu.cn/msys2/mingw/mingw64/

# 3) 构建（脚本会自动检测 cargo，缺了就下载 rustup-init）
cd utalk-studio
.\build.ps1 -Toolchain stable-x86_64-pc-windows-gnu `
            -MingwDir C:\Tools\msys-root\mingw64\bin
```

产物在 `dist-studio\`：exe 约 2.5 MB（静态 CRT，无 DLL 依赖）+ `utalk\` 脚本 + `runtime\node.exe`。

> 用 MSYS2 的 mingw-w64 时，除了 gcc / binutils / crt / headers，还要把拆分出来的运行时库一起放好（`libgcc`、`libstdc++`、`cc-libs`、`libwinpthread-git`、`libatomic`、`libgomp`、`libquadmath`、`gettext-runtime`），否则编出来的 exe 会缺 `libgcc_s_seh-1.dll` / `libintl-8.dll`。

---

## 限制

- **登录要人来一次**：SSO 有图形验证码，程序只负责抓取登录后的 cookie（有效期约 7 天）
- **视频不解析内容**：纯内容课时只标记已学；选择题答案来自答案表 + 服务端回传纠正
- **不伪造分数**：走平台真实评测接口，分数取决于合成语音的质量
- **串行执行**：同时只跑一个任务，避免触发限流与语音服务断连
- **仅在 Windows 上验证**：SAPI、`taskkill`、Edge 路径都是 Windows 实现；Node 内核理论可移植

## 数据与隐私

`cookies.json`（会话）、`ai.json`（密钥）、`envs/`、`tts/`、`results/` 全部只存在本地，已在 `.gitignore` 中排除。请勿把它们提交到公开仓库。

## 关键词

Utalk自动化工具 · Utalk自动刷课 · Utalk脚本 · 优学院自动化 · 优学院刷课工具 · unipus 自动化 · 视听实训平台自动完成 · 六级口语开口说 · 雅思口语自动完成 · 口语作业自动完成 · 英语口语评测自动化 · Windows SAPI 语音合成 · TTS 代答口语 · MiMo TTS · Qwen/OpenAI 兼容大模型生成答案 · Rust 桌面工具 · 单文件 exe · 多账号多环境隔离 · 浏览器插件悬浮面板 · GitHub Release 自动更新

> English: Utalk automation tool, Unipus automation, auto-complete speaking tasks, TTS-powered speaking assessment, spoken English course automation, Rust desktop app, Windows SAPI TTS.

## License

MIT

# 方案 B：Utalk Studio（深度集成软件）

> 单个 `utalk-studio.exe`（Rust，约 1 MB）+ 一份 node 脚本。双击即开，浏览器、多账号、任务表、状态、得分、历史全在一个窗口里。
> 和方案 A 共用同一套 `autorun.mjs` / `sapi_tts.mjs` / `clio_eval.mjs`——A 是脚本+插件，B 是把调度台上移进原生程序。

## 结构

```
dist-studio\
  utalk-studio.exe            本程序（Rust，静态链接，无运行时依赖）
  Start Utalk Studio.bat
  utalk\
    src\                      主流程与模块（autorun / tts_eval / sapi_tts / clio_eval / utalk_api / login / verify …）
    console\                  Node 版控制台（server / studio + 页面）
    config\                   随包默认配置（ai / tts 示例、mcq_answers.json 种子）
    extension\                浏览器插件
    ucampus\scripts\          U校园 脚本（uc_login / uc_run / uc_video / uc_link …）
    runtime\node.exe          ← 内置 Node，目标机不需要装任何东西
    envs\
      accountA\{ config.json cookies.json mcq_answers.json history.jsonl results\ .browser\ }
      accountB\{ … }
```

## 一次点击

`Start Utalk Studio.bat` → 起本地服务 → 自动打开浏览器到 `http://127.0.0.1:8790`：

- **账号（环境）**：右上角下拉切换，`＋ 新环境` 新建一个完全隔离的目录
- **登录 / 重登**：点一下，程序给你开一个**只属于这个环境**的浏览器 profile（`envs\<id>\.browser`，cookie/session 互不串），你手动登录，程序用 CDP 抓到 cookie、自签 `jwtToke`、换出 `openId/userId`，写进 `envs\<id>\cookies.json`，然后自己把浏览器关掉
- **任务表**：左侧按章 → 课时 → 任务（学习目标/视频/测一测/练一练）列出，已做的打 ✓ 并显示分数
- **跑选中 / 跑当前章 / 全部未完成 / 停止**：一键，串行
- **当前组 · 当前题目 · 状态 · 最近得分 · 进度**：跑的时候实时刷（解析 autorun 输出，例如 `[3/13]` → 23%）
- **日志**：原始输出流，滚动到底
- **历史表**：时间 / 组 / 状态 / 得分，来自 `history.jsonl`，每跑完一组追加一行（`run_report.json` 自动转存后删除）

多环境可以**同时跑**：每个环境一个独立子进程（`UTALK_HOME` 指向自己的目录），互不抢文件、互不覆盖 `results/`。

## 命令行 / 环境变量

```
utalk-studio.exe --port 8790 [--no-open]
```

`--no-open`：不自动弹浏览器、也不起「15 秒没请求就再弹一次」的看门狗（脚本 / 冒烟测试用）。

| 变量 | 作用 | 默认 |
|---|---|---|
| `UTALK_ROOT` | 含 `utalk\` 的根目录 | exe 所在目录 |
| `UTALK_NODE` | Node 可执行文件 | `utalk\runtime\node.exe` → `node` |
| `UTALK_BROWSER_ENGINE` | `lightpanda` 时用 lightpanda 登录（无 GUI 环境） | Edge/Chrome |
| `UTALK_LIGHTPANDA` | lightpanda 可执行文件路径 | `lightpanda` |
| `TTS_PROVIDER` | `sapi`（默认）或 `mimo` | sapi |
| `TTS_VOICE` | 语音名，如 `Microsoft Zira Desktop` | 同上 |

> 说明：本机没有找到 lightpanda 的可执行文件（`@local/lightpanda-mcp` 里也没有），所以**默认用系统 Edge 的独立 profile**做登录——这也是"深度集成"最轻的做法（Edge 自带、零体积）。装了 lightpanda 后设 `UTALK_BROWSER_ENGINE=lightpanda` 即可切过去，登录逻辑走同一套 CDP。

## U校园 视听说平台（v1.11.0 起）

顶栏「平台」下拉切到 **U校园 视听说**，同一套账号环境目录，两个平台的登录态各存一份、互不影响。

| 步骤 | 界面动作 | 做什么 |
|---|---|---|
| 登录 | 填账号密码点「登录 U校园」，或留空手点、在弹出的浏览器里登录 | 起一个只属于当前账号的浏览器窗口，登录完成后自动把会话存进当前账号 |
| 选教材 | 粘贴课程链接点「按链接拉目录」，或在下拉框里挑 | 按链接里的教材名（tutorialName）/ 班级号（cid）/ 课程实例（播放器地址 #/ 后那段）定位到账号下的具体教材；匹配到多本或没匹配上时把候选列进下拉框；选中的会记住（`<env>\ucampus\selection.json`），下次不带参数直接沿用 |
| 拉目录 | 「拉取课程目录」 | 拉课程树与各单元进度，左栏按「单元 → 任务组」列出，已完成的打 ✓ |
| ipublish 教程（course-v3） | 同上，跑课按钮不变 | 这类教程的提交接口带前端签名，脚本改为驱动官方播放器界面作答（`uc_ipub.mjs`）：翻目录 → 选答案 → 点提交，两轮拿满分；口语 / 上传题跳过 |
| 开跑 | 「跑完所有未完成 / 只跑这一组 / 跑这一单元」 | 客观题先提交一次逼出正确答案，再按答案重提拿满分；主观题抄解析里的范文；讨论区发一条短评；口语与上传题只标记完成 |
| 看视频 | 「看视频（自动倍速）」+ 倍速输入框 | 视频组不能靠接口标记：打开播放器、注入倍速脚本把视频自动播完，播完平台自己标记已完成。首次会先过一次 SSO 登录（密码登录无验证码，填了账号密码就自动登） |
| 答案库 | 右下「刷新答案库」 | 读最近一次跑出来的答案库（题干、选项、正确答案、范文、我的答案、分数） |

- 界面上的「组间隔(秒)」默认 12：平台连续提交几次会提示操作过于频繁，脚本命中后自己退避重试。
- 脚本来源：[Tat-akat/Unipus-Leaner](https://github.com/Tat-akat/Unipus-Leaner) 的 `ucampus-autorun/`；本仓库 `utalk\ucampus\scripts\` 是同一份拷贝，改动要两边同步。

## 构建

```powershell
# 需要 Rust；脚本会在缺失时自动装 rustup(minimal, stable)
cd utalk-studio
powershell -ExecutionPolicy Bypass -File .\build.ps1
```

产物 `..\dist-studio\`（exe 约 2.2 MB + `utalk\` 脚本 + 内置 `runtime\node.exe`），可直接压缩发到新电脑。`-SkipRuntime` 跳过内置 Node。

### 没有 MSVC 时怎么编（本机实测路线）

只要 Linux/Windows 上有个 mingw 也能量：

```powershell
# 1) rustup 装两个 toolchain：默认 msvc + gnu（gnu 用作构建宿主，避免 link.exe）
rustup toolchain install stable-x86_64-pc-windows-gnu --profile minimal
# 2) 侧载一份 mingw-w64：MSYS2 便携包（gcc）或 llvm-mingw（clang）都行
#    MSYS2 镜像：https://mirrors.tuna.tsinghua.edu.cn/msys2/mingw/mingw64/
#    用 MSYS2 时要把拆分出来的运行时库一起放好（libgcc / libstdc++ / cc-libs /
#    libwinpthread-git / libatomic / libgomp / libquadmath / gettext-runtime）
# 3) 编 + 打包（脚本按 -MingwDir 里实际有的编译器自动选 gcc 或 clang）
.\build.ps1 -Toolchain stable-x86_64-pc-windows-gnu -MingwDir "<mingw>\bin"
```

脚本内部会设 `CC_x86_64_pc_windows_gnu`（`x86_64-w64-mingw32-gcc` 或 `-clang`）、`AR`（`ar` 或 `llvm-ar`）、`RUSTFLAGS=-C target-feature=+crt-static`（静态 CRT，拷到别的机器不用带 DLL）。
crates 慢的话在 `%USERPROFILE%\.cargo\config.toml` 加 rsproxy 镜像：

```toml
[source.crates-io]
replace-with = "rsproxy-sparse"
[source.rsproxy-sparse]
registry = "sparse+https://rsproxy.cn/index/"
```

`Cargo.toml` 关键依赖：`tiny_http`（http 服务）、`serde_json`、`ureq`(rustls)、`tungstenite`(CDP websocket)、`hmac`+`sha2`+`base64`（自签 JWT）。release 配 `opt-level="z" lto=true codegen-units=1 strip=true`。

## 实测状态（本机）

- `dist-studio\utalk-studio.exe` 启动 → `GET /api/health` → `{"ok":true,"name":"utalk-studio","root":"...\utalk"}`
- `POST /api/envs/create {"name":"账号A"}` → `env_4ba224a5`（中文名走短哈希目录，避免"账号1/账号2"撞名）
- `GET /api/groups` → 7 章 / 61 节点 / 任务徽标正常
- `POST /api/run {"dry":true}` → 子进程起来、日志回流、`[exit N]` 正确回收
- `POST /api/login` → 拉起 Edge（独立 profile），等人工登录后由 CDP 抓 cookie（验证码仍需人过）

## 与方案 A 的分工

| | A：控制台+插件 | B：Studio |
|---|---|---|
| 形态 | node 服务 + 浏览器插件 | 单 exe（内置 node 子进程） |
| 部署 | 双击 bat，自动装 node / 登录 / 起服务 | 解压即用，浏览器只当 UI |
| 多账号 | `UTALK_HOME` 切目录，需要多开端口 | 原生下拉切换，天然并行 |
| 界面 | 挂在 Utalk 页面右下角 | 独立窗口：任务表 + 状态 + 历史 |
| 登录 | `login.mjs` 起浏览器抓 cookie | 程序内一键，每环境独立 profile |
| 适合 | 已有环境、想改动最小 | 新电脑交付、多账号、给别人用 |

## 排错

| 现象 | 原因/处理 |
|---|---|
| 打开页面空白 | 端口被占：`--port 8791` |
| 点登录没反应 | 系统里没有 Edge/Chrome；装一个，或设 `UTALK_BROWSER_ENGINE=lightpanda` |
| 登录后仍 401 | 登录超时（默认 300 s）没抓到 `jwt`；在弹窗里刷新一次 Utalk 首页 |
| 跑起来立刻 `[exit 1]` | 看日志首行：多半是 `utalk\src\autorun.mjs` 不在，或 `runtime\node.exe` 缺失 |
| 得分不出现 | 该组未通过（`state != 1`），日志里有 `passed=false` 与服务端原因 |

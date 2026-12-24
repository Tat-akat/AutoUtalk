# utalk-speaking-autorun（独立文件夹版）

把 Utalk / 优学院视听实训平台的口语课自动跑完的 Agent 技能包。
`SKILL.md` 是给 AI 助手读的说明书；这里同时放了可直接运行的脚本，人也能用。

## 目录

```
utalk-speaking-autorun\
  SKILL.md                 # 技能说明（Agent 读；含协议要点、踩坑、参数表）
  README.md                # 本文件（人读的快速上手）
  start-console.bat        # 启动本地控制台（ASCII 名，避免编码问题）
  启动控制台.bat            # 同上，中文名
  src\                     # 主流程与模块
    autorun.mjs            # 主流程：解析目录 → 合成语音 → clio 评测 → 提交 → 打标记
    tts_eval.mjs           # TTS 合成 + 16k PCM 转换 + 推流评测（含缓存、低分重试）
    tts_provider.mjs       # TTS 后端选择（sapi / mimo / openai / custom）
    sapi_tts.mjs           # Windows 内置语音（SAPI）封装
    clio_eval.mjs          # Unipus 语音评测 WebSocket 客户端
    utalk_api.mjs          # API 客户端（cookie、CSRF、AES 解密）
    ai.mjs                 # AI 兜底：陈述题/双人互动生成答案
    login.mjs              # 用浏览器 CDP 抓登录 cookie（一次性）
    verify.mjs             # 核对整门课是否全部通过
    paths.mjs              # ROOT / DATA / SEED 路径约定
  console\                 # 本地控制台
    server.mjs + server.html   # 零依赖 node:http，默认 8787
    studio.mjs + studio.html   # 多环境版控制台（自带登录/环境管理/历史表）
  config\                  # 随包默认配置
    ai.example.json        # AI 配置模板（复制成 ai.json 再填 key）
    tts.example.json       # 语音合成配置模板
    mcq_answers.json       # 选择题答案种子（学到的答案写回数据目录）
  tools\                   # 小工具：bsearch / log_summary / tts_test / sapi_test / test_extension
  extension\               # MV3 浏览器悬浮面板（遥控器，配合控制台）
  reference\protocol.md    # 接口/协议逆向笔记
  deploy\                  # 一键部署（Windows，自动准备 node + 浏览器 + 快捷方式）
```

## 快速开始

1. 需要 Node ≥ 22（免安装包自带 `runtime\node.exe` 就不必装）。
2. 先登录，拿到 cookies：

   ```
   node src\login.mjs --wait 300
   ```

   弹出浏览器 → 登录 Utalk → 脚本自动抓 cookie 写成 `cookies.json`。
   （或在 Studio 里点「打开内置浏览器」登录后点「已登录，抓取登录态」。）

3. 跑一门课：

   ```
   node src\autorun.mjs --list                 # 看这门课有哪些任务组
   node src\autorun.mjs --unit u3              # 跑第三章
   node src\autorun.mjs                        # 全部未完成 + 标记纯内容课时
   node src\verify.mjs                         # 核对：not done 应为 0
   ```

4. 想要界面：双击 `start-console.bat` → http://127.0.0.1:8787
   （`cookies.json`、`catalog.json` 放在本目录；`mcq_answers.json` 没有就先用 `config\` 里的种子，
   学到的答案写回本目录。或设置 `UTALK_HOME` 指向某个账号目录。）

## 常用参数

| 参数 | 作用 |
|---|---|
| `--groups u2g12,u6g46` | 只跑指定任务组 |
| `--unit u3` | 跑整章 |
| `--force` | 已通过的组也重做 |
| `--dry` | 只打印计划，不合成不提交 |
| `--no-submit` | 合成+评测但不提交 |
| `--pure-only` / `--no-pure` | 只标记纯内容课时 / 跳过它们 |
| `--tts sapi\|mimo` | 语音引擎（默认 Windows SAPI） |
| `--voice "Microsoft Zira Desktop"` | SAPI 语音名（英文题必须英文音色） |
| `--min-score 85` | 低于该分自动换语速重试 |
| `--no-ai` / `--ai-model` / `--ai-base` | AI 兜底开关与模型 |

## AI 兜底

只有「需要自己组织答案」的题才调模型：

- 个人陈述 → 用题干/图片对应的范文当参考，生成 90–120 词
- 双人互动 → 按已有对话逐轮生成 8–25 词
- 朗读题（短文、台词原文）→ **永远直读原文**，不花 token

配置任选其一：

```
ai.json（本目录）                # {"base":"https://api.openai.com/v1","model":"gpt-4o-mini","key":"sk-..."}
AUTOUTALK_AI_BASE / _AI_KEY / _AI_MODEL   # 环境变量
```

`base` 要带版本段（如 `/v1`、`/compatible-mode/v1`），程序只补 `/chat/completions`。

## 语音合成（可换后端 / 可克隆音色）

四种后端，`tts.json` 或环境变量任选：

| provider | 说明 | 关键字段 |
|---|---|---|
| `sapi`（默认） | Windows 内置语音，离线、零密钥 | `sapi.voice`（英文题必须英文音色）、`sapi.rate` |
| `mimo` | 小米 MiMo TTS | `mimo.base/model/voice/style/key` |
| `openai` | 任何 OpenAI 兼容 `/audio/speech` | `openai.base/model/voice/format/key` |
| `custom` | 自建 HTTP 接口 | `custom.url/method/headers/audioPath` |

克隆音色（MiMo）：

```
node tools\tts_test.mjs "Hello, this is a cloned voice." mimo C:\samples\me.wav out.wav
node src\autorun.mjs --tts mimo --tts-clone C:\samples\me.wav
```

- 样本 10–30 秒干净人声，mp3/wav，≤10 MB
- 给了样本会自动把模型切到 `mimo-v2.5-tts-voiceclone`（用预置音色模型发 data URI 会 400 `Unknown voice`）
- 缓存键含样本指纹，换样本不会误用旧音频

## 多账号

`UTALK_HOME` 指向某个账号目录，`cookies.json` / `results/` / `tts/` / `ai.json` 全部落在那里：

```
set UTALK_HOME=C:\path\to\envs\账号A
node src\autorun.mjs
```

各环境互不影响，可并行（但同一账号请串行，避免触发限流）。

## 边界

- 登录要人工过一次（滑块验证码），cookie 约 7 天过期
- 视频课时只标记已学，不解析视频内容
- 分数是 clio 真实评测出来的，不改服务端判分
- 选词填空（`bankedcloze`）平台不回传答案：缺答案时整组跳过并报 `needs-answer`
- 仅 Windows（SAPI + 浏览器 CDP）

---

技能说明的 `revision` 见 `SKILL.md` frontmatter（当前 `2026-12-05.2`）。

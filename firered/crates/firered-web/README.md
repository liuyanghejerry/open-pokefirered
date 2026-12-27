# firered-web — 网页版(wasm32)构建

Pokémon FireRed Rust 移植版的静态 SPA(单页应用)构建,可部署到任意静态
Web 服务器。与 open-pokered 的 `pokered-web` 同构:thin shell + 共享游戏。

## 结构

- **游戏本体不在本 crate**:web 入口(`src/lib.rs`)把 `firered_app` 的
  `TitleScreen` + `FireRedGame` 原样装进 `dotzuki-web` 0.10.0 的
  `game-shell`(pixels+winit:浏览器画布走 WebGL、GB 帧步进、键位映射、
  原生回退窗口),网页与原生 `firered-app` 行为完全一致。
- **存档**:web 构建走 `firered_app::storage` 的 localStorage 后端
  (键 `firered.save`);原生仍是工作目录的 `save.json`。标题屏
  CONTINUE 与 START 菜单的 SAVE/LOAD 都经过这一抽象。
- **资产**:全部由 `firered-data` 的 `include_bytes!` 编译期嵌入,无
  运行时文件请求。
- **音频**:FireRed 网页通过 Web Audio 输出 `firered-app` 共用的 PCM 混音器，
  保留音效优先级、原版叫声播放器、演奏和音乐淡入淡出；Studio 独立预览保留其 Web Audio 素材缓存。
  点击或按键后启用；右下角可静音，设置保存在 localStorage，后台标签页暂停输出。
  自制声音与背景音乐保留独立 PCM 所有权，背景音乐保留素材循环点。
  浏览器按 Web Audio 时钟提前安排短音频块。Linux 原生窗口声音使用 `cargo run -p firered-app --features audio`，
  构建依赖 `pkg-config` 和 ALSA 开发文件（Ubuntu 的 `libasound2-dev`）。

## 前置要求

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli
```

构建脚本另用 Python 3 标准库生成可重复的 gzip 传输包。

## 构建

```bash
./build-web.sh release   # 生产构建(默认)
./build-web.sh debug     # 调试构建(编译快、体积大、带调试信息)
make build               # 同 release
```

产物是自包含的 `web/pkg/` 目录:

```
web/pkg/
├── firered_web.js         # wasm-bindgen 胶水
├── firered_web_bg.wasm    # WASM 二进制
├── firered_web_bg.wasm.gz # 无损 gzip 传输包，固定 mtime=0，不含原文件名
├── snippets/              # wasm-bindgen 生成的模块，release 另含 bgm/ 音乐文件
├── game-audio.js          # 游戏 PCM 调度、静音与页面生命周期
├── navigation-pointer.js # 点击与触屏输入过滤
└── index.html             # 宿主页(canvas#game-canvas / #fps-counter)
```

游戏宿主页下载 `.wasm.gz`，通过浏览器 `DecompressionStream('gzip')` 解压后交给
wasm-bindgen；浏览器需支持该 API。本地保留原始 `.wasm`，供 Studio 预览直接初始化。
Release 构建启用 `split-bgm` 并去掉调试名称。首屏传输预算为 24 MiB，包含压缩的 WASM、
HTML 和 JS。`deploy-check` 与正式发布会检查这一上限。部署静态文件时请保留完整的
`snippets/bgm/`，并让服务器直接返回 `.gz` 文件内容，浏览器会自行解压。

## 本地预览

开发和修复默认使用本地 dev server，明确要求发布时才更新远端站点。

wasm 必须走 http(不能 file://):

```bash
cd web/pkg && python3 -m http.server 8080 --bind 127.0.0.1
# 或
make serve   # debug 构建 + 服务器一步到位
```

打开 http://127.0.0.1:8080。`make serve` 只监听本机地址；修改 Rust 或地图资源后
运行 `make debug` 重新构建，再刷新浏览器。

## 点击行走

火红网页版支持点击/轻点地图地面。黄色方框是目标，不可达时短暂显示红框。
寻路限于当前地图，复用方向阻挡、地形高差、NPC 占位和单向跳台规则；每个落脚点
重新规划，行走仍经过普通键盘移动、剧情、门动画及遇敌流程。
任何游戏按键接管移动；菜单、对话、战斗、地图切换和页面失焦取消导航，已开始的
一步会完成。拖动、多指操作和画面外轻点不会设置目标。点击 NPC（含头部）或路牌会走到可交互的相邻位置，转向并执行一次普通 A 交互；
点击门（含上半部）会走到入口前并触发现有门动画；点击出口地毯会走到出口并
继续沿出口方向触发出门，站在地毯上也能直接点击出门。移动中的 NPC 在落脚点重新定位，
已隐藏的 NPC 取消交互。不会跨地图寻路。

共享游戏提供 `click_to_move(x, y)` / `cancel_navigation()`，坐标为 240×160
画面像素。网页、桌面 `firered-app` 和移动宿主将指针事件转换到此坐标系，
通过共享游戏的 `pointer_down/move/up/cancel` 接口区分地图与界面操作。

验证：`cargo test --manifest-path firered/Cargo.toml -p firered-app --no-default-features --lib navigation`
及 `node --test firered/crates/firered-web/web/navigation-pointer.test.mjs`（仓库根目录执行）。

## 点击推进剧情对白

普通场景对白显示期间，在 240×160 游戏画面内任意位置点击或轻点，松手后
产生一次 A 按键：文字打印时补全当前段，完整显示后翻页或关闭。使用原有文字、
音效和剧情流程，关闭对白的点击不会继续设置行走目标。Web、桌面和移动端共用
这套逻辑；拖动、多指、画面外松手及失焦均取消手势。

输入绑定到按下时实际显示的对白及页面，失效的手势不影响新对白；同一游戏帧
内的多个释放不会连续推进页面。剧情打开新选项时，旧对白的输入不会穿透。
保存卡、带选项对白、战斗和其他菜单保留各自操作，B 键仍走原有输入。
宝可梦中心护士的治疗确认是可直接点击的特例：原脚本提供治疗选项的语义，
欢迎语、问题和治疗回复保留原版底部对白窗口及逐字显示。问题打印完成后，
在上方叠一个 208×48 的原风格操作框，提供 Cancel / Heal，默认选中 Cancel。
两框只重叠边框，不遮住问题文字，也不重复提问。
点击整块选项或用方向键切换、A 确认，B 仍取消；治疗动画及 HP、PP、状态恢复
均由原护士脚本执行。旧对白的补全点击不会提交新出现的治疗选项。

验证：`cargo test --manifest-path firered/Cargo.toml -p firered-app --no-default-features --lib dialogue_pointer`。
护士流程验证：`cargo test --manifest-path firered/Cargo.toml -p firered-app --no-default-features --lib nurse`。

## 游戏内存档卡

存档界面将信息、问题和动作合并为一张像素边框卡片，由共享 Rust 游戏直接绘制
在原来的 **240×160** 帧缓冲内。字体、布局、按下反馈及按钮命中均使用 GBA
像素坐标；宿主只缩放原画面，不增加分辨率或额外的 HTML/CSS 界面层。点击整块
“保存进度”“取消”按钮提交语义动作；键盘方向键/Z/X 仍可选择、确认或取消。
卡片为下方居中的 208×128 像素窗口，外框直接延展原剧情对话框的图块与像素圆角。
标题、地点、数值和操作复用 FONT_NORMAL，统计标签复用 FONT_SMALL；字宽、
调色板、阴影及三角光标沿用游戏现有绘制。两块底线槽标记完整的 72×24 像素
点击区域，随游戏画面一起缩放。键盘操作显示焦点光标，触摸按下显示对应光标，
松手才执行；地图在卡片四周仍可见。

写入状态屏蔽重复操作，成功状态只在存储写入成功后出现，并自动返回游戏。
失败状态提供重试和返回入口。覆盖页缩为 208×80 像素，仅显示问题、不可撤销提示
及操作按钮；首次保存和覆盖确认均默认选中 Cancel，必须切换选择才可用键盘确认保存。
当前没有旅程标识或可恢复备份，因此仍保留覆盖确认，不引入自动存档。

每个动作附带其界面版本，按下反馈、有效区域内松手执行，拖出或界面变化取消；
地图在卡片显示期间不接受点击。网页、桌面 `firered-app`、Android 和 Harmony
启用同一套卡片；移动 C ABI `fr_pointer(engine, phase, id, x, y)` 接收 GBA 坐标，
phase 为 0 按下、1 移动、2 松开、3 取消。移动宿主负责去除留黑边与缩放。
当前阶段仅改造存档卡，剧情对白、其他选项、背包及战斗仍使用原有界面。

## 部署

正式地址：**https://liuyanghejerry.github.io/open-pokefirered/**。
发布仓库是 `liuyanghejerry/open-pokefirered`，Pages 使用 **Deploy from a branch**，
分支 `gh-pages`、目录 `/`（API `build_type=legacy`）。这是火红自己的站点；
`/open-pokered/` 是另一个游戏。

在仓库根目录执行：

```bash
make -C firered/crates/firered-web deploy-check  # 生产构建 + 本地产物检查，不发布
make -C firered/crates/firered-web deploy        # 生产构建 + 发布 + 等待线上验证
```

本地检查和发布都需要 `python3`、`git`、Node.js 及[游戏声音检查](#游戏声音)所需的 Playwright 和 Chromium。
发布还需要安装 `gh`、运行 `gh auth login` 并配置 GitHub SSH 推送权限。
`wasm-bindgen-cli` 版本必须与 `firered/Cargo.lock` 的
`wasm-bindgen` 一致（当前 0.2.114）。

`deploy-pages.py` 每次从**当前工作树**重新构建 release，检查 HTML/JS 引用、
解压后的 WASM 头、发布文件大小及生成 JS 的相对模块引用，再对同一份产物运行静音浏览器音频检查。
检查失败会中止发布。检查通过后把 HTML、JS、`.wasm.gz`、完整 `snippets/`、
`.nojekyll` 和 `deployment.json` 提交到临时克隆的
`gh-pages` 分支，普通 push 保留发布历史，不修改源代码分支、现有工作树或存档。
发布时替换生成的 `snippets/`，同时提交旧模块的删除，避免遗留旧构建模块。
临时发布克隆中旧的 `firered_web_bg.wasm` 也会删除；线上仅保留 gzip 传输包，
每个发布文件仍受 GitHub 的 100 MiB 限制。
`deployment.json` 记录源提交、工作树是否有未提交内容、构建时间和各产物 SHA256。
脚本等待本次发布提交的 Pages 构建成功，再下载线上全部产物逐项校验 SHA256；失败或
超时返回非零。默认等待 600 秒，可用 `python3 deploy-pages.py --timeout 900` 调整。
源代码不会因为部署而自动提交或推送；需要保存代码改动时应单独处理。

发布打包的离线回归不构建 WASM、不连接远端，可单独执行：

```bash
python3 firered/crates/firered-web/test_deploy_pages.py  # 从仓库根目录执行
```

发布后做一次浏览器冒烟：打开正式地址，等待加载提示消失，确认标题画面与 FPS，
点击画布后按空格/Z 检查键盘响应，确认没有 WASM 或 WebGL 错误。
存档仍使用浏览器 localStorage 的 `firered.save`，同一地址更新不会主动清除存档。

若发布失败，查看 GitHub Actions 的 `pages build and deployment` 和：

```bash
gh api repos/liuyanghejerry/open-pokefirered/pages
gh api repos/liuyanghejerry/open-pokefirered/pages/builds/latest
```

若配置意外改变，先检查原因；恢复此站点的配置命令为：

```bash
printf '%s' '{"build_type":"legacy","source":{"branch":"gh-pages","path":"/"}}' \
  | gh api repos/liuyanghejerry/open-pokefirered/pages --method PUT --input -
```

也可把 `web/pkg/` 上传到其它静态服务器；游戏运行不依赖后端。
本地 `serve` 另外提供地图工坊的编辑接口，不用于远端发布。

## 冒烟验证(无浏览器)

`dotzuki-web` 的 shell 在原生目标上是完整回退实现,可直接窗口运行:

```bash
cargo run -p firered-web
```


## 游戏内容编辑器

`make serve` 同时启动游戏和 [FireRed Studio](../../docs/firered-studio.md)：
<http://127.0.0.1:8080/studio/>。整合洞穴源图编辑、全地图浏览与画笔、NPC/出口、宝可梦、
招式、训练师、道具、遭遇、脚本参数和对话表单；通过同一构建流程更新本地试玩。
编辑器源文件直接提供服务，不复制进 `web/pkg`；本地服务需要 Python 3 和 Pillow。

## dotzuki 运行时依赖

本项目统一使用 dotzuki 0.10.0，Git 依赖固定在
`c68c501ed8100b660ca40ce0ececa648897a36dc`；不需要同级 dotzuki checkout 或
外部 workspace 路径 patch。仓库内 `third_party/dotzuki-renderer` 以该 0.10.0 源码为底，
仅迁入 FireRed 的十键输入（Q/E 对应 L/R）、独立按下通道和窗口输入缓存改动；
Git source patch 使应用、Web 和移动端共用同一 renderer。构建要求 Rust 1.88 或更新版本。

FireRed 显式设置行走/跑步速度为 1/2 像素每帧，使用引擎的速度覆盖与
剧情位移接口。Web shell 统一缓存帧间短按并在失焦时清空输入。
旧的 `third_party/dotzuki-engine` 已移除。

修改后按上面的本地预览流程验证。

### Studio 的 Codex 连接与服务网络

Studio 通过本地 `codex exec` 生成可审阅提案，再由内容工具校验。终端里
`codex login status` 成功只证明登录状态，不证明运行编辑器的后台服务能访问
模型服务。若持续出现 `failed to refresh available models` 或
`workspace routing discovery timed out`，应对比终端与 **编辑器服务进程** 的网络环境。

使用 systemd 启动时，服务不会自动继承当前终端刚设置的代理变量。在确实需要
代理的机器上，应给这个服务单独设置现有的 HTTP_PROXY、HTTPS_PROXY、ALL_PROXY
及 NO_PROXY（以及所用的小写版本），避免硬编码他人的代理端口。可用用户级
`~/.config/systemd/user/open-pokefirered-dev.service.d/10-network.conf` 的
`[Service]` / `Environment=` 配置持久化；含认证信息的文件保持仅本人可读，
不要提交到仓库，也不要把密钥放进网页。

修改后先确认助手任务已结束，再执行 `systemctl --user daemon-reload` 和
`systemctl --user restart open-pokefirered-dev.service`。重启会重新构建本地 WASM
并启动服务，不会发布网页。代理能连上主机不等于模型请求成功，最终以真实提案
返回、内容校验通过及网页应用/撤销为准。

可显式运行真实服务验收（使用独立浏览器上下文，只应用/撤销本机草稿，不保存
游戏资产；会实际调用已登录的 Codex）：

```sh
STUDIO_LIVE_CODEX=1 PLAYWRIGHT_MODULE=/path/to/playwright \
  node firered/tools/tests/test_studio_live_codex_browser.cjs
```

普通自动化测试不应默认运行此实时服务验收。ImageGen 的网页直连仍使用独立的
API 配置；Codex CLI 连通不代表 ImageGen 已配置。

训练师卡布局现支持「文字与人物位置」模式：12组控件可输入坐标或拖动，并通过同一项目草稿保存。支持旧配置默认位置，实际预览与保存后的游戏共用card_positions；验收与限制见 `../../examples/card-control-layout/README.md`。
### 游戏声音

网页使用 `firered-app/audio-mixer` 的共享 Rust 混音器。`src/audio.rs` 按 48 kHz 输出双声道 PCM，
`game-audio.js` 用 [Web Audio 定时启动](https://developer.mozilla.org/en-US/docs/Web/API/AudioBufferSourceNode/start)
连续播放 20 ms 的音频块，提前安排约 80 ms，缓冲主线程短暂停顿。启动前按游戏帧静默推进，
首次点击或按键后由音频时钟接管。静音只调整输出增益，偏好保存在 `firered.audio.muted`。
页面隐藏或编辑器关闭试玩窗口时暂停，返回后恢复。Studio 独立场景预览仍使用 `src/web_audio.js`。

Web release 内置标题音乐、短曲、音效和叫声。超过 256 KiB 的其他立体声 BFP6 音乐
按完整采样块切分，内置开头约 4–15 秒，首次播放时下载余下部分。构建时对左右声道做
可逆差分再 gzip 压缩，逐字节检查还原结果。浏览器按内容校验并缓存整首曲目，切换时保留
播放位置和循环点。若网络慢到开头已经播完，只有该声部会等待，数据到达后从原处续播。
调试构建仍内置全部音乐。Studio 独立场景预览需要整曲解码，初始化时会预加载全部曲目。

从仓库根目录执行以下命令。检查会在临时端口启动本地服务，使用独立的静音 Chromium 会话。

```bash
make -C firered/crates/firered-web audio-check    # 构建 release 并检查
python3 -B firered/scripts/web_runtime_regression.py --audio-only --skip-build  # 仅检查已有 web/pkg
```

使用已安装的 Playwright 和 Chromium，或从仓库根目录安装到本地测试目录。

```bash
npm install --prefix "$PWD/tmp/web-check" --no-audit --no-fund playwright@1.64.1
"$PWD/tmp/web-check/node_modules/.bin/playwright" install chromium
export PLAYWRIGHT_MODULE="$PWD/tmp/web-check/node_modules/playwright"
```

可通过 `CHROMIUM_EXECUTABLE` 指定浏览器。PR、主分支 CI、`deploy-check`、Pages 发布及 Web 下载包
均检查 48 kHz 双声道 PCM 的采样范围、实际输出、相邻块重复与间隙、静音偏好和页面暂停恢复。
测试让主线程停顿 45 ms，要求播放连续且预排时长低于 110 ms。强制以 44.1 kHz 输出时，
用恒定信号检查重采样边界，任一采样偏差达到 `1e-5` 即失败。
本地浏览器检查还会校验所有音乐文件。CI 另用 Rust 混音器测试检查长音轨的播放速度、
下载延迟和分段衔接，并检查继续游戏进入真新镇时只下载当前曲目。

启动本地服务后，在 `firered/` 运行
`STUDIO_GAME_URL=http://127.0.0.1:8080/ node tools/tests/test_web_audio_browser_records.cjs`
覆盖页面和 Studio 试玩窗口的暂停恢复。`node tools/tests/test_web_audio_browser.cjs` 检查独立预览。

混音采样按 `i16 / 32768` 归一化后施加音量与声像。立体声插值只在同一声道的相邻帧之间进行。`MUS_NONE` 被解析为静音标识，停止前一首背景音乐。短音乐（如治疗提示）通过一次播放路径读取音乐库资源。

点击导航仅保留为显式 `click-navigation` 编译功能，默认网页与移动构建均关闭；使用方向键与 A/B 操作。

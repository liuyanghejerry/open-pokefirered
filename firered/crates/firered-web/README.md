# firered-web — 网页版(wasm32)构建

Pokémon FireRed Rust 移植版的静态 SPA(单页应用)构建,可部署到任意静态
Web 服务器。与 open-pokered 的 `pokered-web` 同构:thin shell + 共享游戏。

## 结构

- **游戏本体不在本 crate**:web 入口(`src/lib.rs`)把 `firered_app` 的
  `TitleScreen` + `FireRedGame` 原样装进 `dotzuki-web` 0.5.5 的
  `game-shell`(pixels+winit:浏览器画布走 WebGL、GB 帧步进、键位映射、
  原生回退窗口),网页与原生 `firered-app` 行为完全一致。
- **存档**:web 构建走 `firered_app::storage` 的 localStorage 后端
  (键 `firered.save`);原生仍是工作目录的 `save.json`。标题屏
  CONTINUE 与 START 菜单的 SAVE/LOAD 都经过这一抽象。
- **资产**:全部由 `firered-data` 的 `include_bytes!` 编译期嵌入,无
  运行时文件请求。
- **音频**:本移植的 `sfx` 是声音事件总线(无合成后端),web 与默认
  原生构建一致为静音。

## 前置要求

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli
```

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
├── navigation-pointer.js # 点击与触屏输入过滤
└── index.html             # 宿主页(canvas#game-canvas / #fps-counter)
```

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

城都独立地图 MVP 使用 `?mode=johto`，原生回退窗口使用
`cargo run -p firered-web -- --johto`。范围、资源生成与验证方法见
[`../../docs/johto-mvp.md`](../../docs/johto-mvp.md)。

## 点击行走

火红与城都网页版均支持点击/轻点地图地面。黄色方框是目标，不可达时短暂显示红框。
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

除了构建工具，还需要 `python3`、`git`、`gh`，且 `gh auth login` 与 GitHub SSH
推送权限已配置。`wasm-bindgen-cli` 版本必须与 `firered/Cargo.lock` 的
`wasm-bindgen` 一致（当前 0.2.114）。

`deploy-pages.py` 每次从**当前工作树**重新构建 release，检查 HTML/JS 引用、WASM
头与大小；仅把网页产物、`.nojekyll` 和 `deployment.json` 提交到临时克隆的
`gh-pages` 分支，普通 push 保留发布历史，不修改源代码分支、现有工作树或存档。
`deployment.json` 记录源提交、工作树是否有未提交内容、构建时间和各产物 SHA256。
脚本等待本次发布提交的 Pages 构建成功，再下载线上网页产物校验 SHA256；失败或
超时返回非零。默认等待 600 秒，可用 `python3 deploy-pages.py --timeout 900` 调整。
源代码不会因为部署而自动提交或推送；需要保存代码改动时应单独处理。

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


## 本地地图工坊

`make serve` 同时启动游戏和 <http://127.0.0.1:8080/editor/>。
可编辑井下地形/岩台与桧皮镇建筑组件，支持撤销、JSON 导入导出和保存后构建试玩。
详见 [地图工坊工作流](../../docs/johto-map-editor.md)。编辑器源文件直接提供服务，
不复制进 `web/pkg`；本地服务需要 Python 3 和 Pillow。

### 游戏内容编辑器

本地服务同时提供 [FireRed Studio](../../docs/firered-studio.md)：
<http://127.0.0.1:8080/studio/>。整合地图工坊、全地图浏览与画笔、NPC/出口、宝可梦、
招式、训练师、道具、遭遇、脚本参数和对话表单；通过同一构建流程更新本地试玩。

## dotzuki 运行时依赖

本项目统一使用 crates.io 的 dotzuki 0.9.0，不需要同级 dotzuki checkout 或
workspace 路径 patch。构建要求 Rust 1.88 或更新版本。

FireRed 显式设置行走/跑步速度为 1/2 像素每帧，使用引擎的速度覆盖与
剧情位移接口。Web shell 统一缓存帧间短按并在失焦时清空输入，城都入口
不再安装单独的键盘监听器。旧的 `third_party/dotzuki-engine` 已移除。

修改后按上面的本地预览流程验证。

### 游戏声音

网页使用 `firered-app/web-audio` 的共享 Rust 混音器，通过 `audio_samples` 向 `game-audio.js` 提供 48 kHz 双声道 PCM；浏览器按短块调度，缓冲约 60 ms。原生设备后端仍使用独立的 `audio` feature。首次用户交互后启动 Web Audio；静音偏好使用 `firered.audio.muted.v1`，不写游戏存档。页面隐藏及编辑器关闭试玩窗口时暂停，返回后恢复。构建包必须包含 `game-audio.js`。

验证入口：`tools/test_web_audio_browser.cjs` 检查实际 WASM 音乐到音频分析节点的非零输出、静音、首次手势和页面生命周期；`tools/check_studio_audio_web_runtime.py --output target/新的目录` 在隔离项目中导入带已知左右声道采样的音乐，保存地图绑定、构建 WASM 并检查实际浏览器输出。后者使用 `PLAYWRIGHT_MODULE` 指定已安装 Playwright 模块，原始项目资源保持不变。

混音采样按 `i16 / 32768` 归一化后施加音量与声像；立体声插值只在同一声道的相邻帧之间进行。`MUS_NONE` 被解析为静音标识，停止前一首背景音乐。短音乐（如治疗提示）通过一次播放路径读取音乐库资源。调度采用 [Web Audio 定时启动](https://developer.mozilla.org/en-US/docs/Web/API/AudioBufferSourceNode/start)，而不是依赖每个游戏帧直接播放声音。

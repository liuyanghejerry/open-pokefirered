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
- **音频**:FireRed 和城都网页通过 Web Audio 输出 `firered-app` 共用的 PCM 混音器，
  保留音效优先级、原版叫声播放器、演奏和音乐淡入淡出；Studio 独立预览保留其 Web Audio 素材缓存。
  点击或按键后启用；右下角可静音，设置保存在 localStorage，后台标签页暂停输出。
  自制声音与背景音乐保留独立 PCM 所有权，背景音乐保留素材循环点。
  浏览器混音器目前使用 ScriptProcessorNode；Linux 原生窗口声音使用 `cargo run -p firered-app --features audio`，
  构建依赖 `pkg-config` 和 ALSA 开发文件（Ubuntu 的 `libasound2-dev`）。
  城都地图默认音乐为 `MUS_NONE`，可在 Studio「地图属性 / 音乐」绑定原生或自制 BGM。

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
├── snippets/              # wasm-bindgen 生成的音频与内联 JS 模块（含子目录）
└── index.html             # 宿主页(canvas#game-canvas / #fps-counter)
```

游戏宿主页下载 `.wasm.gz`，通过浏览器 `DecompressionStream('gzip')` 解压后交给
wasm-bindgen；浏览器需支持该 API。本地保留原始 `.wasm`，供 Studio 预览直接初始化。
音频和游戏数据均完整保留，压缩仅改变传输格式。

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

`deploy-pages.py` 每次从**当前工作树**重新构建 release，检查 HTML/JS 引用、
解压后的 WASM 头、发布文件大小及生成 JS 的相对模块引用；把 HTML、JS、`.wasm.gz`、完整 `snippets/`、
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

本项目统一使用 dotzuki 0.10.0，Git 依赖固定在
`c68c501ed8100b660ca40ce0ececa648897a36dc`；不需要同级 dotzuki checkout 或
外部 workspace 路径 patch。仓库内 `third_party/dotzuki-renderer` 以该 0.10.0 源码为底，
仅迁入 FireRed 的十键输入（Q/E 对应 L/R）、独立按下通道和窗口输入缓存改动；
Git source patch 使应用、Web 和移动端共用同一 renderer。构建要求 Rust 1.88 或更新版本。

FireRed 显式设置行走/跑步速度为 1/2 像素每帧，使用引擎的速度覆盖与
剧情位移接口。Web shell 统一缓存帧间短按并在失焦时清空输入，城都入口
不再安装单独的键盘监听器。旧的 `third_party/dotzuki-engine` 已移除。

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
  node firered/tools/test_studio_live_codex_browser.cjs
```

普通自动化测试不应默认运行此实时服务验收。ImageGen 的网页直连仍使用独立的
API 配置；Codex CLI 连通不代表 ImageGen 已配置。

训练师卡布局现支持「文字与人物位置」模式：12组控件可输入坐标或拖动，并通过同一项目草稿保存。支持旧配置默认位置，实际预览与保存后的游戏共用card_positions；验收与限制见 `../../examples/card-control-layout/README.md`。

# firered-web — 网页版(wasm32)构建

Pokémon FireRed Rust 移植版的静态 SPA(单页应用)构建,可部署到任意静态
Web 服务器。与 open-pokered 的 `pokered-web` 同构:thin shell + 共享游戏。

## 结构

- **游戏本体不在本 crate**:web 入口(`src/lib.rs`)把 `firered_app` 的
  `TitleScreen` + `FireRedGame` 原样装进 `dotzuki-web` 0.9 系列 的
  `game-shell`(pixels+winit:浏览器画布走 WebGL、GB 帧步进、键位映射、
  原生回退窗口),网页与原生 `firered-app` 行为完全一致。
- **存档**:web 构建走 `firered_app::storage` 的 localStorage 后端
  (键 `firered.save`);原生仍是工作目录的 `save.json`。标题屏
  CONTINUE 与 START 菜单的 SAVE/LOAD 都经过这一抽象。
- **资产**:全部由 `firered-data` 的 `include_bytes!` 编译期嵌入,无
  运行时文件请求。
- **音频**:网页通过 Web Audio 输出 `firered-app` 共用 PCM 混音器的声音。
  浏览器若暂停音频上下文，点击画布取得焦点后按任意键即可解锁。
  音效、背景音乐、叫声、演奏及音乐淡入淡出沿用声音总线的优先级判定；
  演奏使用一次播放，并在原版等待结束后从原位置恢复背景音乐。
  当前浏览器输出使用 ScriptProcessorNode，后续仍需验证主线程繁忙时
  的稳定性。Linux 音频窗口构建使用 `cargo run -p firered-app --features audio`，
  构建依赖 `pkg-config` 和 ALSA 开发文件（Ubuntu 的 `libasound2-dev`）；
  无 `audio` feature 的原生构建保留静音模式，便于无设备的回归测试。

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
└── index.html             # 宿主页(canvas#game-canvas / #fps-counter)
```

## 本地预览

wasm 必须走 http(不能 file://):

```bash
cd web/pkg && python3 -m http.server 8080
# 或
make serve   # debug 构建 + 服务器一步到位
```

打开 http://localhost:8080。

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
头与大小；仅把三项网页产物、`.nojekyll` 和 `deployment.json` 提交到临时克隆的
`gh-pages` 分支，普通 push 保留发布历史，不修改源代码分支、现有工作树或存档。
`deployment.json` 记录源提交、工作树是否有未提交内容、构建时间和各产物 SHA256。
脚本等待本次发布提交的 Pages 构建成功，再下载线上三项产物校验 SHA256；失败或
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

也可把 `web/pkg/` 上传到其它静态服务器；此项目无后端或接口。

## 冒烟验证(无浏览器)

`dotzuki-web` 的 shell 在原生目标上是完整回退实现,可直接窗口运行:

```bash
cargo run -p firered-web
```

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

把 `web/pkg/` 整个目录上传到任意静态服务器(GitHub Pages、nginx、
对象存储等)即可。无后端、无接口;存档在浏览器 localStorage。

## 冒烟验证(无浏览器)

`dotzuki-web` 的 shell 在原生目标上是完整回退实现,可直接窗口运行:

```bash
cargo run -p firered-web
```

## CodeGraph

If `.codegraph/` exists, use `codegraph explore` or the CodeGraph MCP tool before
grep/find or reading source to understand or locate code. Do not create an index
unless requested.

## 模块设计与新增代码

开始游戏实现或重构前，先读 [模块设计](firered/docs/ARCHITECTURE.md)，按需查
[场地导航](firered/docs/GAME_MODULES.md) 和 [战斗导航](firered/docs/battle-modules.md)。
修改前定位现有功能所有者、调用链与状态写入点；常规归属选择自行完成。

- `game.rs`、`battle.rs`、`double_battle.rs` 是兼容入口；业务进入对应职责模块。
  不按批次/编号新增正式实现，不另造重复的规则或工具专用游戏流程。
- 平台壳 → 共享 app → data；data 不反向依赖 app，平台壳不实现玩法。
  新组件优先窄接口和自有状态，不把所有临时字段继续散放进 `FireRedGame`。
- 通用宿主循环、输入缓冲、基础绘制／资源缓存和寻路先查 dotzuki；缺少能力时
  在引擎分支补窄接口，再统一固定依赖提交，不复制引擎 crate 或长期维护本地路径补丁。
  火红的原作任务／RNG／存档语义及碰撞与交互规则仍由游戏持有，不能机械泛化。
- 保留原作帧阶段、提前返回、输入锁快照、RNG 调用顺序及存档兼容。
  绘制不得推进玩法；结构迁移与玩法修正分开验证。传统方向键和 A/B 为默认，
  `click-navigation` 保持默认关闭。
- 打开游戏预览或运行回归时默认静音或禁用音频输出，避免影响用户使用计算机。
  只有专门测试音频时才允许发声；优先使用测试进程/页面的设置，不修改系统音量。
- 新 Rust 实现放 crate 的 `src/`，测试放所属测试模块；不再把实现藏进
  `assets/recreation-*` 后用路径接入。已有资源/夹具被编译引用时不能当缓存删。
- 变更模块、依赖、feature 或入口后运行 `python3 firered/tools/check_architecture.py`；
  修改检查器时同时运行 `python3 -B firered/tools/test_check_architecture.py`。
  根据影响补充功能回归和 Linux/Web 检查，不以目录拆分代替行为验证。
- 只保留代码、正式素材、维护中的测试/夹具、必要存档和简短待办；临时截图、
  日志、重复构建和源树快照用完清理。模块文档写当前设计，不追加回归流水账。
- 本机回归的临时目录建在仓库根目录的 `tmp/`，存档副本和续跑记录也放在这里。

## 游戏 Release

七个平台的下载包统一由 GitHub Actions 的 Release 任务生成。触发方式、签名状态和本地入口见 [游戏 Release](firered/docs/RELEASE.md)。

## 网页发布

本项目正式网页是 https://liuyanghejerry.github.io/open-pokefirered/ 。
功能开发、材质调整和问题修复默认使用本地 dev server 预览与验证：
`make -C firered/crates/firered-web serve`，城都入口为
http://127.0.0.1:8080/?mode=johto 。不要为每次修改自动部署远端。

用户明确要求部署、上线或更新远端正式网页时，默认更新这个 GitHub Pages
站点，不要以 localhost 预览代替部署，也不要重新询问平台。每次发布说明原因。

使用 `make -C firered/crates/firered-web deploy`，具体流程与失败排查见
`firered/crates/firered-web/README.md`。仅检查构建用 `deploy-check`。
脚本发布当前工作树的 release 到 `gh-pages`，等待构建并校验线上产物；结束后用
浏览器检查标题画面、FPS、键盘响应及加载错误。报告正式地址与验证结果。
部署不应自动提交其他人的在途工作、修改存档、切换当前工作树分支、强推或修改仓库可见性。

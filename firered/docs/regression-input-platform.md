# 十键输入与 BUTTON MODE 小部分验收

本次完成共享十键输入、原作 ReadKeys 状态及 OPTION 按钮模式的退出提交和保存重载。完整全局 HELP 内容、上下文、回调与绘制仍待实现，完整复刻目标保持进行中。最初阶段基线包含完整 HELP，不能把本次的小部分验收当作该更大范围完成。

输入掩码改为 u16，保留原八键位值，新增 R=`0x100`、L=`0x200`；键盘 E→R、Q→L。Linux/Web 共用映射，debug 与 CLI 保留十位物理输入。Boot、Title、Game 每个外层回调执行一次 ReadKeys，内部交接使用已处理通道。

NEW 来自物理上升沿；L=A 下 held/new 保留 L 并增加 A，repeated 保留物理位。按原作比较前帧映射 held 与当前 raw，保留 40/5 延迟、命名 16、PC 20 的改写及 u16 计数器回绕。已映射 held A 后再按物理 A、或物理 A 按住时新增 L，都能产生新的 NEW_A；InitKeys 保留计数器与 watched 状态。

OPTION 标签与数值为 HELP=0、LR=1、L=A=2。选择只改变菜单本地值；A/B 退出经过任务 3→4→5 的淡出守卫后提交，映射从下一次 ReadKeys 生效。旧存档缺字段时默认 HELP；已保存的原始字节保留，进入菜单只清理无效的本地显示值。LR 实际肩键接通 PC 滚箱，老虎机最大下注使用 R。完整 OPTION 图形及其他选项行为不在本次验收范围内。

## 验证结果

以下证据的相对路径均位于 `assets/recreation-input-platform/`。

| 验证 | 实际结果 | 证据 |
|---|---|---|
| App 全套 | 2885 passed，0 failed，11 既有 ignored，退出 0 | `checks/015-app-full-final.json`、同名 `.log` |
| Data / CLI | 528 / 1 passed，退出 0 | `checks/008-data-full.json`、`checks/011-app-cli.json` |
| Renderer 输入 | 10/10 passed，含 Q/E 映射及十位输入 | `checks/005-renderer-direct.json` |
| 原作 C 对照 | 28 完整代码单元、28,311,552 输入转移、11 冻结产物 | `oracle/frozen-manifest.json`、`oracle-readonly-verification.json` |
| 回调交接 | 7 项通过；持续物理历史、下一帧模式生效、ReadKeys 所有权 | `checks/007-runtime-integration.json` |
| Linux 实际运行 | 749 回调、3 个进程、10 原始 PNG | `runtime/native-001/result.json`、`runtime/native-001-terminal.json`、`native-visible-review.json` |
| Web 实际运行 | 149 输入批次（150 次键盘事件）、20 视觉门、12 选项行门、27 捕获与 12 行图、两次 SAVE / 整页重载 | `runtime/browser-004/result.json`、`terminal.json`、`browser-visible-review.json` |

Linux 与 Web debug bundle 构建均实际退出 0，见 `linux-001-terminal.json`、`bundle-001-terminal.json`。完整 App 测试、构建和两平台运行绑定同一套 144 文件源码哈希；源码副本在 `accepted-source/`，改动相对本阶段起点的补丁在 `stage-source-changes.patch`。Renderer 使用官方 0.9.1 的 61 文件副本，只有 `src/input.rs`、`src/window.rs` 改动；其测试为绑定当前输入源与缓存 winit 的直接 rustc 执行，失败的独立 Cargo 尝试保留，未称作成功。

网页实际键盘验证 BOX1→BOX2→BOX1 的 E/Q，以及 LR、L=A 两次 START→SAVE→YES/覆盖确认。两次完整 document 重载保留模式；L=A 重载后 Q 打开 PC，A 持续按住时新增 Q 推进文本。两份真实保存的队伍、背包和全部十四个物理箱负载严格相等；未用测试直接改模式或 localStorage 代替 SAVE。三个页面启动的六个 JS/Wasm HTTP 记录均为 200，并匹配当前构建的字节数及 SHA。页面/控制台错误为 0；debug 捕获 FPS 为 19–60，最终 22 FPS，不作为 60 FPS 性能验收。父监督实际退出 0 / 149.175s，自建 Node 与 8084 HTTP 进程已回收。

所有 10 张 Linux 原图和 39 张 Web 原图的独立逐图复核分别记录在两个 visible-review 文件。静态 ROI 比较对象是本次原生软件 framebuffer，不扩大为完整原 ROM 图形认证。原生运行验证真实 debug 回调、私有文件序列化与完整进程重启，没有进行物理窗口 Q/E 或 GPU 实测；网页键盘事件时间也不代替原作逐帧 NEW/repeat 与提交时机的 C/native 对照。

## 完整性及后续

v57 原始存档 SHA 保持 `9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120`。旧群组阶段的 3423 个输入中 3403 个不变，20 个当前活源码变更均明确列出；旧 accepted 副本、C、golden、截图及 acceptance 未修改。基线、冻结源码、构建产物、审图和文档的最终绑定见 `acceptance.json`、`final-integrity.json`。台账只追加本轮记录，不重写旧八键范围或失败结论。

失败尝试保留在 `checks/`、`history/` 和 `runtime/browser-001/` 至 `browser-003/`。Legacy 测试驱动补入真实释放回调，没有给生产输入增加伪上升沿；固定回调单元探针使用明确的 processed 通道。错误 cwd、依赖/磁盘限制、最初断言及审计假设均保留。三次网页失败分别涉及未完成的选项入场、丢失的方向输入和 START 说明栏覆盖地板 ROI；最终只修正验证时序与状态边界，原有标签、PC/BOX、模式和完整存档断言保留。

仍待完成：完整 HELP runtime/内容/绘制、实际原生窗口与其余 dotzuki 平台验证、其他 PC 系统及选中箱号保存、更广剧情与活动。既有读档逻辑朝上而人物图像朝下的问题继续由 `assets/recreation-storage-group-move/field-reload-followup.json` 跟踪，本轮没有修复。原作 C 使用受控服务，软件 framebuffer 与声音请求不等同 ARM、硬件、GPU 或声音波形认证。本轮没有提交、合并、切换分支或远端发布。

# PC SHIFT 与 ChooseBox 小块回归（2026-10-14）

本轮完成 PC 的单只 SHIFT 图标环绕、精灵交换与数据提交顺序，以及 DEPOSIT／JUMP 共用 ChooseBox 的生命周期、独立箭头时钟、输入优先级和选箱记忆。本轮也修正 DEPOSIT 压紧队伍时左栏提前刷新。整套 PC 与完整火红复刻仍未完成；完整箱子滚动画面另列后续。

## 实现与原作对照

SHIFT 使用原正弦表和 C 有符号除法，timer 8 交换精灵层级，timer 16 交换显示精灵身份并在同回调更新手持坐标，下一任务回调才原子交换完整 Mon，再下一回调返回 Main。Box→Box、Party→Box、Box→Party 均保持 party／物理 box 格／held 的唯一可操作归属。Show／Hide 在最后一个光标移动回调更新手持图标优先级，进入箱名区域保留原层级。

ChooseBox 具有自己的七个精灵与时钟；新创建时重置，左右切箱与满箱等待时保留。原作 B>A>LEFT>RIGHT 优先级、左右 14 箱循环、满箱消息确认不同时选择、取消和成功销毁均接入。成功 DEPOSIT 记住最近的成功箱号；取消／满箱／JUMP 不改记忆。完整新进入 PC 存储时归零，从 SUMMARY／命名返回的重开路径保留，依据原 EnterPokeStorage／InitStartingPosData gate；本轮不认证完整 SUMMARY／命名加载。

DEPOSIT 在操作数据提交后仍保留旧左栏，等队伍图标压紧完成、原刷新门开启才更新。使用只读展示快照，操作与保存只遍历真实 Mon owner。源 ResetSelectionAfterDeposit／TrySetDisplayMonData／SetDisplayMonData 与实际精灵压紧函数独立执行验证此间隔。

BoxOptions state 1 按原 IsMenuLoading(FALSE) 同回调落入输入。JUMP 选择完成后单独创建滚动控制，实际 box index 只在 ScrollToBox 返回 FALSE 时变更。滚动控制覆盖最短方向（距离 7 向左）、32 移动 tick 与首个初始化 tick、DMA／图标忙等待；当前软件资源叶立即就绪。

## 自动检查

| 检查 | 最终实际结果 |
| --- | --- |
| storage 专项 | 46 passed，0 failed |
| SHIFT 整层 RGBA | 1 passed；6 条 owner 路径 ×20 回调 ×2 busy 输入 =240 帧 |
| firered-data 全量 | 527 passed，0 failed |
| firered-app 全量 | 2840 passed，0 failed，11 项既有 ignored |
| Linux debug-server build | exit 0 |
| Web wasm32 check | exit 0 |

原 SHIFT C：27 个完整函数、448 场景／82432 行，Rust 288 序列／6624 回调／9792 个在途图标比较。Choose 原完整函数及调用链覆盖 14336 输入、9506 箭头观察、80 生命周期、223 任务与70560滚动观察；新进入重置补充224场景／1344行。展示缓存补充47个完整函数、36场景／900回调，其中128回调已提交 owner 但仍显示旧对象。受控数据／设备／字符串／DMA 叶的边界在各 oracle 目录 `host-leaves.md` 明列，不能扩大为 ARM／原硬件认证。

最终测试844条、构建765条所选源码／素材／参考／驱动 guard 初末一致，收尾再次检查当前哈希。构建不包含仅 cfg(test) 使用的整层参考，因此 guard 范围不同，未声称构建验证全部测试参考。阶段 diff 对本轮开始前四份快照及五个新模块／测试生成，排除其他在途工作。

## Linux 存档与画面

同一实际二进制 SHA256 `f2495155debaa704e370cca9ae57437c7ffd7d54b56cd678e560e31da9db685f`，六个私有 v57 场景完成真实 PC 导航、操作、保存与完整进程重启，完整 party／bag／14 箱的 Mon payload、名称、壁纸、physical map 严格相等。三条 SHIFT、选箱取消／时钟重置、满箱／同会话记忆／新 PC 重置、JUMP 生命周期／控制时钟均覆盖。

原 native 父驱动实际 exit 1（177.61s）：前四个场景已经通过，第五个驱动误以为完全重新打开 PC 后仍选中 DEPOSIT。原作新根菜单默认 WITHDRAW，只有直接从存储返回才保留旧选项；保留失败与原始结果，修正重开驱动后只重跑后两场景，实际 exit 0（60.50s）。六场景验收是两份真实结果的合并，未伪称一次全六场景驱动 exit 0。十二个被验收的 app 进程由驱动主动 SIGTERM，实际 -15 并 reaped，未当自然 exit 0。

六个通过场景共1202张实际 framebuffer／53张联系图已全部目视，另查17张原尺寸关键图。SHIFT三路径57张原图的42257个最终不透明 actor RGBA 像素与原 C 坐标／OAM／原素材一致；背景和其他对象遮挡显式排除，负空间由240帧整层测试另验证。画面复核与数据／回调断言分别记录，不用截图推断 owner 或完整保存。

源存档 `checkpoints-strength-v57/m27e_seeker7.json` SHA256 `9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120` 未变。夹具显式补旧默认字段、HP／PP、标记字节并在指定物理格播种宝可梦，使用公开 debug warp 到 Pokémon Center；不是剧情获得、感染流程或原 ROM 截图证据。

## Web 实测

Web debug bundle实际构建 exit0（23.00s），Chromium156.0.8078.4／Playwright1.64.0，独立私有localStorage从本轮实际Center保存加载。最终Node监督实际exit0（59.447s），11个画面就绪门全部匹配，14次真实键盘输入完成标题→Continue→PC→DEPOSIT→STORE→BOX1 3/30→BOX2 0/30→B取消。15张截图（13 canvas＋2 viewport）全部实际目视，根代理另复核选箱／取消两张。页面与控制台错误0，最终60 FPS，保存数据未改。实际canvas680×454、CSS680×453，原240×160画面整数缩放居中。

前两轮分别误在开场动画未结束前按键（Node0但路线错误、不接受）和把动画顶栏纳入静态ROI（Node1／53.516s）；完整原脚本／结果／截图／监督终端保留。最终选箱ROI仍碰12个箭头边缘像素，耗29.359s才精确匹配，是驱动等待效率局限，不当游戏输入延迟或全程性能基准。成功驱动保持冻结，不为速度修改收据后的脚本。自建8082服务PID3175603身份确认后SIGTERM，进程消失且HTTP不可达；它是detached进程，没有waitpid exit，未捏造退出码。现有8080服务、用户浏览器数据与正式网页未动。

## 失败保留与剩余工作

两次独立整层参考错误分别漏掉收起队伍背景顶部两行、把原 gbagfx 的整数调色板转换写成 bit replication，造成实际 render test exit 101；修正参考后实际通过，生产代码未为迎合参考改动。原 ReadGbaPalette／WriteGbaPalette 实际 roundtrip14条命令 exit0。新进入选箱记忆范围的早期错误推断、host 编译失败、native 根菜单驱动错误、Web 开场等待驱动错误均保留在 stage history／各 oracle history。

当前活跃滚动仍在等待期间显示旧静态箱，结束后切换箱；BoxScroll 的 offset／actions 尚未接入壁纸、图标、箱名和箭头绘制，BG2 累积偏移也尚未在真实 runtime 跨滚动保留。这两项和 WALLPAPER、群组 MOVE／MOVE ITEMS、RELEASE 仿射与批次检查、完整 PC SUMMARY／命名重载仍待推进。首个 field reload 朝向动画属继承的后续加载审计。完整剧情／活动／各平台与联机范围仍按总目标推进，联机暂缓。

本轮未提交、合并或部署，未切换分支；正式网页仍使用既定 GitHub Pages，功能验证只在本地。上一已验收 `recreation-storage-markings` 的377条基线 guard及 acceptance 哈希保持原样。

完整证据：[`acceptance.json`](../../assets/recreation-storage-motion/acceptance.json)、[`source-review.json`](../../assets/recreation-storage-motion/source-review.json)、[`source.diff`](../../assets/recreation-storage-motion/source.diff)；实际终端、原 C、独立参考、审图与重试原始结果同目录。

# Pokémon Center 与名人堂机器动画复核

2026-10-24。本批修正机器动画的调度与调色板，并让两项中心 Quest Log 测试
通过真实的场地打印器等待。`game.rs` 入口仍为 475 行；机器状态位于
`game/healing_scene.rs`，任务／精灵阶段分别由 `frame_update` 调用，渲染由
`frame_render` 读取，调试状态只提供观察。

## 修正内容

- 放球间隔由原作任务与精灵状态推进。第一球在初次精灵回调放置，第二球
  在第 25 帧，原来的总帧数推算使第二球在实际第 24 次回调就出现。
- 原作闪光只改变 RGB555 的红、绿通道，蓝通道保持原值；球不再错误地变白。
- 中心监视器与球共用 OBJ 调色板 `0x1007`，现在监视器也接受这五项颜色写入。
  名人堂监视器使用独立调色板。
- `ANIMCMD_END` 保留最后一张图，到下一次精灵回调才释放。两种监视器以前
  都早消失一帧。
- 治疗音效结束时，精灵先进入状态 7，下一次任务回调才移除效果；名人堂
  不等待不属于自己的 fanfare，监视器仍可在效果任务退出后继续播放。

`PokeHeal` 明确接受 1–6 个队员；无队员／超出上限的宿主夹具会报告脚本缺口，
不以假球或截断队伍掩盖输入错误。正常护士脚本、HP／PP 恢复和存档格式未改。

## 独立原作对照

固定参考提交 `037335f4c725d7c9aecdac87066f2002b4bd7e14`。
`tools/compare/reproduce_healing_scene_original.py` 提取原作 `field_effect.c` 的
任务、球／监视器回调、颜色函数，以及 `sprite.c` 的 14 个图像动画函数；
原作动画表和球的索引 PNG 调色板也随证据记录散列。

36 组：中心／名人堂 × 1–6 个队员 × 三种音效门禁，共 10,044 帧。
逐帧核对任务、精灵状态、计时器、放球／音效次数、效果活动状态、监视器
命令／图像／循环及 16 个 RGB555 颜色。O0／O2、独立重生成和 ASan／UBSan
结果相同。对照资产在 `assets/healing_native/`。

宿主只提供成功分配、一个任务、64 个精灵槽、图像索引请求和受控的音效结束
观察。原作循环解释器会先读动画表 `[-1]` 再检查边界；宿主在真实表项前分配
哨兵，使该访问有定义，真实指令未改。这不是资源分配失败、原作任务池优先级、
VRAM／DMA、完整 OAM 遮挡、天气／渐变调色板或实际音频等价证明。

游戏集成测试通过真实 `Game.update/draw` 核对两种机器的每次回调，并在闪光
不同阶段检查球像素和中心监视器的全部不透明像素。保留的修复前日志在
第 24 帧首先失败：实际两球，原作一球。旧监视器释放／任务退出断言按原作
输出修正，没有修改原作期望数据。

## Linux／网页实际流程

使用未编辑的真实存档副本：
`field-items-native-20261023/acquire-repel/save.json`，
SHA-256 `009d0a6ec0a096425b0cba62f1402b8b5baa73d56af65fcda8da6aaa58a867b7`。

两端均实际从华蓝市商店走到中心，以方向键和 A/B 操作：

1. 拒绝治疗，队伍、背包、金钱不变。
2. 接受治疗，三只宝可梦 HP 从 `0/1/80` 变为 `49/39/80`；
   ABSORB PP `14→20`、TACKLE PP `32→35`，其他招式保持满 PP。
3. 正常 SAVE 计数 `8→9`，治疗次数 `25→26`；重新启动读档，正常 SAVE
   `9→10`，队伍和治疗次数保留。两次保存通过游戏菜单完成。

Linux 逐帧记录和网页 rAF 只读采样均记录 243 个活动所有者帧，对照三队员原作
轨迹全部匹配；第 243 帧任务删除后所有者为空。网页从实际服务响应核对 WASM
散列，两次装载一致，没有页面／控制台错误。截图经过目视检查。

首轮 Linux 驱动停在商店出口箭头上，缺少向下按键，失败记录保留在
`live-no-exit-press/`。补按正常出口方向后从同一原存档重跑通过。
首轮网页闪光截图在状态已更新、画布尚未发布时拍到了前一帧，保留在
`web-first-flash-before-paint/`；第二轮在同一闪光相位内稍晚取图，逻辑断言不变。

两端最终队伍、所有 PC 内容、背包、金钱、治疗点、剧情旗标、变量和统计值
相同。游戏时长、NPC 坐标／动画及 Quest Log 对象动作快照因实际等待时长不同
而不同，未声称整份存档逐字节一致。使用隔离目录和浏览器上下文，用户存档、
ROM、原有素材及正式站点未改，点击移动保持关闭。

## 回归结果与未解决项

本批初次 `healing_` 筛选 42 项通过。最终扩大检查 65 项，57 项通过、8 项
失败；使用 `RUST_MIN_STACK=33554432`，未跑全量测试，也未解决默认测试栈限制。
两项中心 Quest Log 测试已修正旧驱动：它们原先只确认 `g.dialogue`，不会响应
共享原生场地窗口。现在使用实际打印器输入等待；HP、PP、次数、事件字节、
动作索引、同索引去重及读档断言均保留并通过。

以下七项在保留的拆分前测试程序中同样失败，不能算作本批通过：

- `johto_center_shop_berry_and_ledge_use_real_interactions`
- `trainer_held_draft_reaches_real_battle_and_consumes_after_healing`
- `a_trainer_loss_whiteout_hands_the_field_back`
- `a_whiteout_at_home_uses_the_house_tile_and_wording`
- `one_island_centers_exit_rows_are_the_scenes_own`
- `the_centers_send_off_hands_the_player_to_cinnabar`
- `the_wake_up_scene_runs_the_nurses_heal_chain`

第八项 `bag_target_chooser_heals_backup` 在拆分前程序中通过、当前失败于
目标选择器断言，尚未走到用药。它使用两次连续 A 后立即读取旧菜单状态，
需要进一步核对当前原生背包输入／加载流程；本批没有把它归为已证明的既有失败。
全队失去战斗能力后的护士流程及其余失败用例也仍需继续处理。

Linux desktop/debug-server 与 Web wasm32 构建通过。新增 Rust 文件的格式检查、
`git diff --check` 通过。源码、构建产物、测试清单、日志和关键画面的散列见
[acceptance.json](acceptance.json)。完整本机证据：
`/home/jerry/develop/firered-recreation-validation-20261019/pokecenter-native-20261024/`。
没有提交或部署；整体复刻目标仍未完成。

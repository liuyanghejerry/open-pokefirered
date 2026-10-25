# 场地与游戏流程模块

全局职责、状态归属和新增代码规则见 [游戏模块设计](ARCHITECTURE.md)。
本文维护当前导航及必须保留的行为边界，不再按日期追加拆分或回归记录。
这里列出本地已拆分的布局；设计提交本身不包含此前尚未提交的源码拆分。
未纳入拆分的版本仍可在 `game.rs` 中找到对应实现。

`crates/firered-app/src/game.rs` 是兼容入口，保留模块接线、公共类型导出、
`Default` 和桌面 `GameLoop` 适配。主体位于 `src/game/`；部分 `*_game.rs`
物理上位于 `src/`，通过 `#[path]` 作为 `game` 的子模块接入。
物理位置不同不代表它们具有另一个游戏状态所有者。

## 职责导航

以下路径相对 `crates/firered-app/src/`。表中省略 `.rs`。

| 职责 | 当前模块 |
| --- | --- |
| 游戏状态、初始化、存取档 | `game/{state,initialization,save_state,save_dialog}` |
| 输入采样、回调/发布、帧调度、画面合成 | `game/{input_dispatch,frame_callback,frame_update,frame_render}` |
| 战斗帧与 START 菜单交接 | `game/{battle_frame,start_menu_frame}` |
| 角色移动、场地移动帧、碰撞/几何 | `game/{player_movement,field_movement_frame,collision,world_geometry}` |
| 切图、入口、落脚事件、遇敌 | `game/{warps,map_entry,coord_events,encounters}` |
| NPC、对象与地面效果 | `game/{field_objects,npc_movement,npc_state,ground_effects}` |
| 图块、精灵优先级、精灵与文字绘制 | `game/{field_render,field_sprite_priority,field_sprite_render,field_text_render}` |
| 剧情准入、状态、命令、特殊服务 | `game/{script_admission,script_state,script_commands,script_special_dispatch,script_specials}` |
| 原作脚本、移动与文字桥 | `native_script_game`、`native_script_entry_game`、`script_movement_game`、`field_message_game` |
| 交互、NPC 服务 | `game/{field_interaction,npc_services}` |
| 野战/训练家战启动与脚本控制 | `game/{wild_battles,trainer_battles,battle_controller}` |
| 战斗转场、淡入淡出、升级学招 | `game/{battle_transitions,palette_fade,battle_learning}` |
| 电脑入口/输入/绘制与存储画面 | `game/{pc_menu,pc_menu_input,pc_menu_render,pc_storage_render}`；底层复用 `storage_*` |
| 商店库存、买卖与视频发布 | `game/{shop_menu,shop_video,shop_inventory,shop_buy,shop_buy_list,shop_buy_viewport,shop_sell,shop_sell_windows}` |
| 背包导航记忆 | `game/bag_navigation` |
| 普通背包、TM CASE、树果袋交接 | `party_bag_game` 下的 `field_bag`、`field_tm`、`pouch_use`；物理文件为 `party_bag_field`、`party_bag_field_tm`、`party_pouch_use` |
| 药品/PP/糖果/进化石/圣灰事务 | `party_medicine` 及 `party_pp_item`、`party_candy*`、`party_evolution_stone`、`party_sacred_ash` |
| 道具使用表现、机器教学 | `medicine_animation*`、`field_tutor_game`、`tm_learning_animation`、`tm_learning_tasks` |
| 队伍选物、邮件、返回场地 | `party_choose_game`、`party_item_give`、`party_mail_game`、`field_party_return` |
| 对话、开场、命名、进化/孵蛋 | `game/{dialogue,intro_scene,name_entry,evolution,evolution_scene,egg_hatch_render}` |
| 治疗机器、轮船离港、战败 | `game/healing_scene`、`game/ss_anne_scene`、`game/whiteout` 及 `whiteout/recovery` |
| 寻宝器、宝可梦之笛、寻呼器 | `game/itemfinder` 及 `search`/`task`、`game/poke_flute`、`game/{vs_seeker,rematches}` |
| 名人记录器、图鉴、训练家卡等场地接线 | `fame_checker_game`、`pokedex_game`、`trainer_card_game`；独立场景/视频组件位于同名功能模块 |
| HELP、Quest Log、结局演出 | `help_game`、`quest_log_game`、`quest_log_playback*`、`game/{ending_screens,screen_effects}`、`credits_roll*` |

`state.rs` 当前仍承载大量共享字段；它不是后续所有新功能的默认收纳处。
独立功能优先持有自己的状态，`game` 只管理其生命周期与交接。

## 调度和返回边界

- `frame_callback` 保持输入采样、VBlank/RNG、HELP 和场景回调的先后顺序。
  标题已经处理过输入时，不得再次采样或推进同一帧时钟。
- `frame_update` 先处理当前脚本、场景与菜单所有者，再把过滤后的输入交给
  `field_movement_frame`。帧初的锁定、推石头和移动所有权快照不能替换为任务
  更新后的状态；关闭菜单或任务解锁不能重放本帧已经消费的按键。
- `battle_frame` 和 `start_menu_frame` 的返回值决定是否结束本帧；提取函数时
  保留调用位置及所有提前返回。楼梯分支跳过相机更新等细节也属于行为。
- `script_special_dispatch` 负责 `special`/`specialvar` 的分发；准入、原生/旧
  脚本优先级、Continue/Wait/Done 与剧情恢复时机仍由原有剧情所有者控制。
- `field_party_return::FieldReturn` 持有场地重建；普通队伍、商店、注册道具
  使用各自的回调语义。不能一律 ContinueScript、重播地图音乐或重开 START。
- `bag_navigation` 只共享口袋、行号、滚动与 bagOpen。返回回调、location、
  GIVE 来源属于各业务所有者；这些导航记忆不写入 `SaveState`。

## 各功能容易被破坏的边界

| 功能 | 必须保持的归属与顺序 |
| --- | --- |
| 普通背包/TM/树果袋 | 普通 START 与注册 SELECT 保留不同返回来源；活动树果袋的输入就绪不等于外层列表 ready。USE/GIVE 交接精灵与导航状态，返回由原生装载发布 |
| 用药/PP/糖果/进化石 | 使用检查、选人、动画、提交和返回由道具事务控制；消耗、Quest Log 与学招按各自原作提交点执行，不能统一提前到按下 A 时 |
| 圣灰 | 持有遍历、HP/文字等待和最终单次消耗；不改成普通选人或 PSA 动画路径 |
| 机器教学 | `field_tutor_game` 持有场景与队伍快照；空槽写入、替换写入及 B 跳过分别保留原回调时机 |
| 商店 | `shop_buy_viewport` 自有地图快照/展示对象，不能直接借用实时场地人物与相机；`shop_video` 区分 CPU 与已发布调色板，黑屏后才交给返回场地 |
| 场地绘制 | 图块/精灵/文字分别负责合成，保留胜出像素的 BG/OBJ 归属与对应淡入系数 |
| 文字系统 | 共享原作文字旗标按原调用点更新，地图初始化重置，释放某个窗口不隐式清除；不得改成全局线程变量或存档字段 |
| 名人记录器/HELP | 主任务、CPU 窗口、VBlank 发布和全局 DMA 分开；HELP 暂停主回调仍可能有待传输数据，退出必须交接剩余视频资源 |
| 治疗/轮船离港 | 任务阶段与精灵回调按原顺序运行，任务完成不等于效果精灵立即销毁 |
| 战败 | `whiteout/recovery` 持有原生文字窗口；确认后由 `whiteout` 接恢复地点、淡入与治疗脚本，不能按 Unicode 字数定时关闭 |
| 宝可梦之笛/寻呼器 | 所有者管理消息、声音等待与场地交接；共享打印器每帧只推进一次，普通背包与 SELECT 保留各自入口 |

这些边界描述当前设计，不代表每项功能的所有原作差异已经验收。
具体功能的原作对照和剩余问题保留在对应测试与专项说明，不复制进本导航。

## 测试和迁移

`game/tests.rs` 载入 `game/tests/` 的历史测试片段，共用原来的辅助函数及
`game::tests` 命名空间。Studio 探针需要共享夹具时仍追加到 `game/tests.rs`。
新增专项测试优先按功能独立命名，不继续扩充编号片段。

迁移时保留 `game::` 公共路径；内部状态和方法按需要使用 `pub(super)` 或
`pub(in crate::game)`，避免扩大对外可见性。`intro_scene` 已按状态、
`intro_scene/flow`、`intro_scene/render` 分开，可作为按生命周期拆分的例子。

涉及 `#[path]`、`include!` 或素材宏的迁移，必须核对实际目标文件，并同步
检查生成器、覆盖率工具和 Studio 注入点。代码位置迁移单独验证相关调用顺序、
存档兼容和功能回归；详细检查命令与产物保留规则统一见模块设计。

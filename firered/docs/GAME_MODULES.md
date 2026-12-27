# 场地与游戏流程模块

全局职责、状态归属和新增代码规则见 [游戏模块设计](ARCHITECTURE.md)。
本文维护当前导航及必须保留的行为边界，不再按日期追加拆分或回归记录。

`crates/firered-app/src/game.rs` 是兼容入口，保留模块接线、公共类型导出、
`Default` 和桌面 `GameLoop` 适配。所有生产子模块均物理位于 `src/game/` 下
（`check_architecture.py` 禁止在 `game.rs` 中新增非测试跨级 `#[path]` 挂载）。

## 职责导航

以下路径相对 `crates/firered-app/src/`。表中省略 `.rs`。

| 职责 | 当前模块 |
| --- | --- |
| 游戏状态、子系统分组、初始化、存取档 | `game/{state,subsystems,initialization,save_state,save_dialog}` |
| 输入采样、模态 CB2/VBlank 分发、帧调度、画面合成 | `game/{input_dispatch,frame_callback,scene_dispatch,frame_update,frame_render}` |
| 战斗帧与 START 菜单交接 | `game/{battle_frame,double_battle_frame,start_menu_frame}` |
| 角色移动、场地移动帧、碰撞/几何 | `game/{player_movement,field_movement_frame,collision,world_geometry}` |
| 地名牌 | `game/map_banner` 在共享场地任务池以优先级 90 处理滑动、停留、折返重显和清窗。跨区步行在越过边界的第一步请求显示，结合 BGM 混音、BG DMA 与回调扫描线预算决定立即发布或排队至下一 VBlank |
| 切图、入口、落脚事件、遇敌 | `game/{warps,map_entry,coord_events,encounters,escalator}`；`game/escalator` 驱动宝可梦中心 1F／2F 扶梯（`MB_UP_ESCALATOR`／`MB_DOWN_ESCALATOR`）的三帧图块动画任务、`Sin` 斜向升降位移、12 次 VBlank `CB2_LoadMap` 切换及分槽 BG／OBJ 淡变 |
| 中毒行走与遇敌交接 | `game/field_poison` 扣除 HP 并启动场地效果，`field_tasks` 按帧更新马赛克幅度，`game/field_render` 在人物合成前对地图背景采样。同一步的战斗入场等效果任务销毁后开始 |
| NPC、对象与地面效果 | `game/{field_objects,npc_movement,npc_state,ground_effects}` |
| 图块、精灵优先级、精灵与文字绘制 | `game/{field_render,field_sprite_priority,field_sprite_render,field_text_render}` |
| 剧情准入、状态、消息确认及输入交还、命令、特殊服务 | `game/{script_admission,script_state,script_input,script_commands,script_special_dispatch,script_specials}` |
| 剧情多项选择的停机与返回任务 | `game/script_multichoice` 管普通／默认行／网格及七岛轮船目的地菜单的优先级80输入任务，复用 `ScriptMultichoice`；轮船 special 内联创建，后续 waitstate 才停机。YESNO 的独立任务仍由 `game/field_message_game` 管理 |
| 剧情滚动列表 | `game/script_list_menu` 管西尔佛楼层、徽章讲解和树果粉列表的优先级8任务，以及优先级0的列表／滚动指示任务；自有光标、窗口和调用者。徽章讲解暂停时保留窗口与列表任务，返回经暂停→重画→输入交接；`script_list_arrows` 管指示精灵的运动 |
| 原作脚本、移动与文字桥 | `game/{native_script_game,native_script_entry_game,script_movement_game,field_message_game,legacy_field_message_game}` |
| 交互、告示牌准入与提前退出、NPC 服务 | `game/{field_interaction,signpost,npc_services}` |
| 野战/训练家战启动与脚本控制 | `game/{wild_battles,trainer_battles,trainer_common_game,trainer_approach_game,battle_controller}` |
| 战斗转场、淡入淡出、升级学招 | `game/{battle_transitions,palette_fade,battle_learning}`；`live_battle_learn` 拥有单打／双打的原生学招询问、确认及四招已满时的结果脚本；`game/battle_reshow_game` 接摘要与战斗 CB2 的交接 |
| 电脑脚本交接/输入/绘制与存储画面 | `game/pc_field` 管原作终端的服务调用者与退出恢复；选择器复用 `game/script_multichoice`，各服务复用 `game/{pc_menu,pc_menu_input,pc_menu_render,pc_storage_render,mailbox_game}`、`hall_of_fame_pc` 及 `storage_*` |
| 商店任务、库存、买卖与视频发布 | `game/{shop_field,shop_menu,shop_video,shop_inventory,shop_buy,shop_buy_list,shop_buy_viewport,shop_sell,shop_sell_windows}` |
| 问卷与训练家资料编辑 | `game/easy_chat_field` 管场地调用者、优先级0初始化／编辑任务、跨 VBlank 的入口续执行、返回回调和资料文字读回；`game/questionnaire_game` 只负责问卷入口与结果写入，编辑器复用 `easy_chat` |
| 背包导航记忆 | `game/bag_navigation` |
| 普通背包、TM CASE、树果袋交接 | `game/{party_bag_game,party_bag_resources,party_bag_tm_game}` 及其挂载的 `party_bag_field`、`party_bag_field_tm`、`party_pouch_use` |
| 药品/PP/糖果/进化石/圣灰事务 | `party_medicine` 及 `party_pp_item`、`party_candy*`、`party_evolution_stone`、`party_sacred_ash` |
| 道具使用表现、机器教学 | `medicine_animation*`、`game/field_tutor_game`、`tm_learning_animation`、`tm_learning_tasks` |
| 队伍选物、邮件、返回场地 | `game/{party_choose_game,party_item_give,party_mail_game,mail_game,field_party_return}` |
| 育成屋寄存、成长与繁殖 | `game/script_specials` 分发，`game/daycare_service` 管队伍／寄存槽／邮件交接，`party_choose_game` 管寄存选人、摘要与场地返回，`game/daycare_breeding` 接计步与领蛋；规则在 data 的 `daycare/{boarding,mail,breeding,hatching}` |
| 对话、开场、命名、进化 | `game/{dialogue,intro_scene,name_entry,evolution,evolution_scene}`；进化学招的 Poof／忘记按确认推进，And／学会在打印及音效结束后自动进入 64 帧收尾等待 |
| 电脑盒子、孵化、场地与捕获昵称输入 | `naming_screen` 管载入、淡入、输入锁、同步窗口绘制、画面发布和退出；`game/name_entry` 管共用键盘、光标、换页和文字，调用方拥有名称提交及返回目的地；`game/naming_frame` 接 Game／Title 的跨 VBlank 回调续跑 |
| 场地改名与赠送宝可梦命名 | `game/field_naming` 接 `ChangePokemonNickname`／`ChangeBoxPokemonNickname`；special 复制原名及输入缓冲，退出回调才写队伍／电脑昵称，再经 `FieldReturn` 重建场地和恢复原脚本。鉴定师的身份限制与赠送剧情仍由原地图脚本承担 |
| 捕获后的命名与转存提示 | `game/caught_naming` 接战斗 CB1 到命名 CB2 的交接；`naming_screen` 复用原生文字打印器显示转存提示。退出即释放命名所有者，下一战斗 CB1 提交昵称并继续同帧 CB2，之后的捕获命令才交付队伍／电脑；载入按原阶段重置旧战斗调色板控制与精灵资源，普通队伍捕获不改场地字符串缓冲 |
| 孵化 | `game/egg_hatch_flow` 管场地任务、分步载入、个体提交与返回；`game/evolution` 推进演出，状态在 `evolution_scene`；`egg_hatch_render` 按原作仿射取样与 OAM 顺序合成 VBlank 发布的精灵和调色板，文字复用 `MailMessage` |
| NPC 交换 | `game/trade_scene` 推进场地淡出任务、分步载入、无线交换、声音请求、确认和返回场地。队伍与邮件在 `script_overlays::finish_in_game_trade` 一起提交。`game/trade_render` 绘制已发布的背景、宝可梦和精灵球，场地重建复用 `FieldReturn`。 |
| 治疗机器、轮船离港、战败 | `game/healing_scene`、`game/ss_anne_scene`、`game/whiteout` 及 `whiteout/recovery` |
| 剧情摇屏与电梯 | `game/field_shake` 持有相机偏移及任务调用者；共享任务池持有原作有符号计数。优先级9摇屏／电梯任务结束后明确恢复脚本，优先级8任务更新电梯窗景，绘制只读取偏移与地图 |
| 诞生之岛三角岩石 | `game/deoxys_triangle` 管优先级8交互／等待与优先级80移动任务；共享任务槽持有原作有符号位移，组件持有调用者和独立的场地效果活动位。路线与步数表复用 data 的 `deoxys` |
| 寻宝器、宝可梦之笛、寻呼器 | `game/itemfinder` 及 `search`/`task`、`game/poke_flute`、`game/{vs_seeker,rematches}` |
| 教学电视 | `game/teachy_game` 持有入口、节目与返回；`teachy_tv` 推进节目脚本，`teachy_battle`／`teachy_bag`／`game/teachy_party` 管演示；对应 Game／背包测试在 `teachy_game_tests`／`teachy_bag_tests` |
| 名人记录器、图鉴、训练家卡等场地接线 | `game/{fame_checker_game,pokedex_game,trainer_card_game,photo_printer_game,slot_machine_game}`；独立场景/视频组件位于同名功能模块 |
| 图鉴完成奖状 | `game/diploma` 管原作任务、同步打印续跑、奖励音乐和退出；`game/diploma/video` 管两种原作版式、窗口与发布，复用 `native_palette` |
| HELP、Quest Log、结局演出 | `game/{help_game,quest_log_game,quest_log_field_input,credits_timeline}`、`quest_log_playback*`、`game/{ending_screens,screen_effects}`、`credits_roll*` |

`state.rs` 当前仍承载大量共享字段；它不是后续所有新功能的默认收纳处。
独立功能优先持有自己的状态，`game` 只管理其生命周期与交接。

## 调度和返回边界

- `frame_callback` 保持输入采样、VBlank/RNG、HELP 和场景回调的先后顺序。
  标题已经处理过输入时，不得再次采样或推进同一帧时钟。
- `quest_log_game` 仅在回顾动作运行或录制场景播放时接管场地输入；恢复实际
  存档后的最后场景使用玩家按键，让地图自动剧情完成对话后解锁。结束任务仍
  每帧读取实际 A/B，场地锁继续约束移动，不能等回顾所有者销毁后才恢复输入。
- `naming_frame` 在 Game／Title 的 ReadKeys 之前续跑背景初始化、初始窗口和
  命名后台页的同步绘制。初始窗口完成前保持黑屏，不提前发布淡入或精灵。
  未返回时不再采样按键或运行 HELP／场地任务；VBlank RNG 与 SoundMain
  继续推进，回调完成后才运行主循环计时、剩余任务和 MapMusicMain。
  此所有权覆盖电脑盒子、孵化、场地改名和捕获命名；旧开场命名仍有自己的外层流程。
- `easy_chat_field` 在进入当帧的场地 RunTasks 执行 Init，重置旧场地精灵与调色板。
  非联机初始化在真实 DMA 等待期间保留同一任务／回调；Game／Title 的输入入口
  先续跑它，不重新采样按键或运行脚本、HELP、场地移动及主循环计时。
  Init 返回才执行精灵／调色板尾部；下一次 Easy Chat 回调开始淡入，编辑仍由同一
  共享任务槽推进。VBlank RNG 与中断音频时钟照常继续，绘制不完成传输。
- `frame_update` 先处理当前脚本、场景与菜单所有者，再把过滤后的输入交给
  `field_movement_frame`。帧初的锁定、推石头和移动所有权快照不能替换为任务
  更新后的状态；关闭菜单或任务解锁不能重放本帧已经消费的按键。
  脚本在本帧新建队伍选择所有者后，`start_menu_frame` 不再推进保留的
  StartMenu；下一场景回调才由队伍所有者接管输入。
- `battle_frame`、`double_battle_frame` 和 `start_menu_frame` 的返回值决定是否结束本帧；提取函数时
  保留调用位置及所有提前返回。楼梯分支跳过相机更新等细节也属于行为。
  单打捕获的交付请求与结束状态分开：先落入队伍／电脑，战斗所有者再写 CAUGHT
  并执行剩余行动收尾；返回场地时直接传递战斗结果，不从是否持有捕获个体推算。
  `battle_actions` 只保存场地持有的 `battle/turn_actions::Memory`；入场移交给
  活动单打／双打／教学演示，结束时接回。四槽数组不会因单打或战败返回清零，
  也不进入 `SaveState`；行动选择和脚本写入仍由战斗模块负责。
  `live_battle_learn` 的确认请求先启动当前战斗调色板淡出，完成后才将 CB2
  交给摘要；`battle_reshow_game` 为单打／双打复用资源重建，等硬件淡入结束
  再提交选择。提交后由同一学招所有者完成原作结果文字与等待，再恢复战斗脚本；
  期间仍运行战斗 CB2。绘制只读取已发布的 BG／OBJ 淡出系数，不推进学招或战斗时钟。
- `script_special_dispatch` 负责 `special`/`specialvar` 的分发；准入、原生/旧
  脚本优先级、Continue/Wait/Done 与剧情恢复时机仍由原有剧情所有者控制。
- `field_party_return::FieldReturn` 持有场地重建；普通队伍、育成屋、商店、注册道具
  使用各自的回调语义。不能一律 ContinueScript、重播地图音乐或重开 START。
  Easy Chat 的 ContinueScript 是共享任务池中的优先级10任务，等待天气门禁后
  明确完成；该返回路径不重播地图音乐，天气仍由既有 FieldReturn 状态推进。
  奖状在设计师室使用 ExitNonDoor：重播地图音乐，冻结对象后等待天气淡入，
  再解冻、解锁；不启用旧 waitstate，也不以奖状窗口或任务消失推断返回成功。
- 三角岩石 special 只创建任务，原 waitstate 停机。优先级8等待任务先于移动80
  观察效果活动位；移动的最后一步清除此位后，下个任务回调才启用脚本，再下个
  ScriptContext 才继续字节码。岩石或任务缺失不等于完成，最终唤醒也不内联续跑剧情。
- `bag_navigation` 只共享口袋、行号、滚动与 bagOpen。返回回调、location、
  GIVE 来源属于各业务所有者；这些导航记忆不写入 `SaveState`。

## 各功能容易被破坏的边界

| 功能 | 必须保持的归属与顺序 |
| --- | --- |
| 普通背包/TM/树果袋 | 普通 START 与注册 SELECT 保留不同返回来源；活动树果袋的输入就绪不等于外层列表 ready。USE/GIVE 交接精灵与导航状态，返回由原生装载发布 |
| 用药/PP/糖果/进化石 | 使用检查、选人、动画、提交和返回由道具事务控制；消耗、Quest Log 与学招按各自原作提交点执行，不能统一提前到按下 A 时 |
| 圣灰 | 持有遍历、HP/文字等待和最终单次消耗；不改成普通选人或 PSA 动画路径 |
| 机器教学 | `field_tutor_game` 持有场景与队伍快照；空槽写入、替换写入及 B 跳过分别保留原回调时机 |
| 剧情选人 | `party_choose_game` 的 Single／Relearner 用途承接 `ChoosePartyMon`／`ChooseMonForMoveRelearner`。优先级10场地任务等淡出后才交给共享 Party 载入，期间场地任务与精灵仍运行，BG／OBJ和窗口按各自已发布调色板绘制。选择直接写槽号，回忆另写可学招式数；取消写7，蛋的拒绝由调用方剧情负责。`FieldReturn::step_party` 完成后才恢复剧情；保留的 StartMenu 不再消费这些入口的按键 |
| 招式回忆 | `learn_move/flow` 保留原 `learn_move.c` 状态与服务调用顺序；`game/move_relearner/native` 持有入口场地任务、列表位置、文字、窗口发布、淡入淡出及摘要交接。`learn_move/list` 复用 `BagPosition`，`MailMessage` 播放原始控制码；共享 Summary 只返回槽位，回忆控制器在返回淡入结束后改招式。退出经 `FieldReturn::step` 恢复原剧情，由剧情收费。手写内容的旧入口留在 `game/move_relearner`，不再承担原剧情 special |
| 遗忘招式 | `game/move_deleter` 拥有原 `SelectMoveDeleterMove` 的 Summary／返回场地回调。Summary 接受选择当帧写 VAR8005，退出完成后执行 `CB2_ReturnToField` 再经共享 `FieldReturn` 重建。此入口没有 waitstate，special 后的 fadescreen 同帧执行，返回场地时先轮询真实调色板，再运行 ContinueScript／文字任务及天气；不得改成菜单消失就恢复剧情。确认、删除、PP Up 移位及音效由原剧情 special 与 data `Mon` 承担 |
| 教学电视 | 背包入口由 `party_bag_field` 的真实列表／操作框交接，返回重建背包并保留选行及地图对象；SELECT 返回场地才重建对象与恢复脚本。演示使用私有队伍／背包／登记副本，不改玩家存档负载 |
| 育成屋 | 五号道路单槽与四之岛双槽分别存档和计步；DayCareMail 随寄存槽保存，寄存释放队伍邮件槽，取回复用原生分配器。`party_choose_game` 以 Daycare 用途接入共享 Party 载入、STORE／SUMMARY／CANCEL、摘要重建及 `FieldReturn::step_party`。STORE 在确认时写所选槽，取消写原作槽7；场地重建及淡入后才恢复脚本，寄存、取回和扣费不能提前到选人时提交。四之岛领回列表由 `game/daycare_level_menu` 持有窗口和输入状态，接入共享优先级0／3任务；复用列表按键规则，以VBlank发布窗口，关闭任务才恢复原脚本。`BreedingState` 持久化待领蛋的低半性格值和孵化计步，领取时才生成完整个体；原脚本拥有待领旗标的清除，旧档已生成的蛋保留身份 |
| 孵化 | 计步只登记待孵槽及游戏统计，由原 `EventScript_EggHatch` 显示 Huh? 并锁定场地。优先级10任务等待淡出，九步载入的状态4调用 data `hatching` 重建个体、保存继承字段、消耗原作两次随机IV并登记图鉴。演出依次等待真实调色板、叫声任务、曲终任务及打印器。命名复用 `naming_screen`：OK 后先写命名缓冲，淡出结束后的返回回调才改队伍昵称。`FieldReturn` 重建场地并恢复同一脚本，由 `releaseall` 交还控制 |
| 商店 | `shop_field` 接 `pokemart` 的停机与优先级8入口／交接／返回文字任务，只有退出任务恢复调用者；文字结束后创建菜单再销毁旧任务，新任务沿真实任务链读取当帧 NEW 键。BUY、原生 Bag SELL 和场地重建拥有各自回调，不能额外运行底下的场地帧；`shop_buy_viewport` 自有地图快照/展示对象，`shop_buy_list` 与 `shop_sell_windows` 按原作 VBlank 边界推迟滚动箭头与数量／确认窗口发布，`shop_video` 区分 CPU 与已发布调色板，黑屏后才交给返回场地 |
| 宝可梦中心扶梯 | `game/escalator` 持有上下楼出场与入场阶段、3 阶段 `Task_DrawEscalator` 背景元图块覆写及角色 `x2/y2` 正弦偏移。踏上 `0x6A`／`0x6B` 图块先锁定输入并完成斜向滑出与淡黑，经 12 帧 `OutLoadMap` 切图后再执行目标楼层斜向滑入与淡入；期间暂停野生遇敌与无关场地移动，绘制仅读取当前阶段图块覆写及独立 BG／OBJ 淡变快照 |
| 场地电脑与大木评价 | `EventScript_PC` 拥有开关机、前置门禁、选择分支和 HELP 恢复；`pc_field` 的服务 special 内联返回，后续 waitstate 停机，仅服务退出回调恢复调用者。窗口缺失不代表完成。名人堂返回选择先写结果，再交原脚本恢复 HELP 和分支；图鉴评价 special 使用共享场地打印器，文字结束、奖励音乐和按键等待由原脚本分别推进 |
| 问卷与训练家资料 | `easy_chat_field` 保留原作 special 内联返回和后续 fadescreen 的轮询，编辑期间暂停场地回调；退出先执行保存的返回回调，再重建场地，脚本先于 ContinueScript 任务及天气推进。提交和口令判断分别读取原作已保存缓冲与编辑缓冲，取消不能混淆两者。资料读回复用原生词 ID 转换与自动滚动场地打印器，读档清除临时编辑所有者 |
| 场地绘制 | 图块/精灵/文字分别负责合成，保留胜出像素的 BG/OBJ 归属与对应淡入系数 |
| 文字系统 | 共享原作文字旗标按原调用点更新，地图初始化重置，释放某个窗口不隐式清除；不得改成全局线程变量或存档字段 |
| 脚本图片框 | `field_picture_game` 拥有宝可梦／博物馆图片资源，使用共享 FieldTasks 的两个优先级80任务、64槽精灵池、原生 4bpp BG0 窗口与图块表（`STD_WINDOW_BASE_TILE_NUM` 调色板14边框 + 调色板15内部图块）以及 16 槽 RGB555 OBJ 调色板库（博物馆化石固定槽13，宝可梦按物种标签动态分配并随精灵释放）。关闭先释放精灵与动态OBJ调色板标签，再清空BG0窗口图块表；`hidemonpic` 等待任务退出，成功轮询后的下一次脚本调用才继续，博物馆关闭不等待。CPU资源、待发布OAM／BG0图块表和VBlank可见状态分开，绘制只读且按 BG／OBJ 各自淡入系数合成。`ScrCmd_showmonpic` 在显示服务返回后调用 `PlayCry_Script`，包括已有图片拒绝重开时；直接显示服务和博物馆图片不自行发声 |
| 名人记录器/HELP | 主任务、CPU 窗口、VBlank 发布和全局 DMA 分开；HELP 暂停主回调仍可能有待传输数据，退出必须交接剩余视频资源 |
| 治疗 | 任务阶段与精灵回调按原顺序运行，任务完成不等于效果精灵立即销毁 |
| 轮船离港 | `game/ss_anne_scene` 持有调用者，优先级8共享任务持有原作16位计数，依次执行等待、离港、收尾回调。special 内联返回，`waitstate` 停机，收尾任务明确恢复调用者，下一次 ScriptContext 才继续；尾流／烟雾由共享精灵池独立推进 |
| 战败 | `whiteout/recovery` 持有原生文字窗口；确认后由 `whiteout` 接恢复地点、淡入与治疗脚本，不能按 Unicode 字数定时关闭 |
| OPTION 战斗风格 | `battle/options` 在关闭淡出结束后交付设置，`start_menu_frame` 接回；`SaveState`／`save_state` 保存 SHIFT／SET，旧存档默认 SHIFT。普通训练家与 Trainer Tower 的单打准入读取该设置 |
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

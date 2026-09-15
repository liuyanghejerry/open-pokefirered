# M578 — 挡路榜第三批 + 审计口径重算

两件事：① 把挡路榜第三批（金钱/代币框、item 族、`warp`、门动画、`goto_if_defeated`、
`setobjectxyperm` 与三个 no-op special）做掉，**runnable 1190 → 1207**；
② 把 `docs/FIDELITY_AUDIT.md` 里早就修好却还挂着 ❌ 的 §5 行逐行复核、§0 的过期
数字按 M565–M578 的实测重算（口径写明）、§7 的过时结论改掉。

## 一、数字（`scripts/verify_script_coverage.py` 实跑）

| 指标 | 前（M577） | 后（M578） |
|---|---|---|
| runnable 对象脚本 | 1190 | **1207**（+17） |
| 支持的命令 | 101 | **122**（+21） |
| 认的 special 名字 | 37 | **40**（+3，全 no-op） |
| runnable 脚本能引到的台词 | 1341 | **1430**（+89） |
| 非 runnable | 60 | **43** |
| 只差 `special` 名字的脚本 | 21 | **28** |
| 未实现的 special 名字 | ~97 | **97** |
| 测试 | app 1022 + data 270 = 1292 | app **1029** + data 270 = **1299** |

## 二、命令第三批（21 个）

- **item 族**：`checkitem`（`CheckBagHasItem`，宏的 quantity 缺省 1）、
  `msgreceiveditem`（宏 → `Std_ReceivedItem`：`textcolor` + fanfare + 收到那行 +
  `putitemaway` 的第二行；端口把 fanfare 与收到那行都做了，第二行折进 notes）、
  `putitemaway`（`Std_PutItemAway` 的"放进 BAG 的哪个口袋"那行；`{STR_VAR_2}` =
  复数道具名、`{STR_VAR_3}` = 口袋名，端口按 `bufferitemnameplural`/口袋
  `STDSTRING_*_POCKET` 填）。
- **金钱六连**：`addmoney`/`removemoney`/`checkmoney`（`src/scrcmd.c:1798-1826`；
  第二个字节是**忽略位**，非零就什么都不做）、`showmoneybox`/`hidemoneybox`/
  `updatemoneybox`（`DrawMoneyBox`：窗口在 `(x+1, y+1)`、8×3 格；端口复用商店那块
  64×24 面板，`updatemoneybox` 是"端口每帧画活钱"的那一半）。
- **代币箱三连**：`showcoinsbox`/`hidecoinsbox`/`updatecoinsbox`
  （`ShowCoinsWindow` 同一几何，端口复用 `draw_coins_box`）。
- **`warp` / `warpsilent`**（`:719-732`）：`SetWarpDestination` + `DoWarp`。抽取器
  留下的是 `formatwarp` 的 `MAP_*`（如 `warp MAP_LAVENDER_TOWN_VOLUNTEER_POKEMON_HOUSE,
  4, 7`），所以新增 `GameMap::name_of_map_id`（`assets/maps/index.json` 的 `map_id`
  → 名字）再 `enter_map`。
- **门动画三连**：`opendoor`/`closedoor`（`:2119-2140` → `FieldAnimateDoorOpen/Close`
  + `GetDoorSoundEffect`）、`waitdooranim`（`:2150-2154` → 等动画任务结束）。端口的
  `SceneDoor` 跑的是同一张 16 帧表；**脚本这道门 hold 在末帧**（原作把门的 metatile
  留在开着的状态），于是 `SceneDoor` 加 `hold` 字段——番剧（M564 的夺冠过场）那两扇
  门照旧一次性，行为不变。
- **训练家两连**：`goto_if_defeated`/`goto_if_not_defeated`（宏 =
  `checktrainerflag` + `goto_if TRUE`，见 `asm/macros/event.inc:1745-1752`；端口按
  `FLAG_DEFEATED_*` 判，同 `has_flag` 那条既有映射）。
- **`setobjectxyperm`**（`:1084-1093`）：`SetObjEventTemplateCoords` —— 端口把模板
  坐标记在 NPC 的 `home`（`copyobjectxytoperm` 的对称面）。

## 三、special 第三批（3 个，全是 no-op，依据写死）

- **`CloseLink`**（`src/link.c:419`）：拆联机连接。端口**没有联机**（没有线缆/
  无线传输层），它要拆的状态不存在 → no-op；脚本后续（把联机房间的服务员传走）
  照跑。
- **`HelpSystem_Enable` / `HelpSystem_Disable`**（`src/help_system.c:1905-1917`）：
  FRLG 的 L/R 帮助系统开关（`gHelpSystemEnabled` + R 键切换门）。端口没有帮助系统，
  这两个标志没有可驱动的对象 → no-op。

**没做（如实记）**：`ttower_getspeech` / `ttower_getchallengetype` /
`ttower_getbeatchallenge` 一族（4 条脚本）——这些宏（`asm/macros/trainer_tower.inc`）
展开成 `setvar` + `special CallTrainerTowerFunc`，而那是 `sTrainerTowerFunctions` 的
**整张函数表**（初始化楼层/对手台词/开战/计时/状态/奖品/双打资格…）。端口的
`firered-data::trainer_tower` 只有**无头挑战核心**（八层 × 四模式的数据 + 挑战状态），
没有接函数表，也没有把楼层的 NPC 摆进塔里，所以这批脚本仍留在非 runnable 集里。

## 四、剩余挡路 top10（下一刀清单）

做完这批剩 **43** 条非 runnable，按脚本条数：

| # | 挡路的命令 / special | 条数 |
|---|---|---|
| 1 | `ttower_getspeech` 一族（训练家塔播音，见上） | 4 |
| 2 | `hideobjectat` | 3 |
| 3 | `seteventmon` | 2 |
| 4 | `messageautoscroll` | 2 |
| 5 | `ttower_getchallengetype` | 2 |
| 6 | `trywondercardscript`（神秘礼物卡片，联机） | 1 |
| 7 | `savebgm` / `fadeoutbgm`（BGM 存取） | 1 + 1 |
| 8 | `setwarp` / `warpspinenter` | 1 + 1 |
| 9 | `giveegg` | 1 |
| 10 | `ttower_giveprize` / `ttower_getownerstate`… | 1 + 1 |

special 侧（只差它的脚本）：`ListMenu` **2**（Saffron 电梯的楼层表 + 徽章表）、
`Field_AskSaveTheGame` 4（只差它 1）、`IsWirelessAdapterConnected` 3、
`IsBadEggInParty`/`SetCableClubWarp`/`SavePlayerParty`/`DoesPartyHaveEnigmaBerry`/
`TryJoinLinkGroup` 各 2；**只差 special 的脚本 28 条**，`special` 名字还缺 **97 个**。

## 五、审计 §5 逐行复核（M578）

**十行由 ❌/⚠️ 改判 ✅，每行都带可复跑的测试/回归场景**：

| 行 | 原判 | 证据 |
|---|---|---|
| 海边小屋 Bill | ❌ 空房间、船票断链 | `game::tests::bill_hands_over_the_ss_ticket`（宝可梦形态 → 同意 → 细胞分离装置 → 人类 BILL 出现 → S.S. TICKET 到手） |
| S.S. Anne / CUT | ⚠️ 船票闸口死代码 | `vermilion_ticket_check`（无票被挡+推回 / 有票放行）+ `ssanne_captain_teaches_cut`（上船→走廊→对手→船长→HM01→学 CUT） |
| 枯叶道馆 | ❌ 封死 | 回归场景 `vermilion-gym-trash-can-puzzle`（12 次真按键解开） |
| 园长家 HM04 | ❌ 怪力断链 | 回归场景 `warden-hm04-gold-teeth-chain` + `additem_and_removeitem_move_the_bag_and_report` |
| 12-15 号路 | ⚠️ 两只卡比兽死 NPC | `snorlax_wakes_to_the_flute`；M577 起 `Route12/16_EventScript_Snorlax` 也在 runnable 集里 |
| 红莲道馆 | ❌ 封死 | 回归场景 `cinnabar-gym-quiz-door` |
| 常磐道馆 + Giovanni | ⚠️ 不可达 | 回归场景 `league-endgame-ladder`（七徽章 → 常磐道馆门开 → GIOVANNI → 八枚） |
| 冠军之路 / 联盟 / 四天王 / 名人堂 / 滚屏 | ⚠️ 不可达 | `league-endgame-ladder`（冠军 → 名人堂）+ `credits-cutscene`（滚字幕 → `skip_credits`） |
| 五岛仓库→蓝宝石 | ❌ 封死 | `dotted_hole_sapphire_and_warehouse_door`（六岛 Ruin Valley 的 CUT 门 → Dotted Hole → 小偷给口令 → 仓库门开）+ `warehouse_sapphire_and_move_tutor` |
| 七之岛 6-7 | ❌ 渡轮网只到五岛 | **M578 新增** `the_sevii_ferries_reach_six_and_seven_island`（Five Island → OTHER 页 → Six Island → Seven Island，落 `sSeag` 的坞口）；三神岛走 Vermilion 的 MYSTIC/AURORA 票闸（`story_warp_refusal`） |

**保留 ❌ 的一行**：**训练家塔**。理由（写进表里）：端口的
`firered-data::trainer_tower` 只是无头挑战核心，它自己的模块文档就写着
"Map/NPC wiring (placing the floor trainers in the tower rooms) is a follow-up"；
上塔的脚本卡在 `ttower_getspeech` 一族（`special CallTrainerTowerFunc` 的整张函数表），
**没有任何测试或回归场景能把玩家走到塔里**——所以不改判，也不凭空写 ✅。

## 六、审计 §0 四行重算（口径写明）

| 行 | 新写法 | 口径 |
|---|---|---|
| 文本 | 语料 **4445** 条可打印台词 | `assets/text/lines.json`（`data/**/*.inc` 的全部文本标签）；`verify_story_text.py` 192 行 0 diff、注错 3/3；对象脚本能引到 **1430** 条；招式说明 354 / 道具说明 375 仍在 `src/strings.c`（未进语料）——旧行的"覆盖率仅 38.6%"没有可复现的口径，换成这两个实测数 |
| 剧情脚本 | **对象脚本 runnable 1207/1250（96.6%）** | 口径一 = 对象脚本（`objects.json`，每条命令都被执行器认账才接管；122 命令 / 40 special 名字 / 0 problems / 注错 3/3）；口径二 = 台词 1430/4445；手写回退 91 条；历史口径（M519 的手写标签 97 vs 资产 1741、可达图 70.9%）保留作对照 |
| 单打 | **~80% → ~85%** | M569 的回合末顺序两张表（`battle_util.c:451-463` + `:722-741` + `:1063`）与三条勘误（HIDDEN_POWER 按个体值、Spikes 跳飞行/浮游、奇迹守护 `&& power`）此前没进这一行 |
| 双打 | 行尾补 M569/M570 | 回合末顺序与单打共用两张表；状态招空转 M570 收口 **0/138** |

§7 的第 14 条（"通用脚本解释器是唯一现实路径"）改成 **已落地**（M565 起的线性执行器，
M578 口径 1207/1250），P3 从"结构性大工程"变成"逐族补命令"。

## 七、测试（+7 条，其中 1 条既有断言按支持面改写）

| 测试 | 打什么 |
|---|---|
| `the_money_and_coin_boxes_ride_the_script` | 代币台：`showmoneybox 0, 0` / `showcoinsbox 0, 5` 的框位置、`checkmoney` 通过/不足两支、`addcoins`+`removemoney` 的成对不变式、`hide*` 收摊 |
| `checkitem_and_msgreceiveditem_hand_over_the_old_rod` | 枯叶钓竿老人：进包 + 收到那行 + `MUS_LEVEL_UP` + 旗标 |
| `the_warp_command_moves_the_player_to_the_named_map` | 富士老人：`warp MAP_…, 4, 7` → 志愿者之家 (4,7) |
| `the_door_commands_animate_and_hold` | `opendoor` 开 + hold 末帧；`closedoor` 反向 |
| `goto_if_defeated_reads_the_trainer_flags` | 华蓝的火箭队员：没打赢 / 打赢两支台词不同 |
| `setobjectxyperm_and_the_no_op_specials_let_the_script_run_on` | `setobjectxyperm` + `CloseLink`/`HelpSystem_Enable`/`HelpSystem_Disable`：脚本跑完、世界没变 |
| `the_sevii_ferries_reach_six_and_seven_island` | **审计证据**：Five → OTHER 页 → Six → Seven（`sSeag` 坞口） |
| `an_unsupported_command_falls_back_whole`（**改写**） | 例子从 `warp` 换成训练家塔的 `ttower_*`；data 侧同名测试与 `--calibrate` 的注入故障同步 |

**test-only 语句注入**：`stub_stmt` + `run_stmt_stub`（`#[cfg(test)]`）——把一个合成
语句塞进执行器的真 dispatch（run 站在 `EventScript_ReleaseEnd` 上，后面只有
`release`/`end`），这样"脚本还到不了"的命令（`setobjectxyperm`、三个 no-op special）
也能被真路径测到；生产路径不设它。

## 八、三电池

`HEAD = cf55c34`（引擎代码 + 审计那一块提交）上先 `rm -rf` 输出目录再全跑，原始输出进
`battery.log`，报告抄进本目录（`engine_commit` 因此都是 `cf55c34`）：

- 内容回归 **21/21** 全过（`content_report.json`）。
- playthrough **m01–m05** 全过（`playthrough_report.json`）。
- visual oracle **19 场景全过**：18 × 0px + `summary_flip` 26px（0.0677%，带排除带），
  校准 **3/3**（`visual_report.json`）。
- 两个审计脚本同轮重跑：`verify_script_coverage.py`（**1207 runnable / 122 命令** /
  1430 台词 / 0 problems）+ `--calibrate` **3/3**、`verify_story_text.py`（192 行
  两层 0 diff）。
- 插曲：`--calibrate` 的第一个注入故障还是 M577 换上的 `warp`——本轮把 `warp` 实现掉
  之后它自己那条保护断言先炸（"calibration fault 1 must be an unsupported command"，
  正是它该有的行为）；已改成 `ttower_getspeech`，这一份归档是改完后重跑的。

## 九、仍未做

- 43 条非 runnable（上表 top10）；`special` 名字 97 个；只差 special 的脚本 28 条。
- `msgreceiveditem` 的**第二个框**（`Std_PutItemAway` 的"放进 BAG 的哪个口袋"）在
  端口里折掉了：fanfare 与收到那行都做了，但那次 `putitemaway` 的独立 msgbox 没有
  排进同一次对话（端口的 `Dialogue` 一次一框；`putitemaway` 命令本身是实现了的，
  单独调用会出那一行）。记在此处，避免当成"完全对齐"。
- `ttower_*`（训练家塔函数表 + 楼层 NPC 摆放）整块没做。
- §5 里我**没能证**的行只有训练家塔那一行（已写明理由）；其余各行的证据都是
  M578 这棵树上可复跑的测试或回归场景。

## 主代理复跑（推送前）

三份报告由主代理在**推送前 HEAD `b00dba6`** 上重跑并覆盖（`engine_commit` 现即该
提交）：content **21/21**、playthrough **m01–m05**、visual **19 场景**（18×0px +
`summary_flip` 26px）+ **校准 3/3**；另跑 `cargo test -p firered-app` **1029 通过 /
0 失败**、`-p firered-data` **270 通过**、`verify_script_coverage.py`
**1207 runnable / 122 命令 / 0 problems + 注错 3/3**、`verify_story_text.py`
**192 行两相位 0 diff**；并单独复跑了 §5 复核新增的
`the_sevii_ferries_reach_six_and_seven_island`（通过，七岛渡轮那条 ❌→✅ 有真证据）。

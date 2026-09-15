# M577 — 挡路榜清扫第二批（命令长尾 + special 第二批）

M576 之后非 runnable 的对象脚本剩 **100** 条，挡路集中在两族：命令长尾
（`goto_if_lt`、`givemon`、`getpartysize`、`additem`/`removeitem`、`setmetatile`、
代币三连、`showmonpic`/`hidemonpic`…）与 special 第二批（昵称族、粉丝俱乐部三连、
PC 箱子族、传说战、地图重画）。这轮两族都做，`DrawWholeMapView` 按 no-op 实现
（有依据）。

## 一、数字（`scripts/verify_script_coverage.py` 实跑）

| 指标 | 前（M576） | 后（M577） |
|---|---|---|
| runnable 对象脚本 | 1150 | **1190**（+40） |
| 支持的命令 | 86 | **101**（+15） |
| 认的 special 名字 | 24 | **37**（+13） |
| runnable 脚本能引到的台词 | 1190 | **1341**（+151） |
| 非 runnable | 100 | **60** |
| 只差 `special` 名字的脚本 | 30 | **21** |
| 测试 | app 1011 + data 270 = 1281 | app **1022** + data 270 = **1292** |

## 二、命令长尾（15 个）

- **`goto_if_lt` / `goto_if_gt`**：`trycompare` 的 0/2 号算子
  （`asm/macros/event.inc:1669-1687`），比较按无符号 16 位。
- **`givemon SPECIES, level[, item]`** → `ScriptGiveMon`
  （`src/script_pokemon_util.c:48-73`）：玩家 OT 建怪、`GiveMonToPlayer`
  （`src/pokemon.c:3686-3706`，队伍第一个空位）→ 满员走 `SendMonToPC`
  （`:3708-3741`：从当前箱起找空槽、绕一圈、都满就 `MON_CANT_GIVE`），
  答案 `MON_GIVEN_TO_PARTY`(0)/`MON_GIVEN_TO_PC`(1)/`MON_CANT_GIVE`(2) 进
  `VAR_RESULT`；送出去的怪记 seen+caught，PC 的箱位写
  `VAR_PC_BOX_TO_SEND_MON`/`VAR_MON_BOX_ID`/`VAR_MON_BOX_POS`，
  `FLAG_SHOWN_BOX_WAS_FULL_MESSAGE` 照原作在换箱时清掉。
- **`getpartysize`**（`ScrCmd_getpartysize`）。
- **`additem` / `removeitem`**（`:463-481`）：`AddBagItem` / `RemoveBagItem`
  （`src/item.c:201-300`——**单堆要够**，不是跨堆凑）；宏的 `quantity` 缺省 1
  （`asm/macros/event.inc:522-534`）；答复进 `VAR_RESULT`。
- **`setmonmove`**（`:1767-1774`）：槽位越界用最后一只（`ScriptSetMonMoveSlot`）。
- **`setmetatile x, y, id, impassable`**（`:2103-2115`）：id 换、**elevation 字段保留**
  （`MapGridSetMetatileIdAt`，`src/fieldmap.c:401-409`）、`impassable` 立两个碰撞位。
- **`checkcoins VAR` / `addcoins N` / `removecoins N`**（`:2197-2224`）：
  `AddCoins`/`RemoveCoins`（`src/coins.c:21-49`）+ `MAX_COINS` 9999；**答复是反的**
  ——`VAR_RESULT = FALSE` 才是成功。
- **`showmonpic SPECIES, x, y` / `hidemonpic`**（`:1520-1542` →
  `ScriptMenu_ShowPokemonPic`，`src/script_menu.c:1065-1080`）：(x, y) 的 8×8 窗口
  + 64×64 立绘 + `PlayCry_Script`；`hidemonpic` 收摊（原作等自己的淡出，端口直接收）。
- **`getplayerxy x_var, y_var`**（`asm/macros/event.inc:509-512`）与
  **`fadedefaultbgm`**（`ScrCmd_fadedefaultbgm`，`src/scrcmd.c:939-945` →
  `Overworld_ChangeMusicToDefault`）。

## 三、special 第二批（13 个）

- **`ChangePokemonNickname` / `ChangeBoxPokemonNickname`**
  （`src/field_specials.c:1626-1666`）：命名屏（`NameEntry::new_nickname`，端口既有）
  作为 `ScriptOverlay::Naming`；确认后写回 `MON_DATA_NICKNAME` /
  `SetBoxMonNickAt` 的等价物，`STR_VAR_3` = 旧名、`STR_VAR_2` = 屏里的缓冲。
- **`DrawWholeMapView` — no-op**。依据：`src/field_camera.c:93-97` 把地图网格重画进
  相机的 BG 缓冲（ROM 在 `setmetatile` 之后需要它才看得见改块）；端口每帧都从
  地图网格画整屏，改块立即生效，所以这个调用没有可做的事。
- **粉丝俱乐部三连**：`Script_IsFanClubMemberFanOfPlayer`（`VAR_0x8004` 那一位，
  `trainer_fan_club.c:213-221`）、`Script_BufferFanClubTrainerName`（`:240-310`；
  端口没有联机战绩 → 走 NPC 名分支：劲敌 / LT. SURGE（成员 5）/ KOGA（成员 7））、
  `Script_GetNumFansOfPlayerInTrainerFanClub`（`:175-187`）——都读端口既有的
  `VAR_FANCLUB_FAN_COUNTER` 位域（`firered-data::fan_club`）。
- **`ShouldShowBoxWasFullMessage`**（`field_specials.c:1985-1995`）：当前箱 ≠ 目标箱
  且标志未立 → 立标志并答 TRUE。
- **`GetPCBoxToSendMon`**（`:1980-1983`）：`VAR_PC_BOX_TO_SEND_MON` 的值。
- **`StartLegendaryBattle`**（`src/battle_setup.c:349-373`）：用 `setwildbattle` 存下的
  怪开一场野生战，BGM 按物种选（超梦 `MUS_VS_MEWTWO`、代欧奇希斯 `MUS_VS_DEOXYS`、
  三鸟/洛奇亚/凤王 `MUS_VS_LEGEND`、其余 `MUS_RS_VS_TRAINER`）。
- **`IsNationalPokedexEnabled`**（`src/event_data.c:107-115`）：`VAR_NATIONAL_DEX ==
  0x6258` 且 `FLAG_SYS_NATIONAL_DEX`。
- **`GetPokedexCount`**（`src/prof_pc.c:23-35`）：`VAR_0x8004` 选关都(1-151)/全国
  (1-386)，seen 进 `VAR_0x8005`、caught 进 `VAR_0x8006`，返回值是
  `IsNationalPokedexEnabled()`。
- **`CountPartyNonEggMons`**（`src/pokemon_storage_system_menu.c:141-153`）、
  **`DoesPlayerPartyContainSpecies`**（`field_specials.c:1767-1777`，
  `VAR_0x8004` 是物种号、蛋也算）、**`CalculatePlayerPartyCount`**（`src/pokemon.c:
  3743-3752`）。

## 四、抽取器的三处口径

1. **`.equ` / `.set`**：汇编器按文件解（`PLAYER_STARTER_SPECIES` = `VAR_TEMP_2`、
   `DID_CHANSEY_DANCE` = `FLAG_TEMP_2` 等约 40 个），抽取器照做——以前这些名字原样
   进资产，端口按"未知变量 = 0"读。
2. **算术折叠**：`(MAX_COINS + 1) - 10`、`(NUM_TRAINER_FAN_CLUB_MEMBERS - 1)`
   这类表达式按汇编器求值。
3. **`METATILE_*`**：`include/constants/metatile_labels.h` 进常量池（联盟门那道
   `setmetatile 6, 1, 654, 1` 的 654 就是这么来的）。

另外 `token_value`（运行时）认 `SPECIES_*`（脚本把物种号塞进变量再交给
`givemon`/`bufferspeciesname`）与 `FANCLUB_MEMBER1..8` /
`NUM_TRAINER_FAN_CLUB_MEMBERS`。

## 五、测试（+11 条，其中 1 条既有断言按支持面改写）

| 测试 | 打什么 |
|---|---|
| `the_dex_count_and_goto_if_lt_route_the_aides_gift` | Route 10 助手：图鉴 0 种 → "Uh-oh" 短欠行；20 种 → 不变之石入包 + 旗标 |
| `givemon_fills_the_party_then_overflows_into_the_box` | Eevee 球：有空位进队伍（Lv25、图鉴登记）；满员进 PC 箱 + 三个箱位变量 |
| `the_box_nickname_screen_renames_the_boxed_mon` | 满员路径的命名屏：打 H + END → 箱子里的 Eevee 改名并持久 |
| `additem_and_removeitem_move_the_bag_and_report` | Route 1 的试用品（+1）与富士老人的金牙（-1 换 HM04） |
| `setmetatile_rewrites_the_block_and_draw_whole_map_view_is_a_no_op` | 联盟四天王的门：`setmetatile` 改块 + 碰撞位，脚本走过 `DrawWholeMapView` |
| `showmonpic_shows_a_pic_box_and_hidemonpic_takes_it_away` | 道场：展示框出现在脚本的 (10, 3)，NO 之后收走 |
| `the_fan_club_members_read_the_ports_fan_flags` | 粉丝俱乐部：成员 7 是粉丝 → "only fan" 行 + 名字缓冲 KOGA；非粉丝 → 另一支 |
| `start_legendary_battle_really_starts_the_battle` | 超梦：Lv70 开战 + `MUS_VS_MEWTWO` |
| `getplayerxy_steers_the_biker_scene` | 三岛机车党：x ≥ 9 转左、x < 9 转上（读两个变量） |
| `the_coin_commands_guard_and_change_the_purse` | 游戏城那个人：`checkcoins` 读数、`addcoins 10` 反向答复、9990 的守卫行 |
| `is_national_pokedex_enabled_reads_the_magic_pair` | 联盟门卫：默认关；魔数对 + 旗帜齐了才开 |
| `an_unsupported_command_falls_back_whole`（**改写**） | 例子从 `givemon` 换成 `warp` 的富士老人（`warp` 各版本语义不同，尚未实现） |

## 六、三电池

`HEAD = 99a369e`（引擎代码那一块提交）上先 `rm -rf` 输出目录再全跑，原始输出进
`battery.log`，报告抄进本目录（`engine_commit` 因此都是 `99a369e`）：

- 内容回归 **21/21** 全过（`content_report.json`）。
- playthrough **m01–m05** 全过（`playthrough_report.json`）。
- visual oracle **19 场景全过**：18 × 0px + `summary_flip` 26px（0.0677%，带排除带），
  校准 **3/3**（`visual_report.json`）。
- 两个审计脚本同轮重跑：`verify_script_coverage.py`（**1190 runnable / 101 命令** /
  1341 台词 / 0 problems）+ `--calibrate` **3/3**、`verify_story_text.py`（192 行
  两层 0 diff）。
- 插曲：第一次跑的时候 `route1-clerk-sample-potion` 报了一次
  `ConnectionRefusedError`（调试服务器的连接，单跑与重跑都 21/21）——记在这里，
  这一份归档是干净的那次。

## 七、仍未做（下一刀清单）

做完两族后剩 **60** 条非 runnable，最挡路的 top10（按脚本条数）：

| # | 挡路的命令 / special | 条数 |
|---|---|---|
| 1 | `checkitem` | 5 |
| 2 | `msgreceiveditem` | 5 |
| 3 | `warp`（各版本语义不同，端口没有脚本内 warp） | 5 |
| 4 | `showmoneybox` / `hidemoneybox`（金钱框） | 4 + 4 |
| 5 | `showcoinsbox` / `hidecoinsbox` / `updatecoinsbox`（代币框） | 4 + 4 + 4 |
| 6 | `goto_if_defeated` | 4 |
| 7 | `ttower_getspeech` / `ttower_getbeatchallenge`（训练家塔播音） | 4 / 1 |
| 8 | `updatemoneybox` | 3 |
| 9 | `waitdooranim` / `opendoor` / `closedoor`（门的动画） | 3 + 3 + 2 |
| 10 | `ListMenu`（special，2 条且只差它） | 2 |

另：只差 special 的脚本 21 条（`ListMenu` 2、`GetPokedexCount` 已做…余下多为
联机/帮助系统族：`Field_AskSaveTheGame` 4、`CloseLink`/`HelpSystem_*`/
`IsWirelessAdapterConnected` 各 3）；`special` 名字还缺 **100 个**；
粉丝俱乐部/PC 箱子的**界面**仍未建模（只有状态与数据）；渡船/交易场景的
简化同 M576 记的。

## 主代理复跑（推送前）

三份报告由主代理在**推送前 HEAD `be88340`** 上重跑并覆盖（`engine_commit` 现即该
提交）：content **21/21**、playthrough **m01–m05**、visual **19 场景**（18×0px +
`summary_flip` 26px）+ **校准 3/3**；另跑 `cargo test -p firered-app` **1022 通过 /
0 失败**、`-p firered-data` **270 通过**、`verify_script_coverage.py`
**1190 runnable / 101 命令 / 0 problems + 注错 3/3**、`verify_story_text.py`
**192 行两相位 0 diff**。

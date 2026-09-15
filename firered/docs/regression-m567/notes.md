# M567 — 通用对象显隐系统（旗标驱动的在场）

`docs/FIDELITY_AUDIT.md` §3.5 记的结构缺口是"**引擎没有对象显隐系统**"：资产里
**1648** 个对象事件有 **605** 个（36%）带非零 `flag`（**320** 个唯一旗标），而端口
只有一串手写 if 加 `hidden:FLAG_*` 约定。这轮把数据、旗标层与生成规则补齐，并把
那串 if 换成一条规则。

## 一、数字

| 指标 | 数字 |
|---|---|
| 资产里的对象事件 | **1648** |
| 带非零 `flag` 的对象 | **605**（36%），**320** 个唯一旗标（其中 **187** 个对象带 `FLAG_TEMP_*`，20 个不同 TEMP 旗标） |
| `assets/flags.json` 的名字表 | **1469** 个 `FLAG_*`（`include/constants/flags.h` 逐行求值，无重名同值） |
| 区间 | TEMP `0x00-0x1F`、trainer `0x500-0x7FF`、sys `0x800-0x8FF`、special `0x4000-0x407F` |
| 新游戏置起的旗标（`EventScript_ResetAllMapFlags`） | **49**（抽进资产；端口目前只应用其中 16 条，见下） |
| `spawn_npcs` 的手写在场特例 | **21 → 6 条**：删 **17**、留 **4**、新增 **2** 条一般规则 |
| 支持的命令 / runnable 对象脚本 | 67 → **69**（`addobject`/`removeobject`）、1043 → **1049** |
| 测试 | app 939 → **945**、data 257 → **259**（合计 **1204**） |

## 二、数据链路（①）

- `scripts/extract_flags.py` → `assets/flags.json`：把 `include/constants/flags.h`
  的 `#define` 链（`(TEMP_FLAGS_START + 0x01)`、`(SYS_FLAGS + 0xF7)`、
  `(FLAG_0x8FF + 1)` 之类）按 C 的算术求值，`MAX_TRAINERS_COUNT` 从
  `include/constants/opponents.h` 取；一并抽出四段区间、`ClearTempFieldEventData`
  额外清掉的 5 个 `FLAG_SYS_*`（`src/event_data.c:53-56`），以及新游戏脚本
  `EventScript_ResetAllMapFlags`（`data/event_scripts.s:1012-1062`，调用点
  `src/new_game.c:149`）里的 49 条。带 `--check`（与其它抽取器同款）。
- `firered-data::flags`：`Flags`（名字表 + 区间 + 两份名单）与 `FlagSet`
  （位集：名字或数字 token 都能问；`clear_temp` 照原作清 temp 段 + 那 5 个系统位；
  `saved_names`/`from_names` 是存档视图）。两条 data 测试。
- `ObjectEvent::flag` 本来就解析了（M565 起 `de_flag`），这轮才真正被读。

## 三、旗标层与 `story_flags` 怎么打通（②）

一份状态，两种写法，不是两套系统：

- **数值层是权威**：任何 `FLAG_*` 名字（1469 个）都先问 `FlagSet`。
- **`story_flags` 退回成"端口自己的状态表"**（`got_bicycle`、`fame_*`、
  `helped_bill`…），外加**镜像**：`set_flag`/`clear_flag` 会把名字写进/抹出
  `story_flags`，所以调试 dump（`st().flags`）与老代码照样看得见。
- **旧写法仍然读得懂**：`has_flag("FLAG_X")` 对 `story_flags` 里的
  `FLAG_X` 与 `hidden:FLAG_X` 都返回真——老存档里那些标记就是"该旗标已置位"；
  `set_flag` 会把同一旗标的 `hidden:` 标记收拾掉（同一状态不留两种拼写）。
- **存档**：`SaveState.flags`（名字表，排序）跟着存；TEMP 旗标永不入档（每次换图
  就清）。`cut_trees`/`smashed_rocks` 两个字段退役，只留兼容读取。

## 四、生成规则与南缘特例（③）

- **在场 = 模板的 `flag` 未置位**：原作 `TrySpawnObjectEvents`
  （`src/event_object_movement.c:1792-1813`）的 `!FlagGet(template->flagId)`。
  对象离场时由各自的结局点把**真旗标**置起来（击破写对象自己的 `FLAG_HIDE_*`、
  `removeobject` 写模板自带的旗标），所以换图/读档之后也不会回来。
- **TEMP 语义**：每次换图跑 `clear_temp_flags`（= `ClearTempFieldEventData`，
  `src/event_data.c:49-56`）：TEMP 段 + 5 个 `FLAG_SYS_*`。砍树/碎岩因此**随换图
  重新长出来**——这正是原作用 TEMP 旗标管 HM 障碍的原因，端口原来的
  `cut_trees`/`smashed_rocks` 会让它们永久消失（旧断言按原作改写）。
- **南缘障碍特例**：`TemplateIsObstacleAndVisibleFromConnectingMap` +
  `SetHideObstacleFlag`（`:1428-1471`）——**从地图边缘的连接路**走进来时，贴着那条
  边的障碍（限 `FLAG_TEMP_11`-`FLAG_TEMP_1F` 的砍树/碎岩）不生成，并把它自己的
  旗标立起来；传送进来或从别的边进来照旧生成。规则写在 `spawn_npcs` 的
  `edge_obstacle` 里，`SpawnState` 把入口格、是否连接路（`roamer_via_connection`）、
  地图尺寸与是否室外交给它。
- **`addobject` / `removeobject` 进执行器**：
  * `addobject LOCALID_X` → `TrySpawnObjectEvent`（`:1653-1662`）**不看旗标**，
    把人放出来（脚本要的那种"临时上场"）。
  * `removeobject LOCALID_X` → `RemoveObjectEventByLocalIdAndMap`（`:1518-1526`）
    **把人拿走并把他的对象旗标立起来**——所以是永别，不是一节过场。
  * `CutsceneStep::Add/Remove` 走同一对函数；`Npc` 多带一个 `object_flag`
    （模板自带的旗标），两条命令与砍树/碎岩都用它。

## 五、删掉的特例（④）

`spawn_npcs` 的在场判断从 **21** 条 `continue` 掉到 **6** 条：

**删掉 17 条**（改成"结局点写真旗标 + 数据规则"）：剧情训练家（`STORY_TRAINERS`
的在场判断）、`STORY_WILD_BATTLES`/`_TILE`、DottedHole 宝石、BirthIsland 三角、
Lostelle 两地、三岛暴走族、Oak 实验室对手、跑鞋助手、砍树、碎岩、`hidden:` 通用
约定、Lorelei 娃娃、Saffron 火箭、Saffron 市民、Nugget 火箭、BILL 的两种形态、
Vermilion 的 Oak 助手。

**保留 4 条**（各自的理由在代码里）：
1. **已打败的训练家**：原作的普通训练家打败后仍在图上（只不再开战），端口选择
   让他们消失——这是另一个问题，这轮不动（改了会牵动一批测试与观感）。
2. **已捡的道具球**（`picked_items`）：端口自己的账，且道具球也带自己的
   `FLAG_HIDE_*`（174 个），两条路都认。把 174 个球整体搬到旗标层是下一刀。
3. **剧情门控的隐藏道具球**（`STORY_ITEMS_GATED`，Silph Scope）：不是旗标规则，
   是"某场战斗打赢之前不出现"。
4. **没有素材的可变图形**（`OBJ_EVENT_GFX_VAR_*`）：素材表里没有对应 sheet，
   与显隐无关。

**新增 2 条一般规则**：模板旗标（`!FlagGet`）与南缘障碍。

另外，`addobject`-only 的三个对象（DottedHole 小偷、结局两人的 rival/Oak）在生成
时**照旧建好但不上场**（`hidden: true`），等脚本 `addobject` 放出来——它们的
`FLAG_HIDE_*` 都在原作的 49 条新游戏旗标里，真按旗标跳过就没人可放了。

## 六、测试（app 945、data 259）

| 测试 | 断言 |
|---|---|
| `an_object_with_its_flag_up_is_off_the_map`（app） | 置 `FLAG_HIDE_MEWTWO` 后 MEWTWO 不在图上；存档/读档仍然不在；`clearflag` 后回来 |
| `temp_flags_clear_with_every_map_load`（app） | `FLAG_TEMP_13` 与 `FLAG_SYS_SPECIAL_WILD_BATTLE` 随换图清零，`FLAG_HIDE_MEWTWO` 不受影响，砍掉的树回来 |
| `an_obstacle_on_the_edge_you_walk_in_through_does_not_spawn`（app） | CeladonCity (40,35) 的树：传送进 / 从别的边进 → 生成；从南缘连接路进 → 不生成并把 `FLAG_TEMP_13` 立起来 |
| `addobject_forces_an_object_out_despite_its_flag`（app） | 小偷的旗标已置位，`addobject` 照样把他放上场，且旗标不动 |
| `removeobject_takes_the_object_and_its_tile_out`（app） | 拿走 MIGUEL：人不在、格子可走；拿走 MEWTWO：`FLAG_HIDE_MEWTWO` 立起来 |
| `flags_round_trip_between_the_layers`（app） | `set/clear_flag` 与 `story_flags` 镜像同步；老存档的 `hidden:FLAG_*` 读作已置位并被 `set_flag` 归一 |
| `flags::tests::the_table_holds_the_headers_names_and_ranges`（data） | 1469 个名字、区间、数字 token 也能问 |
| `flags::tests::the_temp_block_and_the_five_system_flags_clear_together`（data） | `clear_temp` 清 temp 段 + 那 5 个系统位，存档块的不动 |

**改写的旧断言**（都是端口旧模型 → 原作模型）：`hidden:FLAG_*` 标记的三处断言
（博物馆向导、两处 SNORLAX）改成 `flags.get`；砍树/碎岩两条从"永久消失/跨存档保留"
改成"换图长回来"（原作的 TEMP 语义）；Lostelle / Saffron / Vermilion 助手三条改成
驱动真旗标；`bill_hands_over_the_ss_ticket` 与 `game_on` 全体的新游戏旗标由
`NEW_GAME_HIDDEN` 负责（见下）。`assets/golden/smoke.jsonl` 重放：PalletTown 开场
少一个 OAK——`FLAG_HIDE_OAK_IN_PALLET_TOWN` 是原作新游戏就置起来的。

## 七、新游戏旗标：为什么只有 16 条（如实说明）

原作的 `EventScript_ResetAllMapFlags` 有 **49** 条，每一条都由某个场景的
`addobject`/`clearflag` 收尾。端口的手写场景**直接把对象摆在那儿**，没有那一步；
把 49 条全置起来，Oak、博物馆向导、Selphy、Lorelei、Mr. Fuji 这些场景里的人会
先消失（实测红了 21 条测试）。所以 `new()` 只置 `NEW_GAME_HIDDEN` 里的 **16 条**
——老规则下本来就"起始不在场"的那批（Oak 在真新镇、BILL 的人形、Lostelle 的家、
Saffron 市民、Vermilion 助手、四名粉丝俱乐部晚期成员、八个 Lorelei 娃娃）。
整份 49 条留在 `assets/flags.json` 的 `new_game_set` 里，等下一轮把每个场景的
`addobject` 补上再全开。

## 八、电池（全部按新代码跑）

```text
python3 scripts/content_regression.py --output /tmp/m567-content → 21/21
  （新增 `flag-driven-object-visibility`：Vermilion 的 Oak 助手随他的旗标出现/消失；
   `cut-tree-grows-back-with-the-map`：砍掉的树随换图长回来、格子重新挡人）
python3 scripts/playthrough_frlg.py --output /tmp/m567-play      → m01–m05
python3 scripts/visual_oracle.py --output /tmp/m567-vo           → 19 场景 + 校准 3/3
python3 scripts/verify_script_coverage.py                        → 0 problems
python3 scripts/verify_script_coverage.py --calibrate            → 3/3
python3 scripts/verify_story_text.py                             → 192 行两层都 0 diff
```

实跑结果：content **21/21 pass**、playthrough `reached: [m01 … m05]`、visual 十九场景
（`bedroom` … `double_battle` 全 0px，`summary_flip` 26px = 0.0677%，带排除带）、
校准三态 **3/3**、`verify_script_coverage.py` 0 problems + 3/3、
`verify_story_text.py` 两相位 0 diff；两个抽取器 `--check` 都是 up to date。
报告抄在 `docs/regression-m567/{content,playthrough,visual}_report.json`，并在本轮
最后一个提交上又整跑过一遍（`engine_commit` 字段就是那次的 HEAD）。
主代理随后在**推送前提交 `1d14035` 上又复跑一遍**（`engine_commit` 现即该提交）：
content **21/21**、playthrough m01–m05、visual 19 场景（18×0px + `summary_flip`
26px）+ 校准 3/3、`verify_script_coverage.py` **1049 runnable / 69 命令 / 0
problems** + 注错 3/3、`verify_story_text.py` 192 行两相位 0 diff——逐项一致。

## 九、仍未做 / 有差的地方

- **49 条新游戏旗标只应用了 16 条**（见上）；剩下的要每个场景补 `addobject`
  才敢开。
- **`addobject` 只做"放出来"，不新建对象**：模板都在地图装载时建好（三个
  `addobject`-only 的 localID 例外式地建好不上场）。真按需构造对象要能把
  `spawn_npcs` 的单体路径抽出来，留待下一刀。
- **174 个道具球**仍走 `picked_items`（它们自己的 `FLAG_HIDE_*` 也认），没整体
  搬到旗标层。
- **已打败的训练家仍然消失**（原作里他们留在原地）。这是行为差异，这轮没动。
- **`FLAG_DEFEATED_*`（trainer 段 0x500-0x7FF）没有接进数值层**：端口的
  `defeated_trainers` 是另一份账，`has_flag` 里的 `FLAG_DEFEATED_<X>` 启发式照旧。
- **`FLAG_HIDDEN_ITEM_*`（0x3E8 起）没有接**：隐藏道具系统自有一套。
- `special`/`specialvar` 只认 5 个名字；秘传技字段效果族（`dofieldeffect` 等）仍未
  支持；`waitse`/`waitfanfare` 用固定帧近似；文本通道的按键提示串仍未进语料。

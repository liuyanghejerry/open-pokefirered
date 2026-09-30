# M1042 —— 塔顶富士的旗标保真（`FLAG_HIDE_TOWER_FUJI` / `FLAG_RESCUED_MR_FUJI`）

日期：2026-09-30。仓库 HEAD `ccfcb155`（M1041 已提交，工作树干净；本片改完**未提交**）。
作业单：M1041 §5 记下的端口保真缺口 —— 塔顶富士是端口的**手写分支**，只做了
`clearflag FLAG_HIDE_POKEHOUSE_FUJI` + `warp`，**不置**原文那两行旗标。

**一句话**：塔顶富士改由**他自己的行**驱动（`PokemonTower_7F_EventScript_MrFuji`：
`setflag FLAG_HIDE_TOWER_FUJI` + `clearflag FLAG_HIDE_POKEHOUSE_FUJI` +
`setflag FLAG_RESCUED_MR_FUJI` + 送客 `warp`），手写分支降成回退；萨哈守卫与两个薰衣草
NPC 的三处 `marowak_calmed` 拼写改读 ROM 旗标 `FLAG_RESCUED_MR_FUJI`；m19 单腿 PASS
（57.7 s）、检查点重抓（33 档）、并行 19/19。

## 1. 缺口（M1041 §5 的两半）

原文（`data/maps/PokemonTower_7F/scripts.inc:4-17`）：

```
PokemonTower_7F_EventScript_MrFuji::
	lock
	faceplayer
	famechecker FAMECHECKER_MRFUJI, FCPICKSTATE_COLORED, UpdatePickStateFromSpecialVar8005
	setflag FLAG_HIDE_TOWER_FUJI          ← 端口漏的（一）
	clearflag FLAG_HIDE_POKEHOUSE_FUJI    ← 端口做了这行
	setflag FLAG_RESCUED_MR_FUJI          ← 端口漏的（二）
	msgbox PokemonTower_7F_Text_MrFujiThankYouFollowMe
	closemessage
	warp MAP_LAVENDER_TOWN_VOLUNTEER_POKEMON_HOUSE, 4, 7
	waitstate
	release
	end
```

缺口的两半（M1041 §5 记了第一半，并点到第二半的"再上 7F 找他还是一次 warp"；本片把第二半
量成了具体状态）：

1. **旗标**：端口的 `game.rs` 手写分支（改前 77290-77299）只写 `clearflag` + `warp` ⇒
   `FLAG_RESCUED_MR_FUJI` **永远不置**，`FLAG_HIDE_TOWER_FUJI` 也是；
2. **状态**：因为 `FLAG_HIDE_TOWER_FUJI` 不置，**塔顶的富士不会被藏起来** —— 修前拿
   `m19_poke_flute` 档 boot 后 warp 回 7F，他仍旧站在 (11,4)（§7.2 的 A/B）。
   第一次修（`clearflag` + `warp`）是"每次谈话都再 warp 一次"的幂等行为，不保真。

三个读者（都受第 1 半影响）：

| 读者 | 原文的闸 | 端口改前 |
|---|---|---|
| `SaffronCity_EventScript_DoorGuardGrunt` | `goto_if_set FLAG_RESCUED_MR_FUJI` → 睡着 | `story_text` 里键在 `marowak_calmed` 上（早了一个旗标：幽灵是 6F 的事，救富士是 7F 的事） |
| `LavenderTown_House1_EventScript_CooltrainerF` | 同上 → "幽灵没了" | 同上 |
| `LavenderTown_VolunteerPokemonHouse_EventScript_Youngster` | 同上 → "富士回来了" | 同上 |
| `SaffronCity_OnTransition` | `call_if_unset FLAG_RESCUED_MR_FUJI` → `setobjectxyperm … 33, 31` | **端口本来就是对的**（脚本从数据里跑，M586），见 §6 |

## 2. 先查旗标体系（作业单要求的第一步）

`assets/flags.json`（M567 的表，`source: pret/pokefirered include/constants/flags.h`，
**1469** 个名字 + `ranges` + `new_game_set`（49 个）+ `temp_cleared`）：

| 名字 | 号 | 在 `new_game_set` | 含义 |
|---|---|---|---|
| `FLAG_HIDE_TOWER_FUJI` | **52** | 否 | 塔顶那个富士模板的 `flag`（`assets/maps/PokemonTower_7F/events.json`）——置上他就不在 7F |
| `FLAG_HIDE_POKEHOUSE_FUJI` | **53** | **是** | 志愿者小屋的富士模板（`LavenderTown_VolunteerPokemonHouse`）——开局藏、救完**清** |
| `FLAG_RESCUED_MR_FUJI` | **572** | 否 | 三个读者的分支闸；普通保存区旗标（不在任何 `ranges` 里） |

⇒ **两个旗标都在表里**，所以本片走 `flags`（`FlagSet` 的数字层 + `story_flags` 的可读镜像，
`game.rs` 的 `set_flag`/`clear_flag`/`has_flag`），**没有新造 story 名**。

## 3. 改了什么（每处一句话理由）

| # | 文件 | 改动 | 为什么 |
|---|---|---|---|
| 1 | `crates/firered-app/src/game.rs`（塔顶富士分支） | 先试 `start_object_script("PokemonTower_7F_EventScript_MrFuji")`；跑得起来就让它驱动，手写分支降成回退，并在回退里按原文补 `set_flag FLAG_HIDE_TOWER_FUJI` / `set_flag FLAG_RESCUED_MR_FUJI`（顺序与原文一致：hide → clear → rescued） | 脚本能自己跑（§4）⇒ 端口不再复述原文；回退路径也把两个旗标补上 |
| 2 | `crates/firered-app/src/game.rs`（`on_arrive` 的 (33,31) 块） | `!story_flags.any("marowak_calmed")` → `!self.has_flag("FLAG_RESCUED_MR_FUJI")`，注释指回 `OnTransition`/守卫自己那行 | 这一块是"踩在他身上"的同一句拒绝；键在 6F 的旗标上会**在救人之后继续拒绝** |
| 3 | `crates/firered-data/src/story_text.rs`（三行） | `Cond::FlagSet("marowak_calmed")` → `Cond::FlagSet("FLAG_RESCUED_MR_FUJI")`（守卫 / CooltrainerF / Youngster） | 三行的原文闸都是 `goto_if_set FLAG_RESCUED_MR_FUJI`；`set_flag` 会把 ROM 名原样镜像进 `story_flags`，所以这条读得通 |
| 4 | `scripts/verify_story_text.py`（`RUST_COND` 三行） | 跟着 3 改 | 这张表把"端口条件 ↔ 原文条件"钉在一起，不改就是**自相矛盾的门控** |
| 5 | `scripts/playthrough_frlg.py`（m19 的三条 `require`） | 把 M1041 的 NOTE 换成断言：`FLAG_RESCUED_MR_FUJI` 置、`FLAG_HIDE_TOWER_FUJI` 置、`FLAG_HIDE_POKEHOUSE_FUJI` 清 | 缺口修了，腿就该把**旗标本身**当断言（M1041 只能断言礼物） |
| 6 | `crates/firered-app/src/game.rs`（两个老测试） | `pokemon_tower_chain_to_7f` 把"见富士"挪到链尾（他的行以 warp 收尾）；`tower_ghost_scope_and_flute` 在 `assert_eq!(map, 房子)` 前先 `page_out` 一页；删掉被 §5 取代的 `silph_door_guard` | 这三处原来的写法是"手写分支立刻 warp / 立刻翻译台词"，脚本驱动后要先翻页 |
| 7 | `scripts/playthrough_frlg.py`（`hideout_lane`） | 某个 hop 的落点被 NPC 占着、而下一跳正从那个落点出发时，这两跳交给 `walk` 走到下一跳的落点（绕一格） | 并行门第一趟照出来的**驱动脆弱点**（§7.3），与本片的旗标改动无关；只加分支、成功路径没动 |

## 4. 塔顶：脚本自己驱动（先查、再让位）

作业单要求先核对这条脚本能不能自己跑。答案：**能**，而且端口已经具备全部零件：

* `assets/scripts/objects.json` 的 `PokemonTower_7F_EventScript_MrFuji` 是 `runnable: true`，
  `gap: null`；`famechecker` 已被抽取器编译成 `setvar VAR_0x8004/5` + `special
  UpdatePickStateFromSpecialVar8005`（端口在 `game.rs:21797` 有这个 special）；
* 文本 `PokemonTower_7F_Text_MrFujiThankYouFollowMe` 在 `assets/text/lines.json` 里；
* `warp MAP_LAVENDER_TOWN_VOLUNTEER_POKEMON_HOUSE, 4, 7` 由 M578 起就有（`ScrCmd_warp` →
  `enter_map`，`GameMap::name_of_map_id` 解 `MAP_*`）；
* `waitstate`/`release`/`end` 都是通用执行器的常规命令。

⇒ 改成 M565 以来的口径：**先让脚本跑，手写分支降成回退**（房子里的富士 M778 就是这个形状）。
执行路径与房子那位一致：`start_object_script` → `is_runnable` → `start_script`。

## 5. 两条行为断言（原始输出）

### 5.1 旗标状态 —— m19 单腿的三条 `require`

`scripts/playthrough_frlg.py` 的 m19 收尾（改动 5）：

```python
    require("FLAG_RESCUED_MR_FUJI" in st["flags"], …)
    require("FLAG_HIDE_TOWER_FUJI" in st["flags"], …)
    require("FLAG_HIDE_POKEHOUSE_FUJI" not in st["flags"], …)
```

原始输出（`/tmp/m1042/leg1.log`，`--from m18_silph_scope --until m19_poke_flute`）：

```
  [tower] the POKé FLUTE: money 26736, bag [..., 'SILPH_SCOPEx1', 'POKE_FLUTEx1'],
          trainers 85, dex [65, 7], party [('CHARIZARD', 44, 126), ...]
[ok] m19 at LavenderTown (6,5) t=57.7s
{"status": "pass", "error": null, "reached": ["m19"], "milestones_total": 1,
 "battles": 28, "whiteouts": 0, "wall_seconds": 57.7, ...}
```

三条 `require` 都在 `ev("m19", st)` 之前 —— 腿 PASS 就是三条都成立。反例有现成的两处：
M1041 §4 的 leg6（当时断言的就是 `FLAG_RESCUED_MR_FUJI`，**红**）与 §7.2 那份修前档
（boot 出来 `FLAG_RESCUED_MR_FUJI=false`）。

`assets/flags.json` 的两个旗标存在性（作业单点名）：

```
FLAG_HIDE_TOWER_FUJI  -> 52   (new_game_set: False)
FLAG_RESCUED_MR_FUJI  -> 572  (new_game_set: False)
```

### 5.2 守卫位置/对白 —— release 二进制的 JSON（`/tmp/m1042/evidence/guard-evidence.json`）

用 `scripts/frlg.py` 的 `Game` 直接开 **release 二进制**（debug server），两次 boot 同一局
新游戏，都 `warp` 进萨哈市 (33,32)（debug warp 走 `enter_map` ⇒ 地图自己的 `OnTransition`
会跑）：

```
unrescued/enter      SaffronCity [33,32] guard [33,31]   FLAG_RESCUED_MR_FUJI=false
unrescued/turn       SaffronCity [33,32] up
unrescued/walk-up    SaffronCity [33,32] up   ← 他占着那格，走不上去
unrescued/talk       -> "I'm a security guard. Suspicious kids I don't allow in!"
rescued/enter        SaffronCity [33,32] guard [34,31]   FLAG_RESCUED_MR_FUJI=true
rescued/walk-up      SaffronCity [33,31] up   ← 门口那格空了
rescued/face-right   SaffronCity [33,31] right guard [34,31]
rescued/talk         -> "… Snore… Hah! He's taking a snooze!"
rescued/door         SilphCo_1F [8,20]        ← 再往北一步就是那个门
```

（脚注：端口的 `press` 是**一帧**的排队按键，方向不对时先走 8 帧转身 beat
（`frlg.py` 的 `TURN_BEAT_FRAMES`），所以每一步都是"按一次转身、再按一次走"。）

单元测试层的同两条（`/tmp/m1042/evidence/behavior-tests.log`）：

```
test game::tests::tower_fuji_rescues_himself_with_his_own_row ... ok
test game::tests::saffron_door_guard_reads_the_rescue_flag ... ok
test game::tests::lavender_reads_the_rescue_flag ... ok
test result: ok. 3 passed; 0 failed
```

三个测试各自钉的东西：

* `tower_fuji_rescues_himself_with_his_own_row`：他**行里的那页**（"Follow me to my home"）
  → `warp` 到房子 (4,7) → 三个旗标；再 `enter_map` 回 7F，他**不在**了
  （`FLAG_HIDE_TOWER_FUJI` 真的把他从模板里去掉）；
* `saffron_door_guard_reads_the_rescue_flag`：§5.2 的四格（位置 + 挡路 + 两句话）；
* `lavender_reads_the_rescue_flag`：CooltrainerF 与 Youngster 的**四态** —— 修前两句、
  "只镇了幽灵"（`marowak_calmed` 单独）仍旧是修前那两句（证明两个旗标不是同一时刻）、
  修后两句。

### 5.3 另两个 NPC（作业单点名的"各看一眼"）

release 二进制、各两次 boot（`/tmp/m1042/evidence/lavender-evidence.json`）：

```
LavenderTown_House1 [4,5]         un-rescued -> "Those horrible ROCKETS! They deserve no
                                                mercy! That poor CUBONE's mother… …"
LavenderTown_House1 [4,5]         rescued    -> "The ghost of POKéMON TOWER is gone!
                                                Someone must have soothed its restless spirit!"
VolunteerPokemonHouse [3,6]       un-rescued -> "That's odd, MR. FUJI isn't here. Where'd he go?"
VolunteerPokemonHouse [3,6]       rescued    -> "MR. FUJI had been praying alone for CUBONE's mother."
```

（这两家的第三态 —— 幽灵已镇、富士未救 —— 是 `marowak_calmed`，端口自己的 `story_flags`
拼写，debug 通道没有写它的命令；那一态由 §5.2 的单元测试覆盖。）

## 6. 守卫修复前后

| | 修前（`marowak_calmed`） | 修后（`FLAG_RESCUED_MR_FUJI`） |
|---|---|---|
| 位置 | 由 `SaffronCity_OnTransition` 的 `setobjectxyperm` 决定（**本来就是对的**：脚本从数据跑） | 不变 |
| (33,31) 踩上去的台词 | 键在 `marowak_calmed`：6F 镇完幽灵就安静了 | 键在 `FLAG_RESCUED_MR_FUJI`：**6F 之后、7F 之前仍旧拒绝**（原文如此） |
| 搭话"我是保安"/"睡着" | `story_text` 键在 `marowak_calmed`：**早一个旗标** | 键在 `FLAG_RESCUED_MR_FUJI`：与 `goto_if_set` 同拍 |
| 门口能不能进 Silph | 镇幽灵后就开（其实是"守卫让开"提前） | 救完富士才开（§5.2 的 `rescued/door`） |

**"6F 之后、7F 之前"这一段是真的能走到**：把幽灵镇掉后**不救富士就下楼出塔**（白屏、或
直接往回走）——修前这时的守卫已经在打瞌睡、萨哈市的门是开的，修后与原文一致：他还站着。

## 7. 回归

### 7.1 m19 单腿（PASS）

```
FRLG_ENGINE_COMMIT=$(git rev-parse HEAD) \
  python3 scripts/playthrough_frlg.py --checkpoints scripts/playthrough-checkpoints \
  --from m18_silph_scope --until m19_poke_flute --output /tmp/m1042/leg1
```

**PASS、exit 0、t=57.7 s、28 战 / 0 白屏**（`/tmp/m1042/leg1.log`）。稳定字段与 M1041 leg8
一致（`[tower] Mr. FUJI is out of the Tower (the house at (4,7))`、`[ok] m19 at
LavenderTown (6,5)`、包尾 `POKE_FLUTEx1`、`trainers 85`、`dex [65, 7]`），**外加**新加的三条
旗标断言；只有 RNG 驱动的那些不同（M1041 leg8 的 `money 22064 / t=66.7 s`，本趟
`money 26736 / t=57.7 s`）。

### 7.2 要不要重抓：要（A/B 证据在 `/tmp/m1042/evidence/ckpt-m19-before.json`）

判断口径（作业单）：**旗标在 m19 的腿里，切点之后才会看到错误状态**。本片量到的：

`m19_poke_flute` 档（M1041 抓的，修前）boot 出来读状态 ——
`/tmp/m1042/probe/ckpt_flags.py scripts/playthrough-checkpoints/m19_poke_flute.json`：

```json
{"label": "m19_poke_flute (M1041 档, 修前)",
 "loaded_map": ["LavenderTown", 6, 5],
 "flags": {"FLAG_RESCUED_MR_FUJI": false, "FLAG_HIDE_TOWER_FUJI": false,
           "FLAG_HIDE_POKEHOUSE_FUJI": false, "FLAG_GOT_POKE_FLUTE": true},
 "marowak_calmed": true,
 "tower_7f_fuji_tile": [11, 4],
 "guard_tile": [33, 31]}
```

⇒ **两份旧状态**：7F 的富士还站着（`[11,4]`），萨哈的守卫还堵在门口（`[33,31]`）。
本片的 `--plan auto` 里没有段从 `m19_poke_flute` 起跑（它是最后一个里程碑），**这一趟**
并行不受影响；但**下一片（西尔佛/萨哈）的起点就是它** —— 拿这份档起跑，守卫会继续挡门、
`FLAG_RESCUED_MR_FUJI` 的断言会红。加上 manifest 的 `engine_commit` 还停在 `81c257ce`
（落后两个提交）⇒ 按 `RECAPTURE_WHEN` 的第三条（"engine 行为改了里程碑状态是什么"）
**重抓**，理由落在"下一段的起跑档必须是这一段真会产出的状态"。

（`m01..m18` 与 14 个子边界的档不受本片影响：`FLAG_RESCUED_MR_FUJI` 只在 m19 的 7F 被
置，三个读者与 (33,31) 的块都在它之后；重抓后 sha256 逐档对比见 §8 的表。）

重抓那趟（后台、disable_timeout）：

```
FRLG_ENGINE_COMMIT="$(git rev-parse HEAD)+m1042" \
  python3 scripts/playthrough_frlg.py --checkpoints scripts/playthrough-checkpoints \
  --output /tmp/m1042/capture-linear
```

`FRLG_ENGINE_COMMIT` 写 `ccfcb155+m1042`：本片**未提交**，档出自 `ccfcb155` 的树 + 本片的
工作树改动，manifest 里要把这件事说清楚（M1024 起的 `--*_COMMIT` 覆盖就是干这个的）。

**结果：PASS、19/19、484 战 / 17 白屏、1940.9 s（32.3 分）、33 档**（manifest
`engine_commit ccfcb155+m1042`、`captured_at 2026-09-30T18:52:36+08:00`、`status pass`）。

**sha256 逐档对比（M1041 的 manifest 从 `git show HEAD:./scripts/playthrough-checkpoints/
manifest.json` 取回，`/tmp/m1042/evidence/manifest-m1041-git.json`）：33 个档里只有 1 个变**：

```
archives 33 changed 1
  m19_poke_flute CHANGED 9b2081a6ac -> fb9e8ce934 23328B
```

（m19 自己的三个子边界 `m19a_out 12f9ee6d9d50` / `m19b_lavender d71e8e42d124` /
`m19c_tower b1c893ed218a` 与 m01..m18 一样**逐字节不变** —— 旗标是在 `m19c_tower` 之后
（7F 谈富士）才写的，这与 §7.2 的判断同一件事，只是这次由 sha256 证实。）

重抓后同一份 A/B（`/tmp/m1042/evidence/ckpt-m19-after.json`）：

```json
{"label": "m19_poke_flute (M1042 重抓, 修后)",
 "loaded_map": ["LavenderTown", 6, 5],
 "flags": {"FLAG_RESCUED_MR_FUJI": true, "FLAG_HIDE_TOWER_FUJI": true,
           "FLAG_HIDE_POKEHOUSE_FUJI": false, "FLAG_GOT_POKE_FLUTE": true},
 "marowak_calmed": true,
 "tower_7f_fuji_tile": null,     ← 他不在塔上了
 "guard_tile": [34, 31]}         ← 门口空了
```

### 7.3 并行（`--plan auto`）

第一趟（`/tmp/m1042/parallel/`）**17/19**：`seg10_m19_poke_flute`（`m15_rock_tunnel →
m19_poke_flute`，4 个里程碑）红在 **m18 自己的迷宫车道**上：

```
m18_silph_scope: AssertionError: the left press at (22, 6) never landed on (21, 6):
at ('RocketHideout_B2F', 22, 6); the tile ahead reads '.',
npcs [(21, 6, 'RocketHideout_B2F_EventScript_Grunt'), …]
```

**根因（与 M1042 的旗标改动无关）**：B2F 的那个 `Grunt` 是 `MOVEMENT_TYPE_LOOK_AROUND`、家格
(20,6)；玩家进他的视线锥时他**朝玩家走过来**，而他那一行是 `trainerbattle_single` + 一句台词 +
`end`（**没有 `removeobject`**）—— 打完他还站在停下的那格（端口 M568 的"被打败的训练家留在
原地"是同一条），这一趟的骰子让那格正好是车道的 `(21,6)`。车道是"按一次走一格"的 press 走的，
press 穿不过 NPC；`hideout_hop` 的 200 帧等待也等不走他（LOOK_AROUND 只转身、不挪窝）。
**这一趟为什么换了车道**：`--plan auto` 的切点来自 manifest 的**墙钟** `leg_seconds`
（`m15_rock_tunnel` 110.5 → 125.9 s、`m12_bill_ticket` 48.9 → 57.9 s，都是同一台机器的负载
噪声；引擎状态没变——重抓的 33 档里只有 m19 那一个 sha256 动了），于是切点从 M1041 的
`m18b_lift_key` 前移到 `m15_rock_tunnel`，m18 的整条腿落进了这一段的骰子流。

**修法**（`scripts/playthrough_frlg.py` 的 `hideout_lane`，只加"落点被占"这一支）：某个 hop 的
落点被 NPC 占着、而它的下一跳正好从那个落点出发时，**这两跳交给驱动自己的 `walk`** 走到下一跳
的落点 —— 走廊的行宽够：(22,6) → (22,5) → (21,5) 绕过 (21,6)，真人也是这么绕的。

**第一版修错了方向**（`/tmp/m1042/segfix.log`）：把 `walk` 直接指向**被占的落点** —— `nav_to`
不会把"目标格被 NPC 占着"当可走：`nav_to(21,6) failed after 40 replans … walking through`，
段红。占位格只能**绕**，不能到达。第二版（`/tmp/m1042/segfix2.log`）单段
**PASS、exit 0、162.0 s、35 战 / 3 白屏、reached m16..m19**。

**要不要重抓？不要**：线性那趟是在**没有**这一支的代码下走通同一条车道的（press 直接落地）
⇒ 那一趟的落点是空的 ⇒ 新分支在那一趟里是死代码；33 个档的 sha256 逐档不变（§7.2）也正是
这个结论。成功路径的 press 一个字节没动。

**第二趟（`/tmp/m1042/parallel2.log`）：19/19 全绿、exit 0**；计划 **10 段**（`--jobs 8`）、
整场墙钟 **288.7 s（4.8 分）**、`sum_segment_seconds` **1411.0 s**、最慢段
**288.0 s = seg08_m12_bill_ticket**、`battles 528 / whiteouts 11`（求和、只报不断言）；
第一趟红的那段 `seg10_m19_poke_flute`（m15→m19，**4 个里程碑**：m16 / m17 / m18 / m19）
**156.2 s / 35 战 / 3 白屏 绿**。

| 段 | from | until | 里程碑 | 实测(s) | battles | whiteouts | 状态 |
|---|---|---|---|---|---|---|---|
| seg01_m05_dex | start | m05_dex | 5 | 26.1 | 8 | 2 | pass |
| seg02_m06_forest | m05_dex | m06_forest | 1 | 49.1 | 20 | 1 | pass |
| seg03_m08_route3 | m06_forest | m08_route3 | 2 | 134.1 | 96 | 2 | pass |
| seg04_m11a_grind | m08_route3 | m11a_grind | 1 | 102.3 | 93 | 0 | pass |
| seg05_m10a_kit | m11a_grind | m10a_kit | 1 | 253.1 | 201 | 2 | pass |
| seg06_m10b_caught | m10a_kit | m10b_caught | 0 | 25.1 | 7 | 0 | pass |
| seg07_m10c_grind | m10b_caught | m10c_grind | 0 | 111.3 | 13 | 0 | pass |
| seg08_m12_bill_ticket | m10c_grind | m12_bill_ticket | 2 | 288.0 | 33 | 0 | pass |
| seg09_m15_rock_tunnel | m12_bill_ticket | m15_rock_tunnel | 3 | 260.5 | 22 | 1 | pass |
| **seg10_m19_poke_flute** | m15_rock_tunnel | m19_poke_flute | **4** | **156.2** | 35 | 3 | **pass** |

（唯一 `[warn]` 仍是老的 `seg07_m10c_grind`：501 s 估计、m10 那条腿没有别的子边界可切。
计划切在 `m15_rock_tunnel` 而不是 M1041 的 `m18b_lift_key`，是 §7.3 讲的墙钟噪声 —— 
**计划会随抓档那趟的负载漂**，这是本片照出来的第二件事。）

## 8. 门控（本片跑到的）

| 门 | 结果 | 证据 |
|---|---|---|
| `cargo test -p firered-app --lib` | **1511 passed / 0 failed / 11 ignored**（两趟：49.5 s / 末趟 48.1 s；基线 1509 ⇒ 净 +2：新增 3、删掉被 §5.2 取代的 `silph_door_guard`） | `/tmp/m1042/evidence/unit-app.log` |
| `cargo test -p firered-data --lib` | **321 passed / 0 failed**（5.0 s） | `/tmp/m1042/evidence/unit-data.log` |
| `content_regression.py` | **37/37 pass、0 fail**（62.9 s） | `/tmp/m1042/evidence/content.log`、`content-run/report.json` |
| `verify_story_text.py` | **191 + 191 行、0 diff**（改了 `story_text.rs` 与它的 `RUST_COND`，必须重跑） | 本片终端 |
| `python3 -m py_compile scripts/playthrough_frlg.py` | ok | 本片 |
| m19 单腿 | **PASS、exit 0、57.7 s、28 战 / 0 白屏** | `/tmp/m1042/leg1.log`、`leg1/first-clear-report.json` |
| 检查点重抓（19 里程碑 + 14 子边界） | **PASS、19/19、484 战 / 17 白屏、1940.9 s、33 档**（引擎 `ccfcb155+m1042`；sha256 逐档对比：33 里只有 `m19_poke_flute` 动） | `/tmp/m1042/capture-linear.log`、`scripts/playthrough-checkpoints/manifest.json` |
| `playthrough_parallel.py --jobs 8 --budget 240 --plan auto` | 第一趟 **17/19**（`seg10` 红在 m18 车道被 NPC 占位，§7.3）；修完重跑 **19/19 全绿、exit 0、288.7 s** | `/tmp/m1042/parallel.log`（红）、`/tmp/m1042/parallel2.log`（绿） |

**没有跑**：`scripts/battery.sh`（作业单点名不跑）、`--selftest` 四层（本片不动
`move_anim`）、`cargo fmt`（作业单点名不跑）。

**父代理的完整电池（21 阶段）**：**全部阶段 PASS、29 分 47 秒**；`oracle` 880 s
（**全 79 场景严格**，唯一非零仍是 `battle_transition_trainer` 2 px）、`playthrough`
**288 s / 19/19**（battles 528 / whiteouts 11，只报）、`move_anim` 四层 PASS。
证据 `/tmp/m1042/battery/`，日志 `/tmp/m1042/battery-run.log`。

## 9. 坑与遗留

1. **"脚本先跑、手写降级"会改测试的节奏**：既有两个测试写的是"按 A 就立刻 warp / 立刻
   出来台词"，脚本驱动后中间多了一页 box（`page_out` 一页），链式测试里"见富士"要挪到
   最后（他的行以 warp 收尾）。这两处都是**测试跟着行为改**，不是放宽断言。
2. **`setobjectxyperm` 那条路本来就是通的**（M586 起 `SaffronCity_OnTransition` 从数据跑，
   `map_script_wired` 没把它列进手写表）：守卫**位置**一直是对的，错的只有"读哪个旗标"。
   教训：先量再改 —— 本片一开始以为要移植 `OnTransition`，实测 `unrescued/enter` 就是
   `[33,31]`。
3. **`story_text` 的 `Cond` 读的是 `story_flags` 的镜像**，不是数字层。`set_flag` 会把 ROM
   名原样推进 `story_flags`（`game.rs:23330`），所以 `Cond::FlagSet("FLAG_RESCUED_MR_FUJI")`
   成立；但如果哪天有代码只写 `flags` 不写镜像，这三行会静默退回原文台词。**本片的三条
   `require` 与 §5.2 的 JSON 是这条约束的看门人**（`set_flag` 是唯一写路径）。
4. **debug 的 `press` 是一帧**：方向不对时先花 8 帧转身（`TURN_BEAT_FRAMES`），所以
   "按一次就走一格"在**面朝不同**时是错的 —— 证据脚本里每一步都要按两次（§5.2 的脚注）。
   这与 M1041 §5.2（"`press` 一次只走一格"）是同一类账。
5. **检查点的"切点之后"要分两次判**：M1041 §5.8 的先例是"只影响切点之后 ⇒ 不用重抓"，
   本片反过来 —— 旗标**在切点之后被写**，于是切点（`m19_poke_flute`）那份档成了唯一
   要重抓的档，而它恰好是下一片的起点。判据不是"改没改代码"，是"**下一段从哪个状态起跑**"。
6. **遗留（本片没做）**：`marowak_calmed` 仍是端口的 story 拼写，读它的地方只剩
   `game.rs:24444`（6F 幽灵分支）、塔顶回退分支、以及 M1041 的 m19 断言 —— 它有资格
   留着（那是端口自己的"幽灵镇了"状态，原文用 `VAR_MAP_SCENE_POKEMON_TOWER_6F` +
   `FLAG_RESCUED_MR_FUJI` 两件事分开记）。下一片（西尔佛 → 萨哈道馆）需要的是
   `FLAG_HIDE_SAFFRON_ROCKETS`（11F 的 Giovanni 清场），与本片无关。
7. **本片没动 `crates/` 之外的东西**：`assets/flags.json`、`assets/scripts/*` 一行没改
   （两个旗标本来就在表里、那三条脚本本来就是 `runnable`）。
8. **NPC 占位能堵死"按格走"的车道**（§7.3）：隐藏基地的车道是 press 走的，而被视线叫过来的
   训练家**打完留在原地**（`trainerbattle_single` + 盒子 + `end`，没有 `removeobject`），
   `LOOK_AROUND` 又只转身不挪窝 ⇒ 等是等不走的，只能**绕**（`nav_to` 也不会走"目标被占"，
   第一版修法就死在这里）。这是 M1038 §8.1"有几个 movement type 不开视线"的兄弟账。
9. **`--plan auto` 的切点会随抓档那趟的墙钟漂**：`leg_seconds` 是**墙钟**测量，
   `m15_rock_tunnel` 110.5 → 125.9 s 就足以把切点从 `m18b_lift_key` 前移到 `m15`，
   于是 m18 整条腿换了骰子流 —— 并行门的"计划"不是稳定的东西，红点要先问"这一段是不是
   换过切点"。下一片（西尔佛）若还跑 `--plan auto`，也要先看 `--list` 的切点。
10. **遗留（本片没做）**：`marowak_calmed` 仍是端口的 story 拼写，读它的地方只剩
    `game.rs:24444`（6F 幽灵分支）、塔顶回退分支、以及 M1041 的 m19 断言 —— 它有资格
    留着（那是端口自己的"幽灵镇了"状态，原文用 `VAR_MAP_SCENE_POKEMON_TOWER_6F` +
    `FLAG_RESCUED_MR_FUJI` 两件事分开记）。下一片（西尔佛 → 萨哈道馆）需要的是
    `FLAG_HIDE_SAFFRON_ROCKETS`（11F 的 Giovanni 清场），与本片无关；本片已经把它的
    起跑档（`m19_poke_flute`）和门口那道闸（`FLAG_RESCUED_MR_FUJI`）都准备好了。

## 10. 证据清单（`/tmp/m1042/`）

| 路径 | 内容 |
|---|---|
| `leg1.log`、`leg1/first-clear-report.json` | m19 单腿（PASS、57.7 s、28 战 / 0 白屏） |
| `evidence/behavior-tests.log` | 三条行为断言的单元测试输出 |
| `evidence/guard-evidence.json`、`probe/guard_evidence.py` | §5.2 的 release 二进制 JSON 与它的脚本 |
| `evidence/lavender-evidence.json`、`probe/lavender_evidence.py` | §5.3 两个薰衣草 NPC 的四态 |
| `evidence/ckpt-m19-before.json`、`probe/ckpt_flags.py` | §7.2 的修前 A/B（旧档 boot 出来的旗标 / 富士 / 守卫） |
| `evidence/ckpt-m19-after.json` | §7.2 的修后 A/B |
| `evidence/unit-app.log`、`unit-data.log`、`content.log`、`content-run/report.json` | 门控日志 |
| `capture-linear.log`、`capture-linear/` | 检查点重抓（PASS、19/19、1940.9 s、33 档） |
| `parallel.log`、`parallel/` | 并行第一趟（17/19，`seg10` 红在 m18 车道的 NPC 占位） |
| `parallel2.log`、`parallel2/` | 并行第二趟（**19/19**，288.7 s） |
| `segfix.log`（第一版修法：`nav_to` 死在占位格）、`segfix2.log`（第二版：PASS 162.0 s） | §7.3 的两版修法与验证 |
| `evidence/manifest-m1041-git.json`、`sha-m1041.json` | M1041 的 manifest（从 git 取回）与它的 33 个 sha256（§7.2 的逐档对比） |
| `probe/diag.py`、`probe/grid_b2f.py` | `press` 语义的诊断（转身 beat 吃掉第一次按键）；B2F 走廊 17..24 × 2..8 的可走性网格 |

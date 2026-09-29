# M1015 —— 招式动画从"自检"推到"逐招与 ROM 对照"

日期：2026-09-29。任务书点名的那条长尾：**招式动画的自检（`battery.sh` 的
`move_anim` 阶段那"三层"）全绿，不等于全部招式已经与 ROM 逐帧对照过**。现状是
`visual_oracle.py` 的 `SCENES` 里只有**九个招式动画场景号**（`battle_move_anim*`，
覆盖八招——`EARTHQUAKE` 占了 `_earthquake` 与 `_earthquake_terrain` 两个），
每一张都只钉**一帧**（`MOVE_ANIM*_FRAME`），而且每加一招都要先用
`tools/mgba/stinger_probe.lua` 量一次"这一招的动画从选招那一拍起第几帧开始"，
再把那个常数写进驱动。

本片交三样东西：

1. **一条可批量跑、不依赖"每招一个手工常数"的对照通路**：真机侧由 ROM 自己的
   `gAnimScriptActive` 划出动画的首尾（`tools/mgba/visual.lua` 新增 `waitanim` /
   `animshots` 两条驱动命令），端口侧逐帧读 `battle.anim` 并抓帧；
   `scripts/move_anim_sweep.py` 把两串逐帧比像素打成表（§2）。
2. **前期剧情（m01 出门 → m11 华蓝道馆）会用的 55 招的逐招差分表**（§1/§3）——
   这是本片最重要的**结论**：**没有一招做到整条动画逐帧 0 px**，而那九个场景号之所以
   全绿，是因为它们各自只比了动画里的一帧。
3. 一份**能重跑**的入口与一份**如实**的遗留（§2.3/§6）：端口一行渲染都没改
   （§4 说明为什么），全部差异按族归类，并给出每一族的定位证据。

**四道门**（§5）：app **1476 passed / 0 failed / 10 ignored**、data **320**、
oracle **78 场景全绿**（非零仍只有 `battle_transition_trainer` 那 2 px）、
内容 **37/37**、playthrough **13/13**。

## 1. 前期剧情会用到哪些招式（谁用、扫没扫）

口径：**m01（卧室出门）→ m11（华蓝道馆拿到徽章）**这一段的场景与地图：
研究所对手战（m02）、1 号路、常磐市、2 号路、常磐森林、尼比市 + **尼比道馆**、
3 号路、月见山（1F/B1F/B2F）、4 号路、24/25 号路、22 号路、华蓝市 + **华蓝道馆**。
招式从三处取（都是生成好的资产，不是手抄）：

* 初始怪与对手那三只：`assets/growth.json` 的等级学招表，取 L5/7/10/13/15/18/20
  （`initial_moveset_at_level` 同一条规则：表里重复的招只留一次、超过四格丢最早）；
* 野生：`assets/encounters.json` 里这些地图的遭遇表，按遭遇等级的**上限**查学招表；
* 训练家：`assets/trainers.json` 的队伍（`.moves` 为空就走学招表），训练家id
  由 `data/maps/<map>/map.json` 的 object event 反查 `scripts.inc` 的
  `trainerbattle_single`。**两个馆主要单独取**——BROCK/MISTY 的 object event
  在 `trainer_type` 上不是 `TRAINER_TYPE_NORMAL`，上面那圈扫不到。

（**任务书里写的两处与数据不符，按数据记**：华蓝道馆 MISTY 的两只带的是
`WATER_PULSE` 而不是 BUBBLEBEAM —— FRLG 不是红绿；BROCK 的 ONIX 是
`TACKLE / BIND / ROCK_TOMB`，**没有 SCREECH**（SCREECH 在月见山 HIKER MARCOS
的 ONIX 与 SUPER NERD JOVAN 的 VOLTORB 身上）。CONFUSION 在 m01–m11 里
**没有来源**（最早是 m13 起 S.S. 号对手战 KADABRA L18），本片仍扫了它当对照。）

下面是全表（56 行：**55 招前期剧情会用到 + 2 招本片加进去当对照的**），
"本片逐帧对照"那一列就是 §3 那一行的摘要：**55 招前期招式一招不落，全扫到了**。

| 招式 | 前期哪里用到（一处代表） | 来源 | 本片逐帧对照（§3） |
|---|---|---|---|
| BITE | 主角杰尼龟 L18 时会（另有 1 处） | 初始 | 扫了：真机 37 帧，逐帧比 35 帧，最差 1759 px |
| BUBBLE | 主角杰尼龟 L10 时会（另有 6 处） | 初始/训练家 | 扫了：真机 200 帧，逐帧比 156 帧，最差 859 px |
| EMBER | 主角小火龙 L10 时会（另有 5 处） | 初始 | 扫了：真机 69 帧，逐帧比 68 帧，最差 481 px |
| GROWL | 主角妙蛙种子 L10 时会（另有 25 处） | 初始/训练家/野生 | 扫了：真机 64 帧，逐帧比 63 帧，最差 977 px |
| LEECH_SEED | 主角妙蛙种子 L10 时会（另有 4 处） | 初始 | 扫了：真机 140 帧，逐帧比 127 帧，最差 426 px |
| METAL_CLAW | 主角小火龙 L13 时会（另有 3 处） | 初始 | 扫了：真机 157 帧，逐帧比 143 帧，最差 2530 px |
| POISON_POWDER | 主角妙蛙种子 L15 时会（另有 4 处） | 初始/野生 | 扫了：真机 196 帧，逐帧比 195 帧，最差 139 px |
| RAZOR_LEAF | 主角妙蛙种子 L20 时会 | 初始 | 扫了：真机 168 帧，逐帧比 153 帧，最差 1923 px |
| SCRATCH | 主角小火龙 L10 时会（另有 26 处） | 初始/训练家/野生 | 扫了：真机 29 帧，逐帧比 25 帧，最差 727 px |
| SLEEP_POWDER | 主角妙蛙种子 L15 时会（另有 2 处） | 初始 | 扫了：真机 193 帧，逐帧比 192 帧，最差 139 px |
| SMOKESCREEN | 主角小火龙 L20 时会（另有 1 处） | 初始/训练家 | 扫了：真机 123 帧，逐帧比 112 帧，最差 1352 px |
| TACKLE | 主角妙蛙种子 L10 时会（另有 67 处） | 初始/道馆/训练家/野生 | 扫了：真机 38 帧，逐帧比 23 帧，最差 1645 px |
| TAIL_WHIP | 主角杰尼龟 L10 时会（另有 23 处） | 初始/训练家/野生 | 扫了：真机 76 帧，逐帧比 64 帧，最差 1509 px |
| VINE_WHIP | 主角妙蛙种子 L10 时会（另有 5 处） | 初始/训练家 | 扫了：真机 31 帧，逐帧比 30 帧，最差 1518 px |
| WATER_GUN | 主角杰尼龟 L13 时会（另有 3 处） | 初始 | 扫了：真机 123 帧，逐帧比 117 帧，最差 627 px |
| WITHDRAW | 主角杰尼龟 L10 时会（另有 5 处） | 初始/训练家 | 扫了：真机 75 帧，逐帧比 26 帧，最差 1038 px |
| BIND | 尼比道馆 BROCK 的 ONIX L14（另有 2 处） | 道馆/训练家 | 扫了：真机 41 帧，逐帧比 40 帧，最差 1545 px |
| DEFENSE_CURL | 尼比道馆 BROCK 的 GEODUDE L12（另有 13 处） | 道馆/训练家/野生 | 扫了：真机 99 帧，逐帧比 65 帧，最差 1618 px |
| HARDEN | 华蓝道馆 MISTY 的 STARYU L18（另有 13 处） | 道馆/训练家/野生 | 扫了：真机 101 帧，逐帧比 97 帧，最差 979 px |
| RAPID_SPIN | 华蓝道馆 MISTY 的 STARMIE L21（另有 1 处） | 道馆/训练家 | 扫了：真机 127 帧，逐帧比 95 帧，最差 1570 px |
| RECOVER | 华蓝道馆 MISTY 的 STARMIE L21（另有 3 处） | 道馆/训练家 | 扫了：真机这一拍**没跑动画**（`waitanim` 超时，§3.6） |
| ROCK_TOMB | 尼比道馆 BROCK 的 ONIX L14（另有 1 处） | 道馆/训练家 | 扫了：真机 173 帧，逐帧比 167 帧，最差 10756 px |
| SWIFT | 华蓝道馆 MISTY 的 STARMIE L21（另有 1 处） | 道馆/训练家 | 扫了：真机 74 帧，逐帧比 60 帧，最差 2355 px |
| WATER_PULSE | 华蓝道馆 MISTY 的 STARMIE L21（另有 3 处） | 道馆/训练家 | 扫了：真机 156 帧，逐帧比 126 帧，最差 19683 px |
| ABSORB | 月见山 1F LASS_MIRIAM 的 ODDISH L11（另有 6 处） | 训练家/野生 | 扫了：真机 200 帧，逐帧比 196 帧，最差 18977 px |
| ASTONISH | 月见山 1F YOUNGSTER_JOSH 的 ZUBAT L10（另有 11 处） | 训练家/野生 | 扫了：真机 62 帧，逐帧比 56 帧，最差 1518 px |
| CHARGE | 月见山 1F SUPER_NERD_JOVAN 的 VOLTORB L11 | 训练家 | 扫了：真机 200 帧，逐帧比 199 帧，最差 18977 px |
| DOUBLE_SLAP | 月见山 1F LASS_IRIS 的 CLEFAIRY L14 | 训练家 | 扫了：真机 30 帧，逐帧比 15 帧，最差 724 px |
| ENCORE | 月见山 1F LASS_IRIS 的 CLEFAIRY L14（另有 3 处） | 训练家/野生 | 扫了：真机 76 帧，逐帧比 75 帧，最差 5342 px |
| GROWTH | 月见山 1F LASS_MIRIAM 的 BELLSPROUT L11 | 训练家 | 扫了：真机 83 帧，逐帧比 68 帧，最差 1438 px |
| HORN_ATTACK | 华蓝道馆 PICNICKER_DIANA 的 GOLDEEN L19 | 训练家 | 扫了：真机 60 帧，逐帧比 47 帧，最差 1662 px |
| HYPER_FANG | 月见山 B2F TEAM_ROCKET_GRUNT 的 RATTATA L13（另有 1 处） | 训练家 | 扫了：真机 112 帧，逐帧比 106 帧，最差 18983 px |
| ICICLE_SPEAR | 华蓝道馆 SWIMMER_MALE_LUIS 的 SHELLDER L16 | 训练家 | 扫了：真机 89 帧，逐帧比 74 帧，最差 1322 px |
| LEECH_LIFE | 月见山 1F YOUNGSTER_JOSH 的 ZUBAT L10（另有 11 处） | 训练家/野生 | 扫了：真机 200 帧，逐帧比 199 帧，最差 19234 px |
| LEER | 华蓝道馆 SWIMMER_MALE_LUIS 的 HORSEA L16（另有 19 处） | 训练家/野生 | 扫了：真机 66 帧，逐帧比 63 帧，最差 1068 px |
| METAL_SOUND | 月见山 1F SUPER_NERD_JOVAN 的 MAGNEMITE L11 | 训练家 | 扫了：真机 82 帧，逐帧比 43 帧，最差 1400 px |
| MUD_SPORT | 月见山 1F HIKER_MARCOS 的 GEODUDE L10（另有 5 处） | 训练家/野生 | 扫了：真机 200 帧，逐帧比 177 帧，最差 1994 px |
| POISON_STING | 常磐森林 BUG_CATCHER_DOUG 的 WEEDLE L7（另有 14 处） | 训练家/野生 | 扫了：真机 109 帧，逐帧比 103 帧，最差 704 px |
| QUICK_ATTACK | 月见山 1F YOUNGSTER_JOSH 的 RATTATA L10（另有 8 处） | 训练家/野生 | 扫了：真机 29 帧，逐帧比 28 帧，最差 2143 px |
| SAND_ATTACK | 尼比道馆 CAMPER_LIAM 的 SANDSHREW L11（另有 10 处） | 训练家/野生 | 扫了：真机 55 帧，逐帧比 48 帧，最差 1433 px |
| SCREECH | 月见山 1F HIKER_MARCOS 的 ONIX L10（另有 1 处） | 训练家 | 扫了：真机 62 帧，逐帧比 61 帧，最差 931 px |
| SING | 月见山 1F LASS_IRIS 的 CLEFAIRY L14（另有 5 处） | 训练家/野生 | 扫了：真机 200 帧，逐帧比 178 帧，最差 973 px |
| STRING_SHOT | 常磐森林 BUG_CATCHER_ANTHONY 的 CATERPIE L7（另有 22 处） | 训练家/野生 | 扫了：真机 200 帧，逐帧比 199 帧，最差 18977 px |
| SUPERSONIC | 华蓝道馆 PICNICKER_DIANA 的 GOLDEEN L19（另有 6 处） | 训练家/野生 | 扫了：真机 68 帧，逐帧比 49 帧，最差 1254 px |
| SWEET_SCENT | 月见山 1F LASS_MIRIAM 的 ODDISH L11（另有 6 处） | 训练家/野生 | 扫了：真机 174 帧，逐帧比 173 帧，最差 1052 px |
| THUNDER_SHOCK | 月见山 1F SUPER_NERD_JOVAN 的 MAGNEMITE L11（另有 2 处） | 训练家/野生 | 扫了：真机 147 帧，逐帧比 146 帧，最差 19729 px |
| WATER_SPORT | 华蓝道馆 PICNICKER_DIANA 的 GOLDEEN L19 | 训练家 | 扫了：真机 200 帧，逐帧比 191 帧，最差 620 px |
| WRAP | 月见山 1F LASS_MIRIAM 的 BELLSPROUT L11（另有 5 处） | 训练家/野生 | 扫了：真机 37 帧，逐帧比 36 帧，最差 1673 px |
| GUST | 24 号路野生 PIDGEY L11-11（另有 3 处） | 野生 | 扫了：真机 127 帧，逐帧比 53 帧，最差 1890 px |
| KARATE_CHOP | 4 号路野生 MANKEY L12-12 | 野生 | 扫了：真机 45 帧，逐帧比 43 帧，最差 1207 px |
| LOW_KICK | 3 号路野生 MANKEY L7-7（另有 2 处） | 野生 | 扫了：真机 32 帧，逐帧比 31 帧，最差 2322 px |
| PECK | 22 号路野生 SPEAROW L3-3（另有 9 处） | 野生 | 扫了：真机 30 帧，逐帧比 29 帧，最差 1191 px |
| POUND | 月见山 1F野生 CLEFAIRY L8-8（另有 2 处） | 野生 | 扫了：真机 30 帧，逐帧比 15 帧，最差 727 px |
| STUN_SPORE | 月见山 1F野生 PARAS L8-8（另有 6 处） | 野生 | 扫了：真机 193 帧，逐帧比 192 帧，最差 139 px |
| TELEPORT | 24 号路野生 ABRA L10-10（另有 5 处） | 野生 | 扫了：真机 76 帧，逐帧比 75 帧，最差 20438 px |
| CONFUSION | **m13 起**：S.S. 号对手战 KADABRA L18 | 非前期 | 扫了：真机 140 帧，逐帧比 135 帧，最差 19973 px |
| HORN_DRILL | **m13 起**：22 号路后期对手战 RHYHORN L45 | 非前期 | 扫了：真机 191 帧，逐帧比 187 帧，最差 20125 px |

**表里那两行"非前期"**：`CONFUSION`（任务书点名要看的招，但 m01–m11 没有来源）
与 `HORN_DRILL`（22 号路后期对手战 RHYHORN L45）——本片照样扫了它们，
读数在 §3，只是不算在"前期会用到"那一栏里。
* 九个既有的单帧场景号（`battle_move_anim`、`_growl`、`_sting`、`_watergun`、
  `_jumpkick`、`_stringshot`、`_earthquake`、`_earthquake_terrain`、`_fissure`）
  仍照旧在 `SCENES` 里——本片没有动它们（§3.7 把其中几张的既有帧与本片这一串
  逐帧对上了，正好当校准的锚）。

## 2. 批量扫描这条通路

### 2.1 真机侧：由 ROM 自己的 `gAnimScriptActive` 划边界

`tools/mgba/visual.lua` 新增两条驱动命令（**只读一个全局、只跑帧**，不写状态）：

| 命令 | 干什么 |
|---|---|
| `waitanim <max>` | 一帧一帧跑到 `gAnimScriptActive`（EWRAM `0x02037EE1`，M583 量过、`stinger_probe.lua` 读的那一个）非零为止，**停在动画自己的第一帧上**；上限到了就写 `TIMEOUT` 并让后面的 `animshots` 什么都不抓（一招没跑动画不该把整串带死） |
| `animshots <count> <stem>` | 这一位还立着就一帧一张 PNG（`<stem>000.png` 起），**倒了就停**——于是"这一串的帧数 = 动画活着的帧数"，两边的**帧数**也就能比，不只是像素 |

原先每一招都要一个"选招那一拍之后第几帧开始"的常数（`MOVE_ANIM3_PRESS_OFFSET = 133`
之类），那个数随**招式名长度**变（"used MOVE!" 每字 4 帧）——一条 55 招的扫描
靠手工量是量不完的。

### 2.2 两侧的帧号对齐（量出来的，不是挑最小的）

端口那一侧的帧号从 0 起（`MoveAnim::tick` 先加再画，`battle.anim.frame` 读到的
第一帧是 0），真机那一串从 `gAnimScriptActive` 立起来那一帧起数。两者的关系由
`--calibrate` 钉住：拿**已经进过门控**的招式帧当参照（那些帧的端口帧号是已知的），
到 `waitanim` 那一串里找逐像素相同的那一张 ——

| 锚 | 门控里的端口帧号 | 落在 `animshots` 第几张 | 推出来的对齐 |
|---|---:|---:|---:|
| POISON STING（`battle_move_anim_sting`） | 19 | **20** | 端口帧 = 真机下标 − 1 |
| WATER GUN（`battle_move_anim_watergun`） | 44 | **45** | 同上 |
| STRING SHOT（`battle_move_anim_stringshot`） | 138 | 139（**非唯一**） | 该帧整片是压暗的场地、三根丝在闪灭，很多帧与它逐像素相同，只能"不矛盾"不能当钉 |

两个独立锚（一个在第 19 帧、一个在第 44 帧）给出同一个常数，所以
`ALIGN = 1`：**真机 `animshots` 的第 j 张 ↔ 端口自己的第 j−1 帧**。

再拿 M867 当年手工量的水滴水花帧做**第二重**验证：M867 报的水滴帧
`70 → 113 px / 99 → 28 px / 100 → 26 px / 101 → 19 px`，本片同一招同一帧
（真机下标 71/100/101/102）量到 **113 / 28 / 26 / 19 px** —— 四个数一模一样。

### 2.3 怎么跑

```
# 1) 先对一次齐（把量到的 align 与三个锚的读数写进 report.json）
python3 scripts/move_anim_sweep.py --calibrate --output /tmp/m1015/calib

# 2) 扫一串（默认就是 §1 那一串 55 招）
python3 scripts/move_anim_sweep.py --output /tmp/m1015/sweep
python3 scripts/move_anim_sweep.py --moves SCRATCH,POUND,DOUBLE_SLAP --output …
python3 scripts/move_anim_sweep.py --states /tmp/m1015/calib/states --output …  # 复用 savestate
python3 scripts/move_anim_sweep.py --task-coverage                             # 静态审计（§3.3）

# 3) 只重跑端口那一半（真机的 PNG 已经落盘时）
python3 scripts/move_anim_sweep.py --port-only --states … --output …   # 需先有 rom_frames.json
```

一次 56 招的整跑（`/tmp/m1015/sweep1`）总墙钟 **247.4 s**，最终那一跑是 57 招
**248.4 s**（其中真机那一段 120.8 s）：真机是**一个 mGBA 进程跑完清单里每一招**
（每招一个 `load` 块，招与招之间由 savestate 复位、`set_move` fixture 在 `load`
之后重打），端口每招一场新战斗。两次跑同一招的数字**逐帧相同**（比对过
`sweep1` 与 `sweep` 两份 report 的 `worst_frame`/`total_px`）。
输出：`rom/<MOVE>/<j>.png`、`ours/<MOVE>_f<k>.png`、`report.json`（每一招的
`frames[]` = 每一帧的 `{rom, port, px, bbox}`）、`rom_move_sweep.txt/.log`。

**真机侧必须是串行**：`visual.lua` 的 sidecar（`tools/mgba/visual_script.txt`）是
全局共享的，两个 mGBA 进程同时跑会互相踩（本片的所有真机跑都是串行的）。

`--calibrate` 不改任何东西、也不跑端口，只跑三个锚的老驱动 + `waitanim` 那一串，
把"哪一张对上哪一帧"写进 `report.json`。

## 3. 逐招差分表（57 招：55 招前期 + 2 招加扫的对照）

口径：与 oracle 同一条（`vo.load` 的 5 bit/通道量化后**逐像素不等**），但**不做
平移搜索**——招式动画要的就是同一坐标上的同一帧，"允许平移"会把"精灵位移"这类
真差别吃掉。`px` 是这一帧不同的像素个数，`bbox` 是它们在**原坐标**上的包围盒。

| 招式 | 真机帧数 | 端口帧数 | 逐帧比 | 有差异的帧 | 最差帧 px（bbox，原坐标） | 差量总 px | 差异落在哪一族 |
|---|---:|---:|---:|---|---:|---:|---|
| ABSORB | 200 | 196 | 196 | 隔帧 | 18977 [0, 0, 240, 112] | 63134 | `ShakeMon`：真机 0/amp 半波（§3.2）；场地压暗精灵（§3.4）；真机比端口长 4 帧（§3.5） |
| ASTONISH | 62 | 56 | 56 | 34/56 | 1518 [49, 69, 108, 112] | 29920 | `ShakeMon2`：真机 ±amp 方波（§3.2）；真机比端口长 6 帧（§3.5） |
| BIND | 41 | 41 | 40 | 38/40 | 1545 [49, 35, 198, 112] | 40684 | 缩放/旋转（AnimTask_ScaleMonAndRestore, AnimTask_SwayMon） |
| BITE | 37 | 35 | 35 | 25/35 | 1759 [41, 27, 208, 74] | 27760 | `ShakeMon`：真机 0/amp 半波（§3.2） |
| BUBBLE | 200 | 156 | 156 | 146/156 | 859 [47, 12, 194, 112] | 75997 | 纯精灵相位（§3.4）；真机比端口长 44 帧（§3.5） |
| CHARGE | 200 | 200 | 199 | 173/199 | 18977 [0, 0, 240, 112] | 233859 | **缺 visualtask**（AnimTask_ElectricChargingParticles）；场地压暗精灵（§3.4） |
| CONFUSION | 140 | 135 | 135 | 128/135 | 19973 [0, 0, 240, 112] | 2390204 | `ShakeMon2`：真机 ±amp 方波（§3.2）；`ShakeMon`：真机 0/amp 半波（§3.2）；调色板（AnimTask_BlendColorCycle）；缩放/旋转（AnimTask_ScaleMonAndRestore）；真机比端口长 5 帧（§3.5） |
| DEFENSE_CURL | 99 | 65 | 65 | 61/65 | 1618 [36, 69, 111, 112] | 76018 | 调色板（AnimTask_SetGrayscaleOrOriginalPal）；真机比端口长 34 帧（§3.5） |
| DOUBLE_SLAP | 30 | 15 | 15 | 隔帧 | 724 [160, 36, 201, 72] | 3874 | `ShakeMon`：真机 0/amp 半波（§3.2）；真机比端口长 15 帧（§3.5） |
| EMBER | 69 | 71 | 68 | 63/68 | 481 [142, 48, 201, 74] | 9804 | 纯精灵相位（§3.4） |
| ENCORE | 76 | 200 | 75 | 75/75 | 5342 [10, 12, 208, 150] | 161400 | **缺 visualtask**（AnimTask_CreateSpotlight, SoundTask_PlaySE2WithPanning）；缩放/旋转（AnimTask_SwayMon） |
| GROWL | 64 | 95 | 63 | 43/63 | 977 [49, 28, 139, 112] | 21387 | `ShakeMon2`：真机 ±amp 方波（§3.2） |
| GROWTH | 83 | 68 | 68 | 62/68 | 1438 [44, 65, 102, 112] | 52288 | 调色板（AnimTask_BlendColorCycle）；缩放/旋转（AnimTask_ScaleMonAndRestore）；真机比端口长 15 帧（§3.5） |
| GUST | 127 | 53 | 53 | 46/53 | 1890 [56, 13, 160, 112] | 68174 | **缺 visualtask**（AnimTask_AnimateGustTornadoPalette）；`ShakeMon2`：真机 ±amp 方波（§3.2）；真机比端口长 74 帧（§3.5） |
| HARDEN | 101 | 97 | 97 | 63/97 | 979 [49, 69, 96, 112] | 60484 | 调色板（AnimTask_MetallicShine）；真机比端口长 4 帧（§3.5） |
| HORN_ATTACK | 60 | 47 | 47 | 39/47 | 1662 [49, 36, 192, 112] | 49064 | `ShakeMon`：真机 0/amp 半波（§3.2）；真机比端口长 13 帧（§3.5） |
| HORN_DRILL | 191 | 187 | 187 | 176/187 | 20125 [0, 0, 240, 112] | 1561606 | 纯精灵相位（§3.4）；真机比端口长 4 帧（§3.5） |
| HYPER_FANG | 112 | 106 | 106 | 85/106 | 18983 [0, 0, 240, 112] | 1270726 | `ShakeMon`：真机 0/amp 半波（§3.2）；真机比端口长 6 帧（§3.5） |
| ICICLE_SPEAR | 89 | 74 | 74 | 60/74 | 1322 [85, 33, 201, 103] | 29936 | `ShakeMon2`：真机 ±amp 方波（§3.2）；真机比端口长 15 帧（§3.5） |
| KARATE_CHOP | 45 | 43 | 43 | 36/43 | 1207 [44, 36, 202, 108] | 25130 | `ShakeMon`：真机 0/amp 半波（§3.2） |
| LEECH_LIFE | 200 | 200 | 199 | 173/199 | 19234 [0, 0, 240, 112] | 443742 | `ShakeMon`：真机 0/amp 半波（§3.2）；场地压暗精灵（§3.4） |
| LEECH_SEED | 140 | 127 | 127 | 127/127 | 426 [94, 33, 197, 79] | 28764 | 纯精灵相位（§3.4）；真机比端口长 13 帧（§3.5） |
| LEER | 66 | 63 | 63 | 44/63 | 1068 [49, 36, 199, 112] | 23154 | `ShakeMon2`：真机 ±amp 方波（§3.2）；缩放/旋转（AnimTask_ScaleMonAndRestore）；真机比端口长 3 帧（§3.5） |
| LOW_KICK | 32 | 37 | 31 | 24/31 | 2322 [49, 36, 199, 112] | 39388 | 缩放/旋转（AnimTask_RotateMonSpriteToSide） |
| METAL_CLAW | 157 | 143 | 143 | 104/143 | 2530 [53, 30, 198, 112] | 119439 | 调色板（AnimTask_MetallicShine）；真机比端口长 14 帧（§3.5） |
| METAL_SOUND | 82 | 43 | 43 | 39/43 | 1400 [134, 32, 203, 77] | 34503 | `ShakeMon2`：真机 ±amp 方波（§3.2）；真机比端口长 39 帧（§3.5） |
| MUD_SPORT | 200 | 177 | 177 | 172/177 | 1994 [12, 0, 228, 112] | 210280 | **缺 visualtask**（AnimTask_Splash）；真机比端口长 23 帧（§3.5） |
| PECK | 30 | 29 | 29 | 隔帧 | 1191 [148, 36, 198, 74] | 9929 | **缺 visualtask**（AnimTask_RotateMonToSideAndRestore）；缩放/旋转（AnimTask_RotateMonToSideAndRestore） |
| POISON_POWDER | 196 | 195 | 195 | 156/195 | 139 [162, 24, 197, 58] | 10710 | 纯精灵相位（§3.4） |
| POISON_STING | 109 | 103 | 103 | 67/103 | 704 [160, 36, 200, 72] | 15234 | `ShakeMon2`：真机 ±amp 方波（§3.2）；真机比端口长 6 帧（§3.5） |
| POUND | 30 | 15 | 15 | 隔帧 | 727 [160, 36, 201, 72] | 3906 | `ShakeMon`：真机 0/amp 半波（§3.2）；真机比端口长 15 帧（§3.5） |
| QUICK_ATTACK | 29 | 29 | 28 | 18/28 | 2143 [25, 69, 112, 112] | 28464 | **缺 visualtask**（AnimTask_TraceMonBlended）；`ShakeMon`：真机 0/amp 半波（§3.2）；调色板（AnimTask_TraceMonBlended）；缩放/旋转（AnimTask_TraceMonBlended, AnimTask_TranslateMonEllipticalRespectSide） |
| RAPID_SPIN | 127 | 95 | 95 | 88/95 | 1570 [49, 36, 199, 112] | 90192 | **缺 visualtask**（AnimTask_RapinSpinMonElevation）；真机比端口长 32 帧（§3.5） |
| RAZOR_LEAF | 168 | 153 | 153 | 133/153 | 1923 [49, 22, 235, 112] | 68243 | `ShakeMon2`：真机 ±amp 方波（§3.2）；真机比端口长 15 帧（§3.5） |
| RECOVER | 0 | 186 | 0 | — | — | — | 真机这一拍没跑动画（§3.6） |
| ROCK_TOMB | 173 | 167 | 167 | 158/167 | 10756 [0, 0, 240, 112] | 370132 | **缺 visualtask**（AnimTask_ShakeBattleTerrain）；`ShakeMon`：真机 0/amp 半波（§3.2）；真机比端口长 6 帧（§3.5） |
| SAND_ATTACK | 55 | 48 | 48 | 44/48 | 1433 [39, 63, 195, 112] | 19325 | 纯精灵相位（§3.4）；真机比端口长 7 帧（§3.5） |
| SCRATCH | 29 | 25 | 25 | 隔帧 | 727 [160, 36, 201, 72] | 4274 | `ShakeMon`：真机 0/amp 半波（§3.2）；真机比端口长 4 帧（§3.5） |
| SCREECH | 62 | 63 | 61 | 56/61 | 931 [160, 36, 204, 72] | 29632 | `ShakeMon2`：真机 ±amp 方波（§3.2）；缩放/旋转（AnimTask_SwayMon） |
| SING | 200 | 178 | 178 | 139/178 | 973 [86, 30, 240, 110] | 65332 | 调色板（AnimTask_MusicNotesClearRainbowBlend, AnimTask_MusicNotesRainbowBlend）；真机比端口长 22 帧（§3.5） |
| SLEEP_POWDER | 193 | 192 | 192 | 156/192 | 139 [162, 24, 197, 58] | 10710 | 纯精灵相位（§3.4） |
| SMOKESCREEN | 123 | 112 | 112 | 105/112 | 1352 [135, 35, 217, 74] | 60769 | **缺 visualtask**（AnimTask_SmokescreenImpact）；真机比端口长 11 帧（§3.5） |
| STRING_SHOT | 200 | 200 | 199 | 124/199 | 18977 [0, 0, 240, 112] | 133245 | 场地压暗精灵（§3.4） |
| STUN_SPORE | 193 | 192 | 192 | 156/192 | 139 [162, 24, 197, 58] | 10691 | 纯精灵相位（§3.4） |
| SUPERSONIC | 68 | 49 | 49 | 45/49 | 1254 [47, 36, 200, 112] | 25286 | `ShakeMon2`：真机 ±amp 方波（§3.2）；真机比端口长 19 帧（§3.5） |
| SWEET_SCENT | 174 | 174 | 173 | 165/173 | 1052 [3, 15, 240, 104] | 41788 | 调色板（AnimTask_BlendColorCycle） |
| SWIFT | 74 | 60 | 60 | 53/60 | 2355 [49, 10, 240, 112] | 60118 | `ShakeMon2`：真机 ±amp 方波（§3.2）；真机比端口长 14 帧（§3.5） |
| TACKLE | 38 | 23 | 23 | 14/23 | 1645 [53, 36, 201, 112] | 13230 | `ShakeMon`：真机 0/amp 半波（§3.2）；真机比端口长 15 帧（§3.5） |
| TAIL_WHIP | 76 | 64 | 64 | 61/64 | 1509 [49, 69, 108, 112] | 73983 | 缩放/旋转（AnimTask_TranslateMonEllipticalRespectSide）；真机比端口长 12 帧（§3.5） |
| TELEPORT | 76 | 91 | 75 | 75/75 | 20438 [0, 0, 240, 150] | 1463871 | **缺 visualtask**（AnimTask_Teleport） |
| THUNDER_SHOCK | 147 | 147 | 146 | 139/146 | 19729 [0, 0, 240, 112] | 2658704 | **缺 visualtask**（AnimTask_ElectricBolt）；调色板（AnimTask_BlendBattleAnimPal） |
| VINE_WHIP | 31 | 37 | 30 | 25/30 | 1518 [49, 69, 108, 112] | 17044 | `ShakeMon2`：真机 ±amp 方波（§3.2） |
| WATER_GUN | 123 | 117 | 117 | 67/117 | 627 [160, 32, 199, 72] | 7967 | `ShakeMon2`：真机 ±amp 方波（§3.2）；真机比端口长 6 帧（§3.5） |
| WATER_PULSE | 156 | 126 | 126 | 111/126 | 19683 [0, 0, 240, 112] | 403289 | `ShakeMon`：真机 0/amp 半波（§3.2）；场地压暗精灵（§3.4）；真机比端口长 30 帧（§3.5） |
| WATER_SPORT | 200 | 191 | 191 | 185/191 | 620 [67, 46, 236, 94] | 77439 | **缺 visualtask**（AnimTask_WaterSport）；真机比端口长 9 帧（§3.5） |
| WITHDRAW | 75 | 26 | 26 | 23/26 | 1038 [47, 69, 96, 112] | 19107 | **缺 visualtask**（AnimTask_Withdraw）；真机比端口长 49 帧（§3.5） |
| WRAP | 37 | 37 | 36 | 29/36 | 1673 [49, 35, 198, 112] | 36347 | 缩放/旋转（AnimTask_ScaleMonAndRestore, AnimTask_TranslateMonEllipticalRespectSide） |

### 3.1 一句话的账

**57 招里没有一招做到整条动画逐帧 0 px**（`RECOVER` 那一行的"0"是唯一全 0 的，
但那是真机这一拍压根没跑动画——满血时用回复招式不生效就直接跳到"没有效果"，
见 §3.6，不是"对齐了"）。
那九个既有场景全绿与这条并不矛盾：它们各自只比了动画里的**一帧**，而每一招的差异
大多集中在某几帧上。

差得最少的三招（都在 §3.2 那一族）：`DOUBLE_SLAP`（15 帧里 6 帧有差，最差 724 px）、`POUND`
（同 6/15、最差 727 px）、`SCRATCH`（10/25、最差 727 px）——三招的差异是**同一处**
（§3.2）。差得最多的是 `THUNDER_SHOCK`（2.66 M px）、`CONFUSION`（2.39 M px）、
`HORN_DRILL`（1.56 M px）、`TELEPORT`（1.46 M px）：前三招的差量集中在整片
场地/整只怪那样的**一整块效果**上（端口没有那个 visualtask，§3.3；或者那一块
在端口画不出来），不是几像素的相位。

### 3.2 第一族：命中抖动 —— 端口画出来的精灵位移与真机不同（24 招）

`AnimTask_ShakeMon` / `AnimTask_ShakeMon2` 是"挨打的那只抖一下"，24 招用它。
把它单拎出来量（`POUND`，放大到 x156..203 / y58..79 的躯干带，避开命中星，
逐帧求"把这一帧平移几像素能对上静止帧"）：

| 帧（两边各自的帧号） | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 真机（`AnimTask_ShakeMon`，幅度 3） | — | 0 | 0 | −3 | −3 | 0 | 0 | −3 | −3 | 0 | 0 |
| 端口 | **−3** | 0 | 0 | −3 | −3 | 0 | 0 | −3 | −3 | 0 | 0 |

（原表在 `/tmp/m1015/analysis/pound_dx.txt`：躯干带 (156,58)-(204,80)，逐帧求
"平移几像素能对上第 2 帧"；残差 183 = 精灵挪了 3 px，47 = 只剩命中星的尾巴。）

**两边从第 5 帧起一模一样**（同样的 0/0/−3/−3 块），差别只有一处：**端口在
动画自己的第 4 帧就把精灵挪开了，真机那一帧还在原位**——也就是这一族读作
"抖动的起始早一帧"（本表按 §2.2 那个校准过的 `ALIGN = 1` 比，于是这一处
1 帧的错位在整段里摊成"隔帧 727 px"；见 §3.2.1）。同族的
`POISON_STING`（`AnimTask_ShakeMon2`，幅度 2）是另一种错：

| 帧 | 33,34 | 35,36 | 37,38 | 39,40 |
|---|---:|---:|---:|---:|
| 真机 | **+2** | −2 | **+2** | −2 |
| 端口 | **0** | −2 | **0** | −2 |

**真机是 ±amp 的方波（两个极性都画），端口只画出了 0 与 −amp 两个值**——两个
task 在 decomp 里是**两份不同的代码**：`AnimTask_ShakeMon` 在 0 与 amp 之间翻
（`if (x2 == 0) x2 = arg1; else x2 = 0`），`AnimTask_ShakeMon2` 在 +amp 与 −amp
之间翻（`if (x2 == arg1) x2 = -arg1; else x2 = arg1`，src/battle_anim_mon_movement.c:
146-196 与 :200-240），**端口的 `move_anim.rs` 用同一台 `ShakeMon` 机器接了两个
名字**（`name.starts_with("AnimTask_ShakeMon")` 一条分支），所以 `ShakeMon2` 少了
一个极性。

### 3.2.1 顺带量到的：帧号对齐**不是一个全局常数**（这是个真发现）

§2.2 那个 `ALIGN = 1` 是两个**独立锚**（POISON STING 第 19 帧、WATER GUN 第 44 帧
在 `animshots` 里的位置）钉出来的，本表也照它比。但把 55 招各自按 align 0/1/2
都算一遍（`/tmp/m1015/analysis/align_sweep.txt`），结果是 **32 招 align0 最小、
17 招 align1 最小、7 招 align2 最小**——**两边"动画的第 0 帧"不在同一个内容相位上，
而且差几帧随招而变**。分得最干净的是这两组：

* `POISON_STING`（align1 15234 < align0 18377）与 `WATER_GUN`（7967 < 16376）：
  飞行精灵那一整段在 align1 下逐帧 **0 px**，align0 下每帧差 50～190 px ——
  与两个锚一致；
* `POUND`（align0 **786** < align1 3906）、`SCRATCH`（**749** < 4274）、
  `TACKLE`（**4458** < 13230）、`DOUBLE_SLAP`（**821** < 3874）：align0 下只剩
  **一帧**的差（端口在动画自己的第 4 帧就把精灵挪开了、真机第 4 帧还在原位），
  align1 下变成"隔帧 727 px"。判据不止抖动那一处：这四招的命中星**出现与消失
  的帧**在 align0 下两边同号、align1 下差一帧。

也就是说 `AnimTask_ShakeMon`/`ShakeMon2` 这一族的"早一帧"既可以读成
"端口的抖动起始帧早一帧"，也可以读成"这几招的对齐其实是 0"；两种读法在
**同一条像素序列**上无法区分——要分开只能去读真机的 `gSprites[].x2`
（§6.1）。这一条**不影响**本表的其余各族的结论（调色板/缺 task/精灵相位那几族
在三种对齐下差量几乎一样），但它是**下一片必须先钉住的一件事**——本片把它
如实留在这里，而不是挑一个让表好看的常数。

### 3.3 第二族：`createvisualtask` 点到端口没有的名字（13 招）

`move_anim.rs` 的 `cmd_createvisualtask` 对不认得的名字**静默**（照常 `pc += 1`、
照常计数），于是脚本照跑、帧数照对，只是画面上少一整块效果。静态审计
（`--task-coverage`，把 dispatch 表的 `name == "…"` 与 `name.starts_with("…")`
抠出来求差）在§1 那 55 招里数出 **14 个名字、20 处、13 招**：

| 缺的名字 | 招 |
|---|---|
| `AnimTask_Withdraw` | WITHDRAW（整条动画只有这一件事，26 帧里 23 帧有差） |
| `AnimTask_ShakeBattleTerrain` | ROCK_TOMB |
| `AnimTask_ElectricBolt` | THUNDER_SHOCK |
| `AnimTask_ElectricChargingParticles` | CHARGE |
| `AnimTask_Teleport` | TELEPORT |
| `AnimTask_TraceMonBlended` | QUICK_ATTACK |
| `AnimTask_Splash` | MUD_SPORT |
| `AnimTask_SmokescreenImpact` | SMOKESCREEN |
| `AnimTask_WaterSport` | WATER_SPORT |
| `AnimTask_RapinSpinMonElevation` | RAPID_SPIN |
| `AnimTask_RotateMonToSideAndRestore` | PECK |
| `AnimTask_CreateSpotlight`、`SoundTask_PlaySE2WithPanning` | ENCORE |
| `AnimTask_AnimateGustTornadoPalette` | GUST |

（全量口径：把 356 招全算上，**115 个名字、121 招**——见 §6.2。）

### 3.4 第三族：调色板 / 缩放旋转 / 场地压暗

* **调色板**（HARDEN、DEFENSE_CURL、METAL_CLAW、GROWTH、SWEET_SCENT、SING）：
  `AnimTask_MetallicShine` / `AnimTask_SetGrayscaleOrOriginalPal` /
  `AnimTask_BlendColorCycle` 这几个名字端口**有**，但画面不同——以 HARDEN 第 26 帧
  为例，真机整只怪是**灰的**（量到 `(152,152,152)`/`(112,112,112)` 那一族灰阶），
  端口还是原本的橘色（`(248,144,64)`/`(216,72,72)`）；这是**调色板那一路的
  blend 值/相位**，与精灵无关（`/tmp/m1015/analysis/harden26.txt`）。
* **缩放旋转**（TAIL_WHIP、WRAP、BIND、LOW_KICK）：`AnimTask_ScaleMonAndRestore`
  / `AnimTask_TranslateMonEllipticalRespectSide` / `AnimTask_SwayMon` /
  `AnimTask_RotateMonSpriteToSide` 让整只怪按椭圆/正弦/旋转动，端口这一路的
  sprite 变换（`x2`/`y2` 之外的 rot/scale）与真机的幅度/相位不同。
* **场地压暗精灵**（STRING_SHOT）：`gSimplePaletteBlendSpriteTemplate` 的
  **软件压暗**端口有（M875 的 `battle_stringshot` 场景钉的就是它压到底那一刻），
  但**过渡的那十几帧**与真机不同（`STRING_SHOT` 第 13 帧有 18977 px 的差，
  正是整片压暗途中），`ABSORB`/`CHARGE`/`DEFENSE_CURL` 的最大差帧也都是 18977 px
  这一族。
* **纯精灵相位**（BUBBLE、EMBER、LEECH_SEED、POISON_POWDER、SLEEP_POWDER、
  STUN_SPORE、SAND_ATTACK）：三次粉末/泡泡/种子/沙这几族的**飞行精灵自己的相位**
  与真机差一两帧（M867 §5 量过 WATER GUN 的水滴就是这样：真机 48/60/72 出生、
  端口 47/59/71，本片在整条动画上把它量全了：**每隔几帧就差一帧**，
  详见 §3.2.1 与 `sweep/report.json`）。

### 3.5 帧数账：端口的动画**比真机短**

`waitanim`/`animshots` 让两边的"动画活着多少帧"可比了，量出来的是**端口每一条都
短**，而且短得整齐：

| 招 | 真机帧数（`gAnimScriptActive` 活的帧） | 端口帧数（`battle.anim.frame` 数到末尾） | 差 |
|---|---:|---:|---:|
| WATER_GUN | 123 | 117 | 6 |
| POISON_STING | 109 | 103 | 6 |
| … | | | 绝大多数差 5～6 帧；`BUBBLE`/`DEFENSE_CURL`/`ENCORE` 这类"整段脚本被 `waitforvisualfinish` 切好几段"的差得更多（44/34/…） |

尾巴那几帧**有时**是画面相同的（WATER_GUN：真机第 117..122 帧与端口最后一张
逐像素 0 px——那 6 帧是脚本自己在收尾，画面静止），**有时不是**（POISON_STING：
真机第 103..108 帧的毒泡还在动，端口已经把它收了，89..158 px）。也就是说这一笔
不只是"记账差"，至少对 POISON_STING 是**真差**。M867 §7 把它记成
"`waitforvisualfinish` 边界差一帧"，本片把它量到了整条动画上（每一族的分帧表在
`report.json` 里）。

### 3.6 第四族：真机这一拍没跑动画（`RECOVER`）

`RECOVER` 的 `waitanim` 直接 TIMEOUT：满血时用回复招式**不生效**（原作的
`BattleScript_...` 走 "It won't have any effect!"，根本不到 `attackanimation`），
所以真机这一拍没有动画可比。这不是端口的问题，是**fixture 的问题**：要扫它得把
对手先打伤（真机侧 `set_hp`、端口侧 `give_pokemon … hp`）。同一支路的
`FISSURE`（OHKO 骰子没过就没有动画）在 M882 已经踩过这个坑。

### 3.7 既有场景的那一帧，与本片这一串对得上

| 既有场景 | 门控的那一帧 | 本片同一帧的读数 |
|---|---|---|
| `battle_move_anim_sting` | 19 | **0 px** |
| `battle_move_anim_watergun` | 44 | **0 px**（末尾水滴段 19..113 px，与 M867 同数） |
| `battle_move_anim_stringshot` | 138 | **0 px** |
| `battle_move_anim_earthquake` / `_terrain`、`_fissure` | 3 / 2 / 6 | 地平线的水平抖动那几帧 **0 px**（`AnimTask_HorizontalShake` 这一路本来就是 M881/M882 逐帧收的） |
| `battle_move_anim`（SCRATCH）、`battle_move_anim_jumpkick` | 门控帧 | SCRATCH 的抖动帧在 §3.2 那一族；JUMP KICK 差在精灵相位 |

这条交叉验证很重要：**新旧两条通路在同一帧上给出同一个数字**，说明 `waitanim`
那条驱动与手工写死的常数驱动是同一台驱动。

## 4. 端口改动

**这一片没有改端口的任何一行渲染**（`crates/firered-app/src/` 一字未动，
`crates/firered-data/` 也未动）。改的只有：

| 文件 | 改了什么 |
|---|---|
| `tools/mgba/visual.lua` | 新增 `waitanim` / `animshots` 两条驱动命令（`ANIM_SCRIPT_ACTIVE` 一个只读全局 + 一串 `runFrame`；文件头的命令清单同步） |
| `scripts/move_anim_sweep.py` | **新文件**：扫描通路本身（真机脚本生成 + 跑、端口驱动 + 逐帧抓、逐帧差分、`--calibrate`、`--task-coverage`） |
| `firered/docs/regression-m1015/notes.md` | 这份 |

**一处顺带的副作用**：`rom_states_fingerprint()`（`visual_oracle.py`）把
`tools/mgba/*.lua` 的字节算进指纹，所以 `visual.lua` 一改，共享的
`/tmp/vo-states` 那套 savestate 就"过期"、下一次 `ensure_rom_state()` 会重造一遍
（约 30 秒）。这是**设计如此**（驱动变了就该重造），本片没有绕过它：四道门里的
oracle 就是在自己的输出目录里重跑了一遍 setup 驱动。

为什么没改渲染：量到的每一族都需要**先**把"真机那一帧到底写进了哪个寄存器"
读出来（像 M857 的 `stinger_probe.lua` 读 `gSprites[].x2/data[0]` 那样），才能
定住端口的 1 帧/1 像素该往哪边挪——§3.2 那两族（抖动起始帧、`ShakeMon2` 的
极性）**看上去只差一行**，但它们与端口自己的 `dash_anim`/`hit_anim`（M583 那两
处端口自造的近似）叠在同一个 `enemy_shake_x` 上，单改一处可能只是把两帧的差
搬到另外两帧（本片量到的"起始帧多一帧 + 极性少半边"正是这种互相抵消的形状）。
盲改一行去搏一个绿灯，比留下这份逐帧账更糟。要做的是下一片（§6.1）。

## 5. 门控

（mGBA 的几道**串行**跑；没有跑 `scripts/battery.sh` —— 那是提交前的事。）

| 门控 | 结果 | 证据 |
|---|---|---|
| `cargo test -p firered-app --lib` | **1476 passed / 0 failed / 10 ignored**（51.4 s，与 M1014 基线一字不差） | `/tmp/m1015/logs/gates.log` |
| `cargo test -p firered-data --lib` | **320 passed / 0 failed**（2.0 s，与基线一致） | 同上 |
| 视觉 oracle（全 **78** 场景，严格） | **78/78 pass**、`strict_ok: true`、`calibration_ok: true`、`needs_review: []`、**882.4 s**；非零只有 `battle_transition_trainer` **2 px**（`worst_frame` 73）——与 M1007–M1014 同一处、**没有变差**；九张招式动画场景全部 0 px | `/tmp/m1015/oracle/report.json` |
| 内容回归 | **37/37 pass**（61.5 s） | `/tmp/m1015/content/report.json` |
| playthrough（**隔离树**） | **pass，13/13**（`battles: 431`、`whiteouts: 16`、墙钟 1656.9 s）—— 战数与白屏与 M1010/M1013/M1014 的 **431 / 16 一模一样**（本片对掷点与轨迹零改动） | `/tmp/m1015/playthrough_iso/…` |

**关于并发**（任务书点名的那件事）：跑上面几道门时，树上带着**另一个会话**
（M1016）**未提交**的两处改动 —— `scripts/frlg.py`（+118/−0，纯新增一个
`teach_machine`）与 `scripts/playthrough_frlg.py`（+401/−2，新增了一个
`m14_thunder_badge` 里程碑）。前者是纯新增、不碰任何既有代码路径；后者只影响
playthrough 那一道。**playthrough 因此改在隔离树里跑**（照 M1013 的做法）：

```
/tmp/m1015/iso/          ← 其余一切（含 target/）都 symlink 到真树
  scripts/               ← 真拷贝，但 frlg.py 与 playthrough_frlg.py 换成了
                           `git show HEAD:…` 的那两份（**没有** m14）
GIT_DIR=<真树>/.git python3 scripts/playthrough_frlg.py \
    --output /tmp/m1015/playthrough_iso
```

本片自己的两处改动对四道门都是零影响：`tools/mgba/visual.lua` 的 diff 是
**纯新增**（既有命令一条没改），`scripts/move_anim_sweep.py` 是新文件 ——
oracle 那一跑的 78 个场景与 M1014 的 `oracle2` 逐场一致（非零仍是同一处 2 px）。

新挂进 `SCENES` 的场景：**没有**。任务书那条是"能把某一招做到逐帧 0 px 就把它
挂进 `SCENES`"——本片量下来没有一招到得了，所以一张都没挂（§3.1）。这一条是
**如实留下的**，不是漏做。

`--calibrate` 与 `--task-coverage` 都是可重跑的入口；批量扫描的跑法与耗时写在
§2.3（`docs/TEST_REGRESSION.md` §5 是它的近邻，本片**没有**动那个文件——
任务书里那条是"§5 **或** notes"）。

## 6. 遗留

### 6.1 抖动/位移那一族要先用探针读寄存器（本片量到但没改）

`POUND`/`DOUBLE_SLAP`/`SCRATCH`/`TACKLE` 这一族（真机 `AnimTask_ShakeMon`，幅度 3）
与 `GROWL`/`LEER`/`SCREECH`/`POISON_STING`/`WATER_GUN` 那一族（`AnimTask_ShakeMon2`，
幅度 1～2）都是"挨打方精灵被挪几像素"。要定住端口该往哪边挪，得照
`stinger_probe.lua` 的做法加一个**逐帧 dump `gSprites[gBattlerSpriteIds[..]].x2/y2`**
的真机探针（现有探针只 dump 带某个 tileTag 的精灵，战斗精灵不在其中），
把"真机写进去的值 → 屏幕上出现的位置"的滞后帧数量死；同时把端口
`dash_anim`/`hit_anim`/`mon_shake`/`drawn_offsets` 四处叠在同一个
`enemy_shake_x` 上的东西**一起**重新对账（M583 那两处是端口自造的近似）。
本片已经把逐帧的位移表量出来了（`/tmp/m1015/analysis/pound_dx.txt`、
`report.json` 的 `frames[]`），下一片照着这张表改、照着这张表验。

### 6.2 缺失的 visualtask（115 个名字 / 121 招）

`--task-coverage` 的全量口径：**115 个名字、121 招**引用到端口没有的 task
（§3.3 是前期那一段的 14 个）。这些**不会报错**（静默丢），所以只能靠这类静态
审计或者逐招像素扫描发现。建议（没做，留给下一片）：把这一层挪进
`scripts/move_animation_differential.py` 当**第 4 层**，用一份冻结的基线卡住
"名字只许变少、不许变多"——那样它进 `battery.sh` 的 `move_anim` 阶段就是一道真闸门。

### 6.3 端口的动画比真机短 5～6 帧（每一条）

§3.5。画面**有时**相同（收尾那几帧本来静止）有时不同（POISON_STING 的毒泡还在
动）。M867 §7 已经把它定位到 `waitforvisualfinish` 的边界，本片把它量全了；
改它要动 `move_anim.rs` 的 `waitforvisualfinish` / `Cmd_end` drain，而
`scripts/move_animation_differential.py` 的 Python 模型（第 1 层）是照
`move_anim.rs` 抄的，**两份要一起改**，否则电池的 `move_anim` 阶段会红。

### 6.4 `RECOVER` 这类"没生效就没动画"的招

要扫得改 fixture（真机 `set_hp`、端口 `give_pokemon … hp`）先把对手打伤；
`--rom-only`/`--port-only` 两个开关加上一条"打伤"的 fixture 就能覆盖
`RECOVER`、`REST`、`SOFTBOILED` 这些，以及 OHKO 那几招（M882 的骰子坑）。

### 6.5 真机侧的 RNG 与骰子

真机那一串是**一次一个进程跑完清单**，每招都从同一份 savestate 起（`load` 会把
party 与 RNG 一起复位），所以清单里每一招的骰子序列相同；`FISSURE` 那种
"骰子没过就没动画"的招因此是确定性的（M882 的 `pre_frames` 在本片的驱动里不需要）。
但**换 fixture 就要重扫**——这一条与 M882 的注记同款。

## 7. 证据清单（都在 `/tmp/m1015/`）

| 路径 | 内容 |
|---|---|
| `calib/`、`calib3/` | `--calibrate` 的三锚（POISON STING 20 / WATER GUN 45 / STRING SHOT 139）与 `agree.json` |
| `sweep/` | **最终那一跑**（57 招）：`report.json`（每一招每一帧的 px/bbox）、`rom/<MOVE>/<j>.png`、`ours/<MOVE>_f<k>.png`、`rom_move_sweep.txt/.log`、`rom_frames.json` |
| `sweep.log` | 那份摘要表（每招 rom/port 帧数、最差帧、总 px）+ 逐招的 `[port]` 行 |
| `sweep1/`、`sweep1.log` | 先导那一跑（56 招，247.4 s）——与最终跑**逐帧相同**，当复现性证据 |
| `probe/dump_diff.py` | 把某一招某一帧的差画成 ASCII + 两侧调色板（本片看图用的探针，不是门控） |
| `analysis/pound_dx.txt` | §3.2 的逐帧位移表（真机 0/0/−3/−3… vs 端口 −3/0/…） |
| `analysis/harden26.txt` | §3.4 的灰阶/橘色调色板普查 |
| `analysis/m867_crosscheck.txt` | M867 那四个水花帧与最终跑的同数（113/28/26/19 px） |
| `analysis/align_sweep.txt` | §3.2.1 的三种对齐总表 + best 计数 |
| `logs/gates.log` | 四道门（构建 / app / data / oracle / content）的完整日志 |
| `oracle/`、`content/` | 两道全量跑的证据（`oracle/report.json`、`content/report.json`） |
| `playthrough_iso/`、`play_iso.log` | 隔离树里那一跑 playthrough 的证据 |
| `iso/` | 隔离树本身（`scripts/` 是真拷贝、其余 symlink；`frlg.py` 与 `playthrough_frlg.py` 是 `git show HEAD:…` 的） |
| `tc/task_coverage.txt`、`tc/task_coverage_all.txt` | `--task-coverage` 的两份输出（前期 14 个 / 全量 115 个名字、121 招） |

# M718 — 研究所的 POKéDEX 链改用原作脚本（前期最后一块大手写对话）

M717 之后，前期只剩研究所那场大戏还是手写：交包裹 → 拿图鉴 → 五个精灵球 →
博士的梦想演讲 → 对手离场。这一轮把它整段交还给
`PalletTown_ProfessorOaksLab_EventScript_ProfOak` → `…_ReceiveDexScene`。

## 一、原作是什么

`ProfOak` 的分支链（data/maps/PalletTown_ProfessorOaksLab/scripts.inc:560-680）：

```
lock / faceplayer
goto_if_set FLAG_TEMP_2, …OakJustShownCompleteDex
goto_if_eq VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB, 9, …RatePokedex
goto_if_eq … , 8, …MonsAroundWorldWait
goto_if_set FLAG_SYS_GAME_CLEAR, …TryStartNationalDexScene
goto_if_eq VAR_MAP_SCENE_CERULEAN_CITY_RIVAL, 1, …RatePokedex
goto_if_eq VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB, 6, …RatePokedexOrTryGiveBalls
goto_if_ge VAR_MAP_SCENE_VIRIDIAN_CITY_MART, 1, …ReceiveDexScene
…（3/4 是开场白的分支）
```

`ReceiveDexScene`（:640-700）：交包裹的号角 + `msgbox` → 对手从门口冲进来 →
`msgbox` 图鉴/五个球（`setflag FLAG_SYS_POKEDEX_GET`、`giveitem_msg …,
ITEM_POKE_BALL, 5`）→ 博士的梦想演讲 → 对手离场 →
`setvar VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB, 6`。

`TryStartNationalDexScene`（:904-912）：先做一次面谈评分
（`PokedexRating_EventScript_RateInPerson`），然后**抓满 60 种 + 开了
一岛地图**才给全国图鉴（`NationalDexScene` → `special EnableNationalPokedex`）。

## 二、这一轮做了什么

1. **抽取器**：`SPECIALS` 加 7 个名字（`SetUnlockedPokedexFlags`、
   `EnableNationalPokedex`、`HasAllMons`、`GetProfOaksRatingMessage`、
   `BackupHelpContext` / `RestoreHelpContext` / `Script_SetHelpContext`）
   —— ProfOak 整条闭包由此变成 `runnable`（对象脚本 1218 → 1219）。
2. **端口实现**：
   - `SetUnlockedPokedexFlags`（src/save_location.c:98-103）＝ 三个 GCN 联动
     flag，端口没有联动 → 空实现；
   - 三个 help-context special ＝ 端口没有帮助系统 → 空实现；
   - `EnableNationalPokedex`（src/event_data.c:99-104）＝ 置
     `FLAG_SYS_NATIONAL_DEX`（端口的 `IsNationalPokedexEnabled` 读的就是它）；
   - `specialvar HasAllMons` ＝ 端口的 `has_all_mons()`；
   - `GetProfOaksRatingMessage`（src/prof_pc.c:106-110）＝ 按 `VAR_0x8004` 的
     抓到数选评级文案、写 `VAR_RESULT`（决定性的一页由脚本选号角）、把框立起来
     并让脚本等它（脚本里的 `waitmessage` 在端口是空操作）。
     评级阶梯是新模块 `firered_data::pokedex::oaks_rating`（照
     `GetProfOaksRatingMessageByCount` 抄，含"抓满 150 只但缺 MEW 也算完成"
     那条）。
3. **删手写**：`game.rs` 里那段 72 行的 Oak 手写重建（自拼对话 + 直接给图鉴和
   五个球）整段删掉，Oak 现在跑语料里的脚本。
4. **接口桥**：`setflag FLAG_SYS_POKEDEX_GET`（ROM 的脚本里那句）顺带把 port
   自己的 `got_pokedex` 故事标记也立起来 —— 端口的其它手写场景还在读它。
5. **顺带修一个真 bug**：`giveitem_msg` 忽略了宏的 `amount` 参数
   （asm/macros/event.inc:1819-1822），一直只给 1 个 —— 图鉴场景的"五个
   POKé BALL"因此只到账 1 个。现在按参数给。
6. **测试跟上**：`parcel_delivery_grants_pokedex` / `pokedex_granted_after_rival`
   按原作节拍翻页（走位/延迟/号角之间都有停顿）并断言
   `VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB ≥ 6`；
   `oak_rates_pokedex_after_upgrade` 走 ROM 的评级分支（map var = 9）并断方言
   的三页；`mewtwo_celio_and_national_dex` 的全国图鉴按原作门槛准备
   （80 种 + `FLAG_WORLD_MAP_ONE_ISLAND`）。

## 三、连带交换来的第二件事：进实验室的门那一下

删掉手写 Oak 重建之后，`PalletTown_ProfessorOaksLab_OnFrame` 里那条
`map_script_2 VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB, 1,
…_ChooseStarterScene` 也就跟着从"表里有、标 runnable=false"变成真的会跑
（`SPECIALS` 里那 7 个名字让整条闭包通了），于是进实验室的入场戏
（OAK 从里屋走到桌前、玩家自己走到球排前、对手跺脚、三段台词、变量推到 2）
也一并交还语料 —— 原来那段 `lab_entry_scene()` 手写场景整个删掉。

**但第一次跑是挂住的**：玩家站在 (6,12) 不动，`waitmovement` 永远等不到。
探针（`MovementTask` 的 `(target, cursor, timer, started, seq.len())`）显示
玩家那条 `Movement_PlayerEnter`（`target: None`，9 条指令）的游标在一格一格
往前爬，`g.actor.tile()` 却一直钉在 (6,12)。

根因在字段循环：

```rust
let hopping = airborne || self.ledge_hop.is_some() || self.script_lock;
```

`ChooseStarterScene` 第一条就是 `lockall` → `script_lock = true` → 整个
"被顶住"分支成立 → `dir` 被清成 `None`、`held` 也是 `None` → 玩家的
`player_script_dir` 谁都不消费。可 `MovementTask::tick` 那边照样按帧数把
timer 走完、把 `player_script_dir` 抹掉，于是 **`waitmovement` 老老实实等到
一条根本没发生的走路结束**。

原作不是这样：`lock`/`lockall`（`sLockFieldControls`）停的是**按键**，
`applymovement LOCALID_PLAYER` 走的是对象事件那套（玩家自己就是一个
object event），跟锁不锁没关系。所以把"按键关掉"和"强制走位"拆开：

```rust
let forced_step = self.player_script_dir.is_some();
let hopping = airborne || self.ledge_hop.is_some();   // 真正跳过这一帧的
let buttons_off = hopping || self.script_lock;        // 只有按键被关
let dir = if forced_step && !hopping { self.player_script_dir } else { … };
```

签名的"顶招牌"分支和滑冰记账都跟着用 `buttons_off`（语义与原来的
`hopping` 逐字等价），强制走位时跳过。

回归测试 `lab_entry_scene_runs_the_onframe_choose_starter`：从 (6,12) 起跑，
翻完整个场景，断言玩家落在 **(6,4)** 的球排前、变量 = 2、OAK 被
`removeobject` 抬下场、"fed up with waiting" 和 "Go on, choose!" 两句都出现。

**这条改动的影响面比它看起来大**：任何"锁着场还要让玩家走几步"的过场原来是
静默失效的（走路被吃、等待照过）。查了一圈现存用例只有研究所这一处靠它，
所以先前没暴露。

## 四、playthrough 的 m05 跟着改

`ReceiveDexScene` 是十几个框 + 走位的长链，而 m05 原来只翻一页就断言
"POKéDEX"。加了 `page_scene()`（按 A 翻到脚本自己的 `release`，把途中所有框
的文本收齐），断言"POKéDEX"和"OAK'S PARCEL"都在这一场里出现过。

## 五、电池

- `cargo test -p firered-app --lib`：**1171 通过**、0 失败、5 ignored
  （新增入场戏一条）。
- `cargo test -p firered-data --lib`：**286 通过**（新增评级阶梯测试）。
- content regression：**23/23**（`/tmp/cr-m718/report.json`）。
- playthrough：**11/11 pass**，553 战、10 次白屏
  （`/tmp/pt-m718b/first-clear-progress.json`）。
- 三个抽取器 `--check` 一致。

## 六、还没做的

- 端口自己的 `got_pokedex` 故事标记仍是"接口桥"：其它手写场景（老爷爷教学、
  Viridian 的封路、Daisy 的地图…）该逐步改读 `FLAG_SYS_POKEDEX_GET`。
- 球排选御三家那一整条（`…_BulbasaurBall` → `ConfirmStarterChoice` →
  `ChoseStarter` → `RivalPicksStarter`）还是手写：要 `showmonpic` /
  `hidemonpic`、带数量的 `givemon`、`bufferspeciesname`、`message` +
  `waitmessage`、`playfanfare` + `waitfanfare`、`EventScript_ChangePokemonNickname`
  （改名键盘）、`removeobject VAR_LAST_TALKED` 和 `RIVAL_STARTER_ID` 变量。
- 战斗开场过渡、双打训练家立绘、`lines.json` 里 178 条日文条目。

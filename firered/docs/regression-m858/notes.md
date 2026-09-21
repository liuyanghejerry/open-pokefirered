# M858 — 招式显示名接到剩下的渲染点 + summary 招式页的两词门控

日期：2026-09-21。范围：`crates/firered-app/src/{bag_use,battle,double_battle,game,
learn_move,party_menu,summary}.rs`、`scripts/visual_oracle.py`、`tools/mgba/visual.lua`。

## 0. 一句话

M857 把 `easy_chat::move_display_name` 只接在**战斗消息**与**战斗招表**两处，其余
还会印招式名的地方仍在印标识符（字体没有 `_` 的字形 → `TAIL_WHIP` 印成
`TAILWHIP`）。本轮把 **37 个渲染点**逐个接上（统一走 `battle::move_label`），
顺手修掉一处"往 `{STR_VAR_1}` 里塞的不是名字而是招式说明"的旧口误，并新增
第 43 个 oracle 场景 **`summary_moves_twoword`**（KNOWN MOVES 页挂着两个词的招
TAIL WHIP）：真机与端口**逐像素 0**。

## 1. 渲染点清单

统一入口：`crates/firered-app/src/battle.rs:14270` 的
```rust
pub(crate) fn move_label(name: &str) -> &str  // → firered_data::easy_chat::move_display_name
```
（M857 的四处直接调用也改成走它。）接上的调用点（行号为本轮改完后的位置）：

| 模块 | 位置 | 屏上的东西 |
|---|---|---|
| `battle.rs` | 4390 | "CHARMANDER used **TAIL WHIP**!"（M857，改走 helper） |
| | 17568 | 战斗 FIGHT 招表四行（M857，改走 helper） |
| | 21172 | MOVE MANIAC 的"教哪一招"列表（`move_choice_list`） |
| | 21178 | Ether / PP-Up 选槽、TM 忘记哪一招的选槽窗 |
| `summary.rs` | 774 | KNOWN MOVES 页四行 + 第五行（`extra_move`，`PSS_MODE_SELECT_MOVE`） |
| `party_menu.rs` | 649 | 队伍页的招式选择窗（`ShowMoveSelectWindow`） |
| `learn_move.rs` | 184 | 招术教学/回忆页的列表行 |
| `bag_use.rs` | 524/525 | TM 不兼容："X and **WATER GUN**\nare not compatible" |
| | 535 | "already knows\n**WATER GUN**." |
| | 552 | "learned\n**FOCUS PUNCH**!" |
| | 655/656 | "forgot **TELEPORT**...\nand learned **FOCUS PUNCH**!" |
| `double_battle.rs` | 2419 | "X's **SKULL BASH** is disabled!" |
| | 2590 | "X used **QUICK ATTACK**!" |
| | 3726 | "X learned **WATER GUN**!"（MIMIC/SKETCH 的拷贝） |
| | 4420 | "X's **QUICK ATTACK** was disabled!" |
| | 4452 | "X was bound by **WRAP**!" |
| `game.rs` | 3629 | PC 里 TM 槽位说明（`ItemPc` 的 `gMoveNames[ItemIdToBattleMoveId]`） |
| | 6836 | 商店 TM 货架行 |
| | 8164 | Game Corner "Okay, a TM of **ICE BEAM**?" |
| | 13415 | 进化后 "Learned **CONFUSION**!" |
| | 17788 | `BufferTMHMMoveName`（**脚本 `{STR_VAR_1}` 链**，见 §2） |
| | 19390 | `buffermovename`（**脚本 `{STR_VAR_n}` 链**：场地技 "used ROCK SMASH!"、Game Corner 的 TM 行、"要放弃 X 吗"等全走这条） |
| | 21488 / 21518 | MOVE DELETER 的"HM! X's **TAIL WHIP**?"与"has forgotten **TAIL WHIP** completely." |
| | 21808 / 21825 | 教学 special："already knows **MEGA PUNCH**!"/"learned **MEGA PUNCH**!" |
| | 22394 | `BufferMoveDeleterNicknameAndMove`（`gStringVar2` = 招式名） |
| | 22654 / 22686 / 22707 / 22726 | MOVE MANIAC："Teach **X**?"、"X learned X."、"is trying to learn X … room for X?"、"Stop learning X?" |
| | 24682 / 24739 | 升级学招："wants to learn **FURY SWIPES**!"、"{mon} learned {move}!" |
| | 65360 / 65378 / 65405 | Cape Brink 的"learn my **BLAST BURN**?"/"already knows **…**!" |

之前印成什么：**标识符原样**（`TAIL_WHIP`、`SOLAR_BEAM`、`X_SCISSOR`…），而 354
条招式名里有 **22 条**不是"下划线换空格"就能得到的（`DOUBLESLAP`、`SOLARBEAM`、
`SAND-ATTACK`、`WILL-O-WISP`、`CONVERSION 2`…），字体又没有 `_` 字形，所以屏上
丢掉的是**分隔符本身**。

## 2. 顺手修的两处

1. **`BufferTMHMMoveName` 塞错了东西**（game.rs:17788）：原作
   `StringCopy(gStringVar1, gMoveNames[...])` 是**名字**，端口塞的是
   `firered_data::summary::move_text(&mv)`（招式**说明**）——于是捡到 TM 时那句
   "{PLAYER} found a TM09!\nIt contains {STR_VAR_1}." 会印出整段描述。现在印名字，
   并补了 `a_tm_pickup_prints_the_move_name`（MtMoon 的 TM09 → "It contains
   BULLET SEED."）。
2. **`BufferMoveDeleterNicknameAndMove`**（game.rs:22394）塞的是标识符（MOVE
   DELETER 那两句因此一直印 `TAIL_WHIP`）——这正是 §1 里最容易被当成"已经对了"
   而漏掉的一处（它的文案在 corpus 脚本里，端口自己那句 `Hm! {species}'s …` 只是
   另一条不常走的路）。

**没动的**：PP 回复类道具（Ether/PP-Up）原作那句带招式名（`gStringVar1` =
`gMoveNames[move]`，party_menu.c:4668/4699），端口只印一句 "PP was restored." ——
那是端口自己的简化文案，本来就没有名字可印，不属于本轮口径。

## 3. oracle 新场景 `summary_moves_twoword`（0 px）

**为什么是新场景**：`summary_moves` / `summary_moves_info` 两个场景的 fixture 是
savestate 里那只 Lv6 CHARMANDER（SCRATCH/GROWL，都是单词），照不出这个问题；而
把它们的 fixture 换掉会连带改掉 `summary_flip` / `field_party*` 的场景口径。

配方：

- **真机**：`rom_summary_moves_twoword_scene_lines` = `summary_moves` 那条驱动
  （研究所 savestate → 打完教学战 → START → POKéMON → 行动窗 → SUMMARY →
  RIGHT×2 → KNOWN MOVES），只在 load 之后插一条
  `set_move 0 39 30 1`——把队伍第 0 只的**第二招**（GROWL）换成 TAIL WHIP
  （39，PP 30）。**不碰第一招**：这条驱动的教学战是用第一招打的，改第一招会连带
  改掉等级/经验，而等级/经验是页面上别的数字。
- **端口**：自己的一个 session（不共用 summary 那批的 fixture）：
  `give_pokemon CHARMANDER Lv6 + ivs/exp/ot_* （与 savestate 同值）+
  moves=["SCRATCH","TAIL_WHIP"]` → 同样的 START → … → RIGHT×2 抓 KNOWN MOVES 页。
- `tools/mgba/visual.lua` 的 `set_move` 因此多了一个**招式槽号**操作数
  （`set_move <队伍槽> <招式id> <pp> [招式槽]`，默认 0；M857 的用法不变）。

实测（校准 3/3；`docs/regression-m858/visual_report_single.json` 是**只加新场景**那条
运行（`--scenes bedroom,summary_moves_twoword`，空输出目录），`visual_report.json`
是同一次 9 场景的复跑）：

| 场景 | diff | 判定 |
|---|---:|---|
| bedroom（校准用） | 0px | pass |
| **summary_moves_twoword** | **0px（0.0%，偏移 [0,0]，无 bbox）** | **pass** |
| summary_info / summary_skills / summary_moves / summary_moves_info | 0px | pass |
| summary_flip | 26px（0.0677%） | pass |
| field_party / field_party_menu | 276px（0.7188%，bbox `(6,32)-(27,54)`） | needs_review（**非本轮引入**，见 §6） |

校准时 ROM 自比 0、端口自比 0、注入补丁检出 64px ✓。

**没做成场景的那一屏**：`PSS_MODE_SELECT_MOVE`（"满四招、要忘掉哪一招"）。它的
名字走的是**同一个** `draw_move_rows`（第 5 行 = `extra_move`），本轮已由
`summary_moves_twoword` 在真机上逐像素钉住；要单独上场景还得多一条驱动 ——
真机侧要先把四招都装上（4 次 `set_move`）、再把一个 TM 放进包（`bag_item`）、
从战斗外的 BAG 走完 TM 使用 → 队伍页 → 选择页，端口侧同样要 `give_item` +
同一串按键 —— 属于独立的 fixture 工程，本轮按"顺手"判断没做，改用两条单元测试
把该页的名字钉住（见 §4）。**真正的缺口**是那条驱动的按键时序，不是名字渲染。

## 4. 单测

新增 6 条（`cargo test -p firered-app --lib` 由 1285 → **1291**）：

| 测试 | 钉的是什么 |
|---|---|
| `learn_move::tests::the_list_prints_the_roms_move_names` | 教学/回忆页列表行：用标识符渲染 == 用 ROM 名字渲染；`TAIL_WHIP`/`CONVERSION_2`/`DOUBLE_EDGE`/`SAND_ATTACK`/`WILL_O_WISP` 五条；两个不同名字仍不同 |
| `summary::tests::the_moves_page_prints_the_roms_move_names` | KNOWN MOVES 页第一行（同上四条 + 反例） |
| `summary::tests::the_select_move_page_prints_the_roms_move_names` | `PSS_MODE_SELECT_MOVE` 的**第五行**（`extra_move`） |
| `party_menu::tests::the_move_window_prints_the_roms_move_names` | 队伍页招式选择窗（四条 + 反例） |
| `battle::tests::the_battle_writes_the_roms_move_names` | FIGHT 招表 + "used X!" 框（跑一个回合读 `message`） |
| `game::tests::a_tm_pickup_prints_the_move_name` | `finditem` 捡到 TM09 → "It contains BULLET SEED."（§2 的修复） |

加严 6 条既有测试（原来只断 "learned"/"forgot" 之类的模糊词，现在钉名字）：

- `bag_use::tests::{tm_teaches_compatible_and_consumes, tm_incompatible_refuses_without_consuming, tm_on_full_moveset_needs_replace}`
  → "learned FOCUS PUNCH!"、"FOCUS PUNCH can't be"、"forgot TELEPORT... / learned FOCUS PUNCH!"；
- `game::tests::the_move_deleter_forgets_a_move` 的 fixture 换成两词招（slot 0 =
  TAIL_WHIP）→ 确认行与告别行都印 "TAIL WHIP"；
- `game::tests::the_string_buffers_fill_from_their_own_tables` 补
  `buffermovename`（`MOVE_TAIL_WHIP` → "TAIL WHIP"、`MOVE_DOUBLE_EDGE` → "DOUBLE-EDGE"）；
- `game::tests::the_move_tutor_teaches_the_tutor_move` 补 "learned MEGA PUNCH!"；
- `game::tests::a_field_move_indoors_slides_the_banner_in` 补 "used ROCK SMASH!"；
- `game::tests::shedinja_shell_joins_on_nincada_evolution` 的
  "wants to learn FURY_SWIPES" → "FURY SWIPES"。

（`firered-data` 的 354 条名字映射检查是 M857 的，没有重复。）

## 5. 电池

| 套件 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1291 passed / 0 failed / 8 ignored**（基线 1285 + 6） |
| `cargo test -p firered-data --lib` | **312 passed** |
| `python3 scripts/move_animation_differential.py --selftest` | 三层 **ALL PASS** |
| `python3 scripts/boot_compare.py --output /tmp/m858-boot` | verdict: **pass**（54 帧全 0） |
| `python3 scripts/title_compare.py --output /tmp/m858-title` | verdict: **pass** |
| `python3 scripts/main_menu_compare.py --output /tmp/m858-menu --rom-sav …` | verdict: **pass** |
| `python3 scripts/content_regression.py` | **37/37 pass** |
| `python3 scripts/playthrough_frlg.py --output /tmp/m858-playthrough` | **pass**（13/13 里程碑、467 场战斗、6 次白屏、462.9 s） |
| `visual_oracle.py --output /tmp/m858-final --scenes bedroom,field_party,…,summary_moves_twoword`（9 场景） | 校准 3/3；新场景 **0px**、四个 summary 场景 0px、`summary_flip` 26px（pass）；`field_party`/`field_party_menu` 276px（见 §6） |
| `visual_oracle.py --output /tmp/m858-evidence --scenes bedroom,summary_moves_twoword`（只加新场景，空目录） | 校准 3/3；bedroom 0px、**summary_moves_twoword 0px** |

## 6. 还欠的 / 不确定

- **`field_party` / `field_party_menu` 的 276px 是旧账，不是本轮引入**：bbox
  `(6,32)-(27,54)` 正好是队伍页那格**跳动图标**的矩形（M848 才给端口装上
  `party_age` 与 15 帧（7/8）的弹跳节拍）。把本轮改动 `git stash` 掉、只重跑
  `--scenes bedroom,field_party`，得到**同一条 276px、同一个 bbox**——两边的
  相位差几帧（ROM 的图标相位从它自己的计数器起算，端口的从"页面打开"起算）。
  这两个场景自 M600 之后没再整体跑过 oracle，所以一直没暴露。要收它得先把图标
  的相位锚点对齐（下一代场景的事）。
- **`PSS_MODE_SELECT_MOVE` 的 oracle 场景**没做（§3 末尾），名字渲染已由
  `summary_moves_twoword` + 两条单元测试盖住。
- **PP 回复类道具的文案**（§2）仍是端口自己的简化句，没有招式名。
- 招式名的映射表来自 easy chat 的 MOVE_1/MOVE_2 组（FRLG 的 354 条全命中）；表里
  没有的名字（例如第四世代的 `X_SCISSOR`）会**原样透传**——那是对的，ROM 里也没有
  这一条。

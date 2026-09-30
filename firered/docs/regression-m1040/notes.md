# M1040 —— 动画精灵的 subpriority 与绘制次序（对手立绘该盖住石头 3）

起点 `274277c8`（M1039 的提交）。改动全部留在工作树（**未提交、未 push**）。

> **一句话结论**：`AnimSprite` 有了 `subpriority` / `oam.priority` —— 前者按
> `Cmd_createsprite` 的原文算式从脚本那个 operand 与两侧立绘的基值算出来
> （`0..63` 取负、`64..127` 减 64、`|0x80` 换受方基准、`max(3)`），后者是模板的 2；
> 渲染器把动画精灵与两侧立绘放进**同一份 (priority, subpriority) 名次**再画。
> 探针把真机 `gSprites` 的 `subpriority` 读出来对拍：四块石头 **38/38/42/38**、
> 对手立绘 40、玩家立绘 30 —— 脚本里那个 `66` 是 **+2**（石头 3 在对手立绘
> **后面**），不是作业单正文里写的 −2（原文算式才是对的，见 §1.2）。
> ROCK_TOMB 的 **429/199 px 平台逐帧清零**；`--align 1` 91 408 → **77 326**
> （−14 082）、`--align 0` 205 426 → **191 336**，两个口径都**没有一帧变差**。
> app **1509/0/11**、data **321**、oracle **79/79 严格**（唯一非零仍是
> `battle_transition_trainer` 2 px）、内容 **37/37**、四层自检 PASS。

---

## 1. 第 1 步：读两侧立绘与样例精灵的 subpriority（`--monprobe`）

给 `tools/mgba/visual.lua` 的 `monsprites` 加了**两列**（M1040）：`subpriority`
（`struct Sprite` +0x43）与 `oamPriority`（OAM 那一半字 +0x04 的 bits 10..11，即
`oam.priority`）—— `SortSprites` 的键 `subpriority | (oam.priority << 8)` 的两个
分量（src/sprite.c:363-372）。`scripts/move_anim_sweep.py` 的 `read_monprobe` 跟着收
（旧 TSV 少两列也仍能读）。

```
python3 scripts/move_anim_sweep.py --monprobe --moves ROCK_TOMB,TACKLE --frames 240 \
    --states /tmp/m1027/sweep_before/states --output /tmp/m1040/probe
```

真机 `gSprites` 是 dump 里的 **base `02020284`**（另一个 base 是同一个数组往后
14 只：它的 slot n = 这个 base 的 slot n+14；判据是 `anims` 列有 ROM 指针且行会动）。

### 1.1 读数（`/tmp/m1040/rom_subpriority.tsv` 是全表）

| 招式 | slot | 在屏帧 | x | y | **subpriority** | oam.priority | 是什么 |
|---|---:|---|---:|---:|---:|---:|---|
| ROCK_TOMB | 20 | 0..172 | 72 | 90 | **30** | 2 | **玩家立绘**（背图，`B_POSITION_PLAYER_LEFT`） |
| ROCK_TOMB | 22 | 0..172 | 176 | 52 | **40** | 2 | **对手立绘**（正图，`B_POSITION_OPPONENT_LEFT`） |
| ROCK_TOMB | 17 | 26..148 | 176 | 52 | **38** | 2 | 石头 1（脚本 `ANIM_TARGET, 2`） |
| ROCK_TOMB | 18 | 46..152 | 176 | 52 | **38** | 2 | 石头 2（`ANIM_TARGET, 2`） |
| ROCK_TOMB | 19 | 66..156 | 176 | 52 | **42** | 2 | **石头 3（`ANIM_TARGET, 66`）** |
| ROCK_TOMB | 21 | 86..160 | 176 | 52 | **38** | 2 | 石头 4（`ANIM_TARGET, 2`） |
| ROCK_TOMB | 23 | 122..171 | 176 | 52 | **35** | 2 | 红 X（`ANIM_TARGET, 5`） |
| ROCK_TOMB | 16 | 0..172 | 176 | 69 | 200 | 3 | 对手的地面影子（不是 createsprite：`0xC8`） |
| ROCK_TOMB | 14/15 | 0..172 | — | — | 1 | 0 | 两只 HP 盒的框（M1039 §7 的老账） |
| TACKLE | 20 | 0..37 | 72 | 90 | **30** | 2 | 玩家立绘（同上） |
| TACKLE | 22 | 0..37 | 176 | 52 | **40** | 2 | 对手立绘（同上） |
| TACKLE | 17 | 4..14 | 176 | 52 | **28** | **3** | 突进精灵（`ANIM_ATTACKER, 2`，`gDummyOamData` ⇒ pri 3） |
| TACKLE | 18 | 12..21 | 176 | 52 | **28** | 2 | 命中火花（`ANIM_ATTACKER, 2`，`gOamData_AffineNormal_ObjBlend_32x32`） |

三条结论：

* **两侧立绘自己的名次是 30 / 40**（`GetBattlerSpriteSubpriority`，
  src/battle_anim_mons.c:1908-1922 按位置给），`oam.priority` **都是 2**
  （`InitPrioritiesForVisibleBattlers` :1894-1906 写死的 2）；
* 一个招式里动画精灵的 `oam.priority` **全是 2**（`src/data/battle_anim.h` 里 72 个
  有图形的 OAM 模板也是 72/72 `.priority = 2`）；只有**没有图形**的搬运精灵
  （`gDummyOamData`，如 `gHorizontalLungeSpriteTemplate`）读到 3；
* 立绘的 subpriority 在整个招式里**不变**（30/40 每一帧都是），姿态/缩放不影响它。

**端口这一侧**：立绘在端口里不是精灵（`draw` 直接画那两张图），所以它们的名次就是
两个常量 `PLAYER_PIC_SUBPRIORITY = 30` / `FOE_PIC_SUBPRIORITY = 40`
（`crates/firered-app/src/move_anim.rs`），由上面那两行读数钉住；动画精灵的名次是
算出来的，新增的单测直接断言石头 3 的 `sp.subpriority == 42` 且 `rank()` 落在
`BehindBoth`（§3）。

### 1.2 与原文算式对拍（**作业单正文那条 `|64` 的说法要改**）

原文（`src/battle_anim.c:372-393`，逐字）：

```c
if (argVar & ANIMSPRITE_IS_TARGET) {          // 0x80 = 1<<7
    argVar ^= ANIMSPRITE_IS_TARGET;
    if (argVar >= 64) argVar -= 64; else argVar *= -1;
    subpriority = GetBattlerSpriteSubpriority(gBattleAnimTarget) + (s8)argVar;
} else { …attacker… }
if (subpriority < 3) subpriority = 3;
```

宏（`asm/macros/battle_anim_script.inc:13-21`）把**两个源操作数**并成一个字节：
`ANIMSPRITE_IS_TARGET | (subpriority_offset & 0x7F)`。所以

* **bit 7（`ANIMSPRITE_IS_TARGET`，= 128）** 换基准立绘（受方 / 攻方）；
* **bit 6（64）** 只是**符号**位：`0..63` → `-v`，`64..127` → `v - 64`。

于是脚本里的 `2` 是 **−2**、`66` 是 **+2**（作业单正文写"`|64` 换受方基准"是把
bit 6 的符号位当成了基准位；原文算式与读数都站在 `+2` 这一边 —— 见下表）。
`{0,1,2,5}` 与 `{64,66,70,118..127}` 这几种写法在脚本里的频次见
`/tmp/m1040/formula_check.txt`（`assets/move_anims.json` 里 `66` 出现 49 次）。

| 脚本那一行 | 字节 | 基准 | delta | 期望 sub | **真机读数** | 判 |
|---|---:|---:|---:|---:|---:|---|
| `…, ANIM_TARGET, 2`（石头 1/2/4） | `0x82` | 受方 40 | −2 | 38 | **38** | OK |
| `…, ANIM_TARGET, 66`（石头 3） | `0xC2` | 受方 40 | +2 | **42** | **42** | OK |
| `…, ANIM_TARGET, 5`（红 X） | `0x85` | 受方 40 | −5 | 35 | **35** | OK |
| `…, ANIM_ATTACKER, 2`（TACKLE 突进/火花） | `0x02` | 攻方 30 | −2 | 28 | **28** | OK |

**关键推断（也是 M1039 §7.1 那条遗留的答案）**：石头 3 = **42 > 40** ⇒ 它在对手
立绘**后面**（更小的名次更靠前），其余三块 = 38 < 40 在前面；这正是 M1039 量到的
"131 px 端口有石头、真机是对手立绘的蓝" 的方向 —— 读数与像素证据互证，
M1039 §7.1 里那句"40 − 2 = 38"（以及"28 与 38 给不出同一个答案"）作废。

## 2. 实现

| 文件 | 一句话理由 |
|---|---|
| `crates/firered-app/src/move_anim.rs` | `AnimSprite` 新增 `subpriority` / `oam.priority` 与 `rank()`；`createsprite_subpriority()` 是原文算式本身；`cmd_createsprite` 用脚本的 `subpriority_offset`（`cmd.arg(2)`）与两侧立绘基值算名次（`PLAYER_PIC_SUBPRIORITY`/`FOE_PIC_SUBPRIORITY`/`ANIM_OAM_PRIORITY` 三个常量）；`AnimBand` + `MoveAnim::sprites_in_band()` 给出"某一段、按名次倒序（画序）"的那串精灵 |
| `crates/firered-app/src/battle.rs` | `draw` 里动画层按名次分**三段**画：`BehindBoth` 在对手正图之前、`Between` 在两立绘之间、`InFront` 在玩家立绘之后（照 M1004 的 `SortSprites` 口径，只不过端口是"盖上去"，所以走倒序）；每段共用一个嵌套 `fn draw_anim_sprite_band` —— 原来的那段绘制体**原封不动**成了它的循环体，只换了循环的那一行与外面的三段调用 |

三处由**回调**创建的精灵也补上了名次（它们不走 `Cmd_createsprite`）：

* `AnimWishStar_Step` 的小星星 = `sprite->subpriority + 1`
  （battle_anim_effects_3.c:2103-2107）——`AnimCtx` 新增 `sprite_subpriority`，
  逐精灵回调前由 tick 循环写进去；
* 火山喷发的碎石 = 2、伏特攻击的电光 = 35（battle_anim_fire.c:891、
  battle_anim_electric.c:1057 的 `CreateSprite(…, 2)` / `(…, 35)`）。

**没有**动渲染器以外的东西：名次不进 `offset()`、不进寿命、不进 `gAnimVisualTaskCount`，
所以 M1039 的抛物线读数与旧的逐帧时间线一个数都没变（§4 的"0 帧变差"就是它）。

## 3. 单测与反证

新增 `battle::tests::a_sprite_ranked_behind_the_foes_picture_is_covered_by_it`
（`crates/firered-app/src/battle.rs`）：跑真招 `Move_ROCK_TOMB`，在**石头 3 落地那一帧**
（`offset().1 >= -6`）上

* **模型**：脚本给它的是 `ANIM_TARGET`（那个 `66`）、`subpriority == 42`、
  `AnimBand::of == BehindBoth`，而同一招里至少还有一块是 `FOE_PIC_RANK - 2`（38，在前）；
* **像素**：把石头 3 自己画在一张"没人用过的颜色"（`(1,254,3)`）的底上得到它的
  **不透明掩码**，再把同帧其它精灵画到第二张底上排除掉（石头 1/2/4 都在同一个框里，
  而且名次 550 —— 它们**合法地**压在石头 3 上面），然后对**对手正图的 alpha 与石头 3
  的掩码同时不透明的每一格**断言：屏幕上就是**对手正图的那个 texel**。
  实测 **313/313**（对拍：关掉分段时是 **0/313**，见下）。

**反证**（M1021/M1034 的判据样板）：把 `MoveAnim::sprites_in_band` 的过滤改成
"每一段都返回全部精灵"（= 改前"动画精灵一律画在立绘之上"），同一条断言立刻变红：

```
assertion `left == right` failed: the foe's picture covers every overlapping rock texel
  (0/313, rock wins 313)
```

日志 `/tmp/m1040/counterproof_mutation.log`（改回去后同一条测试 313/313 通过）。

## 4. 差分

```
python3 scripts/move_anim_sweep.py --moves ROCK_TOMB,BLAST_BURN,HYPER_VOICE \
    --frames 240 --states /tmp/m1027/sweep_before/states --output /tmp/m1040/sweep_after
```

"改前"用的是 **M1039 那次 `sweep_after`**（`/tmp/m1039/sweep_after`）——那是 M1039
自己的最终源码，也就是 HEAD `274277c8`，与本次的起点逐字节相同（`--states` 也是
同一份 savestate）。逐帧表在 `/tmp/m1040/rock_tomb_table.txt`。

| 招式 | 真机帧 | 端口帧 | `--align 1` 改前 → 改后 | `--align 0` 改前 → 改后 |
|---|---:|---:|---|---|
| ROCK_TOMB | 173 | 162 | **91 408 → 77 326（−14 082）** | **205 426 → 191 336（−14 090）** |
| BLAST_BURN | 113 | 111 | 625 820 → 622 379（−3 441） | 612 494 → 609 057（−3 437） |
| HYPER_VOICE | 104 | 106 | 350 632 → 350 632（**0**） | 152 681 → 152 681（**0**） |

**没有一个口径、没有一个招式出现变差的帧**（`--align 1` 0 帧变差；`--align 0` 只有
ROCK_TOMB 尾部 8 帧各 **+4 px**，见下）。逐帧 0 px 的帧数：ROCK_TOMB `--align 1`
72 → **121**、`--align 0` 32 → 64；BLAST_BURN 20 → 28 / 28 → 35；HYPER_VOICE 不变
（13 / 14）。

### 4.1 ROCK_TOMB 作业单点名的两段（`--align 1`）

```
rom 73..75   16 / 136 / 319        → 0 / 0 / 0        （抛物线收尾的尾巴）
rom 76..92   429 × 17 帧           → 0 × 17           ← 作业单的 429
rom 93..95   420 / 310 / 185       → 0 / 0 / 34
rom 96..122  199 × 27 帧           → 0 × 27           ← 作业单的 199
rom 123..161 ~1948..1965（红 X 与 ShakeMon 的账）  逐值不动（个别帧 −4）
```

那 **429/199 两个平台逐帧清零**，`--align 0` 下的同一段（rom 36..122 的
9 000+ px/帧）也跟着掉到 0 —— 因为那两段本来就是"石头 3 与对手立绘谁在前"。
剩下 `rom 95` 的 34 px、以及 `rom 123..` 那一段 ~1 948 px/帧是 M1039 §7.2 的红 X
寿命（端口 25 帧 vs 真机 51 帧）与 ShakeMon 的尾巴，**本片没碰**。
`--align 0` 尾部那 8 帧的 +4 px 是同一段里"图片通路慢一 tick"的错位在石头边缘上
留下的 2×2 像素（`--align 1` 那一侧同段逐值不动），合计 +32 px。

### 4.2 "改这一刀到底动了哪些招式"——画序逐帧对拍（临时检查，已删）

差分只能证明**跑过的**招式没变差，provenance 更硬的一条是：**这次改动只可能动
名次落在"两立绘之间/之后"的精灵**。一次临时检查（M1004 §3.1 那种改一趟就撤的样板，
`/tmp/m1040/order_check.log`）逐帧比较"新画序（三段拼起来）"与"旧画序（生成序）"：

```
ORDER TACKLE: 0      ORDER SCRATCH: 0      ORDER POISON_STING: 0   ORDER STRING_SHOT: 0
ORDER GROWL: 0       ORDER EMBER: 0        ORDER JUMP_KICK: 0     ORDER POUND: 0
ORDER EARTHQUAKE: 0  ORDER FISSURE: 0      ORDER WATER_GUN: 11    ORDER ROCK_TOMB: 87
```

前十一招**逐帧画序完全一样 ⇒ 那几招的像素不可能变**（SCRATCH 就是 oracle 的
`battle_move_anim` 那张，已经逐帧 0 px）。只有 WATER_GUN（11 帧）与 ROCK_TOMB（87 帧）
真的换了画序 —— WATER_GUN 换的是**段内**（它的 5 个精灵都在立绘之前那一档，只是
名次序与生成序不同），oracle 的 `battle_move_anim_watergun` 也是逐帧 0 px（§5）。
`TACKLE`/`SCRATCH` 另外还跑了差分（`/tmp/m1040/sweep_splats/`，对真机 12 503 /
3 548 px，与画序无关的旧账）。

## 5. oracle（全 79 场景，严格）

```
python3 scripts/visual_oracle.py --output /tmp/m1040/oracle      # 929.3 s
```

| 项 | 结果 |
|---|---|
| 场景 | **79/79 `pass`** |
| `strict_ok` / `calibration_ok` / `needs_review` | `true` / `true` / `[]` |
| **非零场景** | **只有 `battle_transition_trainer` 2 px**（帧 73..94，M1039 起的老账，允许） |
| 十张招式动画 | `battle_move_anim`（SCRATCH）、`_growl`、`_sting`、`_pound`、`_watergun`、`_jumpkick`、`_stringshot`、`_earthquake`、`_earthquake_terrain`、`_fissure` **逐张 0 px** |
| 同族 | `battle_turn`、`battle_throw`（161 帧逐帧）、`battle_oak_page`、`double_battle` **逐张 0 px** |

逐张结论：**没有一张变红**，所以作业单里那句"先判断真机那一帧谁在前"没有触发。

**78 张 0 px**（逐张，`/tmp/m1040/oracle/report.json` 的 `comparisons`）：

```
bedroom · house_1f · pallet_outdoor · field_sign · field_furniture
intro_oak · intro_pikachu · intro_gender · intro_typing · intro_pause
intro_handoff · intro_nidoran · intro_guide_handoff · intro_guide_turn · battle_intro
battle_typing · battle_oaks_lab_rival · battle_moves · battle_sendout · battle_throw
battle_turn · battle_oak_page · battle_transition · battle_move_anim · battle_move_anim_growl
battle_move_anim_sting · battle_move_anim_pound · battle_move_anim_watergun · battle_move_anim_jumpkick · battle_move_anim_stringshot
battle_move_anim_earthquake · battle_move_anim_earthquake_terrain · battle_move_anim_fissure · battle_use_potion · menu_start
option_menu · option_menu_fade · bag_open · mail_read · mail_read_text
field_party · field_party_menu · summary_info · summary_skills · summary_moves
summary_moves_info · summary_moves_twoword · summary_flip · double_battle · pc_item_storage
pc_pokemon_storage · pc_storage_empty · pc_boot_message · pc_selector · pc_storage_menu
pc_storage_menu_deposit · field_dialogue · field_typing · field_box · field_page
field_scroll · field_typing_nl · starter_yesno · map_banner · pokecenter
trainer_card · pokedex_toc · pokedex_list · pokedex_mon · pokedex_area
pokedex_atoz · pokedex_habitat · save_prompt · naming_screen · evolution
field_grass · field_bump · field_npc_rank
```

**1 张 2 px**：`battle_transition_trainer`（帧 73..94 各 2 px，M1039 起的老账，
本片允许的唯一非零）。

## 6. 门控

| 门 | 命令 | 结果 | 证据 |
|---|---|---|---|
| 单测 app | `cargo test -p firered-app --lib` | **1509 passed / 0 failed / 11 ignored**（基线 1508 ＋ 本片那支） | `/tmp/m1040/app_final.log` |
| 单测 data | `cargo test -p firered-data --lib` | **321 passed / 0 failed** | `/tmp/m1040/data_final.log` |
| 差分（3 招） | `move_anim_sweep.py --moves ROCK_TOMB,BLAST_BURN,HYPER_VOICE` | §4 | `/tmp/m1040/sweep_after/report.json` |
| 差分（精灵多的） | `move_anim_sweep.py --moves TACKLE,SCRATCH,POISON_STING,STRING_SHOT --frames 200` | §4.2 | `/tmp/m1040/sweep_splats/` |
| oracle 79 | `visual_oracle.py` | §5 | `/tmp/m1040/oracle/report.json` |
| 内容回归 | `python3 scripts/content_regression.py --output /tmp/m1040/content` | **37/37 pass** | `/tmp/m1040/content/report.json` |
| 四层自检 | `python3 scripts/move_animation_differential.py --selftest` | 四层全 PASS（第 1 层 `356 moves, frames + SFX identical`、第 2 层 30 招、第 3 层 347 ids、第 4 层 `576 sites implemented, 155 missing / 109 names (111 moves)` —— 与基线同） | `/tmp/m1040/selftest.log` |
| **完整电池（21 阶段，父代理复核跑）** | `bash scripts/battery.sh --out /tmp/m1040/battery` | **全部阶段 PASS、31 分 21 秒**；`oracle` 907 s（**全 79 场景严格**，唯一非零仍是 `battle_transition_trainer` 2 px）、`playthrough` **325 s / 18/18**（battles 506 / whiteouts 7，只报）、`move_anim` 四层 PASS | 证据 `/tmp/m1040/battery/`，日志 `/tmp/m1040/battery-run.log` |

**构建时间线**：`sweep_after`、`sweep_splats`、oracle、单测、内容回归都跑在**同一份
最终源码**上；`--selftest` 排在最后（M1025 §7.2：它会把 release 二进制打回无 feature 版）。
收尾时又用最终源码单跑了 ROCK_TOMB 一遍复核（`/tmp/m1040/sweep_recheck/`）：
**77 326 px，与 `sweep_after` 逐值相同**。

**没有**跑 `scripts/battery.sh`（边界）。

## 7. 坑 / 遗留

1. **作业单正文的 `|64` 是笔误**：换基准的是 bit 7（`ANIMSPRITE_IS_TARGET`），bit 6
   只是 delta 的符号位。`66` 是 **+2**（石头 3 落在对手立绘后面），不是 −2；
   M1039 §7.1 的"40 − 2 = 38"因此作废。读数是判据（§1.2）。
2. **渲染层的名次是"分段"而不是一份完整的 `gSpriteOrder`**：`draw` 里两个立绘的
   绘制体太大、搬不动，所以做成"名次 > 对手立绘" / "介于两者" / "≤ 玩家立绘" 三段，
   分别在对手正图之前、两图之间、玩家之后画。段内按名次倒序（画序），并列保持生成序
   —— 真机的并列兜底是"上一帧的顺序"（M1004 §1.3），端口现在没有这个历史项。
   名次**正好等于**某个立绘的精灵落在**该立绘之后**画（= 盖住它），与改前一致。
3. **只建模单打的两个位置**：`GetBattlerSpriteSubpriority` 在双打下还有
   `B_POSITION_PLAYER_RIGHT = 20` / `B_POSITION_OPPONENT_RIGHT = 50`
   （battle_anim_mons.c:1908-1922），端口的招式动画只有 `attacker_is_player` 一个
   布尔量，所以只认 30/40。双打场景（`double_battle` oracle）不过招式动画，现在盖不到。
4. **立绘自己的 `oam.priority` 被当成常数 2**（`InitPrioritiesForVisibleBattlers`
   写死的 2），动画精灵那边也只有"有图形的模板都是 2"。`gDummyOamData` 的搬运精灵
   真机读到 3，但它们在端口里不画像素（`GFX_LESS` 直接跳过），所以没有像素后果。
   哪天有模板带非 2 的 priority 又有图形，这条要重新量。
5. **`oam.priority` 被当成常量**：`move_anim_sprites.json` 里没有 oam 的 priority
   字段，端口现在把它写成 `ANIM_OAM_PRIORITY = 2`。要逐模板精确，得让
   `scripts/gen_move_anim_sprites.py` 从 `src/data/battle_anim.h` 的 OamData 里把
   `.priority` 也抽出来（本片没做，因为没有读数支持需要它）。
6. **回调中途改 `sprite->subpriority` 的模板没建模**：真机里有几处
   （`battle_anim_effects_1.c:2322`、`:2345`、`battle_anim_effects_3.c:4777` 等）
   在回调里重写 subpriority；端口只在创建时算一次。这几处若要清，得先有读数。
7. `battle_transition_trainer` 那 2 px 旧账仍挂着（唯一允许的非零）。

## 8. 证据（`/tmp/m1040/`）

| 路径 | 内容 |
|---|---|
| `probe/` | `--monprobe` 的完整目录（`rom/ROCK_TOMB.sprites.tsv`、`rom/TACKLE.sprites.tsv` 带新两列） |
| `rom_subpriority.tsv`、`check_formula.py`、`formula_check.txt` | §1 的读数表 + 算式对拍（含全部 operand 的频次与 delta） |
| `sweep_after/`、`sweep_recheck/`、`rock_tomb_table.py`、`rock_tomb_table.txt` | §4 的差分与逐帧表（"改前"读 `/tmp/m1039/sweep_after`；`sweep_recheck` 是收尾的复核） |
| `sweep_splats/`、`sweep_splats.log` | §4.2 TACKLE/SCRATCH/POISON_STING/STRING_SHOT 的差分 |
| `order_check.log`、`order_check.rs.txt` | §4.2 的临时画序对拍（改一趟就撤的样板，已从源码删除） |
| `counterproof_mutation.log` | §3 的反证（关掉分段 → 0/313） |
| `oracle/`、`oracle.log` | §5 的全 79 场景 |
| `app_final.log`、`data_final.log`、`content/`、`selftest.log` | §6 其余门控 |

**没有**提交、**没有** push；**没有**跑 `scripts/battery.sh`；**没有**跑 `cargo fmt`；
mGBA 全程串行；没有碰 `.kimi-code/local.toml` / `save.json` / `playthrough*`。

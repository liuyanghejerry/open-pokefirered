# M1009 — 一个回合（`battle_turn`）的逐帧账

日期：2026-09-28。任务书要的是"每场战斗每回合都会看到的那一段"（出手 → 招式/伤害 →
血条下滑 → 消息 → 回到菜单）的逐帧门控。本片把**剧情第一场战斗**（研究所对手战，
`battle_oaks_lab_rival.ss1`）的一个完整回合在两侧同输入（FIGHT → 第一招 SCRATCH）下
逐帧 shot / capture 全套量了一遍，结论是：

**整条回合在两侧对不上**，原因四条（都逐帧量了，见 §2）：

1. **端口不打字**：回合里的消息**整行上屏**，ROM 那边每行按 `per_char` 一帧一个字
   （`CHARMANDER used\nSCRATCH!` = 23 字 × 4 帧 + 换行 3 帧 = **95 帧**）。
2. **端口的拍长是常数**：每一拍固定 hold 60 帧（`t > 60`），ROM 的每一拍是脚本自己的
   等待（`pause` / `waitmessage` / 动画结束 / 按键），长短各不相同。
3. **第一场战斗的 Oak 教程页**：`BATTLE_TYPE_FIRST_BATTLE` 下 ROM 会在敌箱血条落位后
   插一页 `gText_InflictingDamageIsKey`（"OAK: Inflicting damage on the foe / is the
   key to any battle."，`PrintOakText_InflictingDamageIsKey`，
   src/battle_controller_oak_old_man.c:719），端口没有这一段。
4. **敌对那一拍压根不是同一招**：ROM 的 SQUIRTLE L5 用 **TAIL WHIP**，端口的用
   **STRUGGLE** —— 后者是另一处 bug（§5.1：表里 `.moves` 为空的怪在端口里一条招都
   没有），本片量了修法、也量到它的连带影响，**没敢带上**（§5.1）。

于是**回合长**：端口 **318 帧**（选招 → 回到菜单），ROM **1139 帧**（同样两拍，中间
按一次 A 过 Oak 那页）—— 3.6 倍。真正逐帧 1:1 的只有一段：**招式动画的 20 张可见画面**
（ROM 的 f115..f134 = 端口 `anim.frame` 第 5..24 帧，逐帧 **0 px**）。新场景
`battle_turn` 就门控这一段，并挂进 `SEQUENCE_EXACT_SCENES`（20 帧全 0 px）。

**随机流不同相**（§1.4 实测）：同一招（SCRATCH）、同一对数值，**最终源码**下 ROM 与
端口都打 5（那是撞上的，见 §2.2）；把 §5.1 那处 bug 修上（让 AI 走它本该走的抽签
路径）端口立刻变成 **4**，而 ROM 还是 5 —— 掷点跟着调用次序走，两条流不同相。所以
血条、HP 数字、效果消息（`recoil` 那条 vs `DEFENSE fell!` 那条）都不一致 —— 这不是
能"修"的东西，**如实报出来**，窗口收到不依赖掷点的那一段。

四道门（§4）：app **1469 passed / 0 failed / 10 ignored**、data **316**、oracle **77 场景
全绿**（新场景 `battle_turn` 0 px；非零的只有 `battle_transition_trainer` 那 2 px 老账）、
内容 **37/37**、playthrough **13/13（459 战 / 8 白屏）**。

## 1. 场景设计

### 1.0 哪一场、哪一招

**剧情第一场战斗**：`battle_oaks_lab_rival.ss1`（Oak 拦路 → 研究所 → 拿 CHARMANDER →
对手拿 SQUIRTLE 那条链跑出来的存盘，玩家站在 (10,5)）。玩家侧是 L5 CHARMANDER
（SCRATCH / GROWL），对手侧是 L5 SQUIRTLE —— 真机上它的招是学招表的
**TACKLE / TAIL WHIP**（表里 `.moves` 是空的，见 §5.1）。

选它是因为它是"最便宜能开到行动菜单"的一场：两侧的驱动都现成（ROM 侧
`rom_battle_scene_lines`/`rom_moves_scene_lines` 那 39 个 A 拍；端口侧
`rust_enter_rival_battle` 的注入 + walk-on 行走），而且它是**训练家战**（有真实队伍、
有送回/血条/消息，回合内容最全）。野生侧不行：`route1_grass.ss1` 的 ROM 队伍是**空的**
（`GetSumOfPlayerPartyLevel` = 0，M1006 那条），没有怪可以打一个回合。

### 1.1 两侧的驱动

* **ROM 侧**（`rom_battle_turn_scene_lines`）：`load battle_oaks_lab_rival.ss1` →
  `wait 30` → 走到触发行（`hold DOWN 32 / LEFT 64 / DOWN 16`，玩家 (10,5) → (6,8)）→
  **39 个 A 拍**（`hold A 4` + `wait 84`，与 `battle_intro` 同一条）→ `wait 60` →
  `hold A 4` + `wait 90`（FIGHT 打开招式表）→ `hold A 4`（选第一招 SCRATCH）→
  `wait SCENE_TURN_ROM_WAIT`(115) → 20 张逐帧 `shot`。
  那 4 帧的 `hold A 4` 就是"选招那一拍"（下面 §1.2 的相位原点）。
* **端口侧**（`rust_scenes` 的 `battle_turn` 块，自己的 server/save）：
  `rust_enter_rival_battle`（注入 + walk-on 到行动菜单）→ `tap("a")`（FIGHT）→
  `step(81)`（凑 ROM 那 94 帧的招式表间隔）→ `drive(["a"], frames=1)`（选招，**不带
  idle gap**）→ 一帧一帧走到 `anim.label == "Move_SCRATCH" && anim.frame == 5` →
  20 张逐帧 `capture_frame`。

`drive(["a"], frames=1)` 不能换成 `tap("a")`：后者是 13 帧，动画会一口气跑过第 5 帧
（端口这一场必须"一帧一帧地看"）。两侧的按压形状不一样也不影响这一场 —— 相位锚在
**动画自己的帧号**上，不在按压上（§1.2）。

### 1.2 相位怎么钉的：两侧都锚在"动画第一张画了东西的画面"

量出来的（`/tmp/m1009/analysis/turn_table.txt`、`hashmap.txt`）：

* ROM 侧：选招那一拍（`hold A 4`）之后的第 111..114 帧是**静止**的（与消息打完那一帧
  逐字节相同），第 **115** 帧是动画第一张有内容的画面（85 px 的变化，打击点在
  (174,38,190,46) = 敌怪立绘上那道爪痕的第一笔）。
* 端口侧：`anim.frame` 1..4 也是静止的，第 **5** 帧是第一张有内容的画面。
* 两张画**逐字节相同**（量化到 5 bit/通道之后 0 px），从这一帧起连续 **20 帧**都相同：
  `rom f115..f134 == port anim 5..24`（`/tmp/m1009/analysis/turn_table.txt` 每行
  `rom==` 一栏就是它；`hashmap.txt` 是同一条账的另一半）。

所以场景的锚是**两端各自的"第一张画了东西的动画帧"**：ROM = 选招 + 115 帧，
端口 = `anim.frame == 5`。窗口 20 帧（动画自己的第 5..24 帧 = 最后 20 张）。

**为什么端口不从 `anim.frame == 1` 起**：端口的动画**第 4 帧画的是 ROM 两帧之后那张
姿势**（量的：`port f003 == rom f117`，而它自己的 `f004 == rom f115/f116`），也就是
第一张可见画面是错的。这是**动画表头**的账（见 §5.1），不是这一场窗口的账；窗口把它
让过去，逐帧 0 px 才成立（否则那一帧 726 px = 1.9 %，判决级也过不去）。

### 1.3 窗口为什么只有 20 帧（整条回合量出来的账）

两侧都逐帧跑完了一整个回合（端口 318 张 capture + 逐帧状态；ROM 两段共 1900 张
shot：`moves_scan` 1100 帧 + `moves_scan2` 800 帧，中间按一次 A 过 Oak 那页）。
回合的**拍**对下来是（帧号都是各自的）：

| 拍 | 端口（帧） | ROM（帧） | 这一拍两侧差在哪 |
|---|---|---|---|
| 招式表被选招那一拍顶掉 | — | f000..f006（选招那 4 帧 + 2） | 端口 `drive(["a"],frames=1)` 那一帧就进了 `resolving` |
| `CHARMANDER used SCRATCH!` **打字** | 无（整行上屏） | f007..f098（95 帧：23 字 × 4 + 换行 3） | **端口不打字**（§2.1） |
| 招式动画 | i=0..23（`anim.frame` 1..24） | f111..f134（24 帧） | 只有第 5..24 帧对上（0 px）；端口的第 4 帧姿势错（§1.2） |
| 敌箱血条下滑 | i=24..28（4 个状态） | f144..f197（两帧抖动 20 帧 + 静置 15 帧 + 十步落下） | **下拉速度与帧数都不一样**（端口 4 步、ROM 那一段 ~53 帧） |
| 消息打完后的等待 | i=24..95（60 帧 hold） | f099..f114 + f135..f143（静置） | ROM 的等待是脚本自己的，端口是常数 60 |
| 暗场 + Oak 教程页 | **没有** | f198..f223 暗场、f228.. 打字、等按键 | **端口缺这一段**（§5.5） |
| `Foe SQUIRTLE used <招>!` | i=96（整行上屏） | scan2 f053..f160（打字 108 帧） | 招本身也不同（TAIL WHIP vs **STRUGGLE**，§1.4/§5.1） |
| 敌对招式动画 | i=96..182（87 帧） | scan2 f173..f235（62 帧） | 不同招的两段动画，帧数也不同 |
| 效果消息 | `SQUIRTLE is hit by recoil!`（i=255..316） | `CHARMANDER's DEFENSE fell!`（scan2 f328..f427） | 由 §1.4 的招不同带来 |
| 我箱血条/受击 | i=183..254 里的一段 | scan2 f173..f234（62 帧）+ 静置 | 伤害不同（端口的 STRUGGLE 反伤 vs ROM 的 0 伤害） |
| 回到行动菜单 | i=317 | scan2 f511+ | — |

**总长**：端口 **318 帧**；ROM **1139 帧**（选招 → 按 A 过 Oak 页 = 4 + 620，
过页 → 菜单 = 515）。（把 §5.1 那处 bug 修上之后端口是 192 帧，见 §2.2 —— 那一版
只是实验，不在最终源码里。）

**判据**：`turn_table.py` 把端口 318 帧逐帧拿去与 ROM 的 1100 帧比（量化后逐字节）——
只有 **i=0..23** 那一段有逐字节相同的对手（i=0..2 对 ROM 的静置帧 f98..f114，
i=3..23 见 §1.2），**i≥24 的 294 帧一张都对不上**。对不上的那些帧在"最近邻"
（±40..+80 帧的窗口里找残差最小的 ROM 帧）下的残差：最小 **135 px**、最大
**38 214 px**（i=255..316 那一拍 —— 端口在演 `SQUIRTLE is hit by recoil!`，ROM 那
一刻在演自己的另一套）。整条回合只有那 20 帧是 1:1 的，所以窗口就是它。

### 1.4 RNG 同不同相：**不同相**（实测）

三条独立的量：

1. **伤害**：同一招（SCRATCH）、同一对数值（CHARMANDER L5 → SQUIRTLE L5），
   ROM 打 **5** 点（敌箱血条右端从 x100 退到 x89 = 19→14，逐行数出来的）。
   **最终源码**下端口也打 5（19→14，两边的血条像素落点一致）—— 但那是**撞上的**：
   见下一条。
2. **端口的掷点跟着调用次序走**：把 §5.1 那个 bug 修上（让敌怪真的有招）**没有动任何
   伤害公式**，只是让 AI 走了它本该走的抽签路径，端口的伤害就从 5 变成 **4**（19→15），
   而 ROM 还是 5。这说明端口的伤害确实是自己那条流里滚出来的，"恰好 5"只是撞上 ROM
   的那个值 —— 两条流不同相。
3. **敌对招式**：ROM 的 SQUIRTLE 用 TAIL WHIP（scan2 的 f200 那页消息 OCR 出来的，
   `ocr2.py` 读的是端口自己那份 `latin_normal.bin`）；最终源码里端口用 STRUGGLE ——
   那一半是 §5.1 的 bug（端口那条路上根本没有可选的招）。把 §5.1 修上之后（实验）
   端口用 TACKLE —— 同一场、同一回合、同一只怪，两边的 AI 选择不同（而且端口的伤害
   在同一批数值/同一招下从 5 变 4，说明掷点跟着调用次序走）。

**两侧的流为什么不可能同相**（源码级）：ROM 的 `gRngValue` 是**全游戏一条**，
`SeedRngAndSetTrainerId` 拿 `REG_TM1CNT_L`（硬件计时器）当种子（src/main.c:264-268，
命名/标题屏各调一次），之后每一次 `Random()`（NPC 转头、遇敌、AI、伤害、命中、暴击…）
都从这一条上抽；端口的对战流是 `Battle::new_trainer(…, seed)` 里
`EncounterRng::new(seed)`，而 seed 是 `start_trainer_battle` 从**自己的**那条
`self.rng`（boot 时硬编码 `0x1F2E3D4C`）抽一次得到（game.rs:28394-28399）。两条流的
种子来源、抽签历史、抽取次数都没有任何机制连在一起 —— 实测的伤害/招式差异就是它的
后果。

**所以**：这一回合里凡是**掷点决定的东西**（伤害数字、血条长度、效果消息、AI 选招）
都不能当门控；能门控的只有掷点落地之前的那一段（这一场选的正是它：出手到招式动画）。

## 2. 逐帧表

### 2.0 新场景 `battle_turn`（20 帧，逐帧 0 px）

| i | ROM 帧 | 端口 | 残差 px | 这一帧是什么 |
|---|---|---|---|---|
| 0 | f115 | anim 5 | **0** | 爪痕第一笔落在敌怪立绘上（打击点 (174,38)–(190,46)） |
| 1 | f116 | anim 6 | **0** | 同一张（ROM 的动画两帧一换） |
| 2 | f117 | anim 7 | **0** | 爪痕第二笔（726 px 的变化） |
| 3 | f118 | anim 8 | **0** | 151 px 的小变化 |
| 4 | f119 | anim 9 | **0** | 第三笔（727 px） |
| 5 | f120 | anim 10 | **0** | 同前 |
| 6 | f121 | anim 11 | **0** | 第四笔 |
| 7 | f122 | anim 12 | **0** | 123 px |
| 8 | f123 | anim 13 | **0** | 第五笔 |
| 9 | f124 | anim 14 | **0** | 同前 |
| 10 | f125 | anim 15 | **0** | 第六笔 |
| 11 | f126 | anim 16 | **0** | 同前 |
| 12 | f127 | anim 17 | **0** | 第七笔 |
| 13 | f128 | anim 18 | **0** | 同前 |
| 14 | f129 | anim 19 | **0** | 第八笔 |
| 15 | f130 | anim 20 | **0** | 同前 |
| 16 | f131 | anim 21 | **0** | 第九笔 |
| 17 | f132 | anim 22 | **0** | 同前 |
| 18 | f133 | anim 23 | **0** | 第十笔 |
| 19 | f134 | anim 24 | **0** | 动画最后一帧（下一帧 `anim` 就没了） |

（每次 `hold A 4` 选招之后 ROM 的动画从第 111 帧起；表里的 f 号是"选招那一拍的
第 4 帧之后第 N 张 shot"的编号，与场景驱动里 `wait 115` 之后的第一张 shot 对齐。）

oracle 单跑（`--scenes bedroom,battle_turn`）：**0.0 % / 0 px / pass**，逐帧断言
（`SEQUENCE_EXACT_SCENES`）也过（`/tmp/m1009/scene1/report.json`）。

### 2.1 归类：整条回合逐帧差异的七类

（口径：端口 capture i 对 ROM 的**最近邻**帧的残差，`turn_table.py`；每类都给一段
代表帧与量到的数）

| 类别 | 端口帧 | 量到的残差 | 说明 |
|---|---|---|---|
| **招式动画**（掷点之前） | i=0..23 | 24 帧**逐字节相同**（0 px） | 唯一 1:1 的一段；门控取其中的第 4..23 帧（§1.2） |
| **打字机/消息** | i=0..95（我方那一拍） | 最近邻（ROM 的静置帧 f98）**135..1172 px** | 端口整行上屏、ROM 一个字一个字走；同一帧上 ROM 可能还一个字都没打 |
| **血条下滑（敌）** | i=24..28（4 步走完） | 同上 | ROM 那边这一拍长得多：f144..f163 是 20 帧的**两帧抖动**、f164..f178 静置、f179..f188 才十步落到 `cc764b94`（f189..f197）；端口只走 4 个状态就到位。**落点也不同**（ROM 14/19、端口 14/19 —— 最终源码这一项**巧合**相同，见 §2.2/§1.4） |
| **精灵/场地** | i=96..182 | **750..1734 px** | 敌对招式动画：端口是 STRUGGLE 的 87 帧，ROM 是 TAIL WHIP 的 62 帧（不同招） |
| **RNG 掷点不同相** | 整条 | 从 135 px（掷点之前）到 **38 214 px**（反伤那一拍） | 伤害、AI 选招、效果消息（`recoil` vs `DEFENSE fell!`）都在这条轴上 |
| **暗场/Oak 教程页** | —（端口没有对应帧） | — | ROM 独有的一段（f198..f223 的调色板变暗 + 一页 OAK 文本在 f228 起打字并等按键），端口**整段缺失** |
| **回到菜单** | i=317 | **35 173 px** | 端口已经回菜单，ROM 那时还在自己的第 3 页之后 |

### 2.2 把 §5.1 那处 bug 修上之后（一次实验，不在最终源码里）

| | 端口回合长 | 敌对招式 | 敌 HP | 我 HP | 招式动画那 24 帧 |
|---|---|---|---|---|---|
| **最终源码**（`.moves` 空 ⇒ 没有招） | **318 帧** | **STRUGGLE**（+ 反伤消息 `SQUIRTLE is hit by recoil!`） | 19→14 | 20→16 | i=0..23 逐字节相同 |
| 实验版（补上学招表，`CreateNPCTrainerParty` 的口径） | 192 帧 | TACKLE | 19→15 | 20→17 | i=0..23 逐字节相同 |

两版的**招式动画那 24 帧一个字都不差**（修的是敌怪的招，动画绘制路径没动），
`battle_turn` 的窗口在两版下都是 0 px。

这也是 §1.4 第 2 条那段证据的来历：**同一批数值、同一招 SCRATCH**，只是让 AI 走了
它本该走的抽签路径，端口的伤害就从 5 变成 4 —— 伤害确实是端口自己那条随机流里滚
出来的，而"等于 ROM 的 5"只是撞上。

## 3. 改动

**端口的行为代码一个字没动**（`crates/` 下没有 diff）。这一片落下来的是一张新场景
（`scripts/visual_oracle.py`）与两份说明；量出来的两处数据侧账（§5.1 的训练家招、
§5.2 的端口回合引擎）都留在 §5，理由在 §5.1 的第二段（它们各自带一条更长的连带账）。

### 3.1 `scripts/visual_oracle.py`：新场景 `battle_turn`

* 常量：`SCENE_TURN_FRAMES = 20`、`SCENE_TURN_ROM_WAIT = 115`、
  `SCENE_TURN_ANIM_FRAME = 5`、`SCENE_TURN_LABEL = "Move_SCRATCH"`；
* `rom_battle_turn_scene_lines`（新的 ROM 驱动，§1.1）；
* `rom_scene` 里的分支（`.ss1` = `battle_oaks_lab_rival.ss1`，代表帧 = 窗口第一帧）；
* `rust_scenes` 里的端口块（自己的 server；`rust_enter_rival_battle` → FIGHT → 招式表
  → `drive(["a"], frames=1)` 选招 → 一帧一帧走到 `anim.frame == 5` → 20 张 capture +
  窗口末尾的结构断言：动画正停在它自己最后一帧上、再走一帧就结束）；
* 挂进 `SCENES`、`SEQUENCE_SCENES`、`SCENE_SEQ_FRAMES`、`SEQUENCE_EXACT_SCENES`；
* `own_run` 加它（它要自己那台 server）；文件头的场景索引加一条。

### 3.2 `scripts/battery.sh` / `docs/TEST_REGRESSION.md`

* 电池的门控说明：`全 76 场景` → **`全 77 场景`**，七张逐帧窗口（加 `battle_turn`）；
* `TEST_REGRESSION.md`：`app_tests` 1469 / `data_tests` 316（改掉那两处过期数字：
  1468 / 315），oracle 那一行加 `battle_turn` 的说明与 §5.1 的 bug 记录。

### 3.3 明确**没有**改的

* **端口回合的引擎**（不打字、拍长常数 60 帧）：§2.1 第 1/2 类。要做成"整条回合逐帧
  1:1"，得把每一拍的消息按 `per_char` 打出来、按键加速（`canABSpeedUpPrint`）、把等待
  换成 ROM 战斗脚本自己的那些（`pause`/`waitmessage`/动画结束/`waitbuttonpress`）——
  那会改动 `battle_use_potion`（它也在回合里取帧）的落点，得连它一起重标。
* **§5.1 那个训练家招式 bug**：本片量到了它的样子、写好了修法、也在 `playthrough` 上
  量到它的连带影响（§5.1），但**没有带上** —— 它会让 `playthrough_frlg.py` 的 13/13
  变红（两条不同的红），要收得连驱动那边的白屏/资源韧性一起做。
* **动画表头那一帧**（端口的 `anim.frame == 4` 画的是 ROM 两帧之后的姿势）：没动
  （§5.2）。
* **随机流**：不是能"修"的东西（§1.4）。

## 4. 门控

（四道门；mGBA 驱动的几道**串行**跑。没有跑 `scripts/battery.sh` —— 那是提交前的
事。所有数字都出自**最终源码**（`crates/` 零 diff、`scripts/visual_oracle.py` 是新
场景那一版）。）

| 门控 | 结果 | 证据 |
|---|---|---|
| `cargo test -p firered-app --lib` | **1469 passed / 0 failed / 10 ignored**（53.4 s，与基线同一个数；本片没动 `crates/`） | `/tmp/m1009/gates-tests.log` |
| `cargo test -p firered-data --lib` | **316 passed / 0 failed / 0 ignored**（1.9 s，与基线同一个数） | `/tmp/m1009/gates-tests.log` |
| 视觉 oracle（全 **77** 场景，严格） | **77/77 pass**、`strict_ok: true`、`calibration_ok: true`、`needs_review: []`、**931.7 s**（M1008 的 76 场景是 902.4 s）；新场景 `battle_turn` **0.0 % / 0 px**（20 帧逐帧 0 px 的断言也过，`worst_frame` 0）；非零的仍然只有 `battle_transition_trainer` 的 2 px（`worst_frame` 73，与 M1007/M1008 同一处、**没有变差**） | `/tmp/m1009/oracle/report.json` |
| 内容回归 | **37/37 pass**（51.1 s，与 M1006–M1008 同一个数） | `/tmp/m1009/content/report.json` |
| playthrough | **pass，13/13**（`reached` 全 13 个里程碑）、`battles: 459`、`whiteouts: 8`、`wall_seconds: 1060.2 s` —— 与 M1006/M1007/M1008 的 459 / 8 **一致**（本片对端口行为零改动，这条门控是那条论证的实测面） | `/tmp/m1009/playthrough/first-clear-report.json` |

**旧 76 张不变**：本片对端口行为**零改动**（`git status` 里 `crates/` 没有 diff），
所以旧 76 张的场景与 M1008 那一跑的一致 —— 这一跑的 76 张逐张 0 px（只有
`battle_transition_trainer` 那 2 px 的老账）就是它的实测面。

### 4.1 电池（交付说明）

本片的四道门（app 1469 / data 316 / oracle 77/77 严格 / content 37/37 / playthrough 13/13）
都在**本片最终源码**上跑过（见上表）。**提交前的 21 阶段电池与下一片（M1010"训练家空招栏"
修复）合并跑一次** —— 两片相邻、M1010 紧接着改同一棵树，合并跑的结论记在
`docs/regression-m1010/notes.md` 里；本片的门控面就是上面那五条（电池其余 16 个阶段与
本片的改动路径无关：本片只动 `visual_oracle.py` 的场景表与两份文档）。

## 5. 遗留

### 5.1 训练家表里 `.moves` 为空的栏，在端口里**一条招都没有**（本片最重的一条）

`TrainerDb::build_party`（`crates/firered-data/src/trainers.rs:92`）把表里的 `.moves`
直接交给 `Mon::new_with_ivs` —— **空数组就是"一条招都没有"**。而真机那边 `.moves = {}`
是"用等级学招"那条约定：`CreateNPCTrainerParty` 先 `CreateMon`（里头的
`GiveMonInitialMoveset` 按学招表填），只有**写了**招式的栏才用 `SetMonMoveSlot` 顶掉。
表里 **1754 只训练家怪有 1341 只（76.5 %）的 `.moves` 是空的** —— 也就是说端口里绝大
多数训练家怪只会放 STRUGGLE。

量的（都在本片的证据里）：

* 这一回合的敌对那一拍：ROM 用 **TAIL WHIP**（scan2 那页消息的 OCR），端口用
  **STRUGGLE** 加一句 **`SQUIRTLE is hit by recoil!`**（端口 `state.tsv` 的 i=96/255）；
* 修法（照着 `start_wild_battle` 对野生怪那段写，`build_party` 里空 `.moves` 时取
  `Growth::moves_at_level(species, level)` 的尾四条）在本地量过：SQUIRTLE L5 拿到
  TACKLE/TAIL_WHIP，`LEADER_BROCK` 的 ONIX 保持栏里的 TACKLE/BIND/ROCK_TOMB；
* **但它把 `playthrough_frlg.py` 从 13/13 变红两次**：
  1. 第一次死在 m08（`walking left never reached PewterCity:
     ('PewterCity_PokemonCenter_1F', 0, 5)`，7 白屏 / 109 战 / 326.7 s）—— Route 3
     那一段 `walk_to_map(g, "left", "PewterCity")` 的 12 次按键里挨了一场败仗，白屏把
     玩家送回精灵中心，而那行 `require` 是在"人还在 Route 3 上"的前提下写的；
  2. 给那一段加上白屏后的重新规划（`route3_to_pewter` 里 `try/except … continue`，
     下一圈的 `recover_pewter` 认得精灵中心）之后再跑，过了 m08/m09，又死在
     m11（`POKE_BALL is not in POKE_BALLS: []`，10 白屏 / 211 战 / 683.2 s）—— 换了轨
     迹之后这一路的**资源账**（精灵球）也对不上了。

也就是说：这条修本身是对的（真机就是这么给的），但它一上，`playthrough` 那条**确定
性**的旧轨迹就换了，而驱动里几处"假定上一个里程碑结束时玩家在哪儿、包里还剩什么"
的地方撑不住。本片按"四道门必须全绿"的规矩**把它撤了**（`crates/` 现在没有 diff），
把修法与实测记在这里，留给一片能连驱动韧性一起收的活。

### 5.2 端口招式动画的"表头一帧"是错的

端口的动画 `anim.frame == 4`（端口那一跑的 f003）画的是 **ROM 两帧之后那张姿势**
（量的：`port f003 == rom f117`，而它自己的 `f004 == rom f115/f116`），也就是动画的
第一张可见画面跳了一格。窗口绕开了它（§1.2），但它是**真账**：要收得看
`move_anim.rs` 里 SCRATCH 那条脚本的任务/精灵创建帧（端口的 af=1..4 与 ROM 的动画
前四帧一样是空帧，但第 4 帧不该有内容）。本片把它量出来、没修。

### 5.3 端口回合不打字

`Step::ShowText*`（`battle.rs:5865-5870`）只写 `self.message`，`self.typing` 在回合里
一直是 false（`typed_revealed()` 直接返回 `usize::MAX`）⇒ 整行上屏。ROM 那边每一页都
按 `per_char` 一个字一个字打。要收就是 §3.3 那条（§5.3/§5.4）：消息打字 + 按键加速 + 每拍等待按
脚本走，连 `battle_use_potion` 的落点一起重标。

### 5.4 拍长是常数

`t > 60`（`battle.rs:5109`）是端口每个 step 的等待上限，ROM 的每一拍是脚本自己的
（`pause B_WAIT_TIME_SHORT/LONG`、`waitmessage B_WAIT_TIME_LONG` = 64、动画结束、
`waitbuttonpress`）。与 §5.3 是同一件事的两半。

### 5.5 第一场战斗的 Oak 教程页整段没做

端口的 `VOICEOVER_LINES` 只有送回场那一句（`gText_ForPetesSake`），
`PrintOakText_InflictingDamageIsKey` / `KeepAnEyeOnHP` / `LoweringStats` /
`WinEarnsPrizeMoney` / `HowDisappointing` / `OakNoRunningFromATrainer` 都没有。这一场
的回合里 ROM 插的是第一页（"is the key to any battle."，`\p` 等按键），端口没有可比的
帧 —— 这也是端口回合短 3.6 倍的一大半。

### 5.6 `battle_turn` 的窗口只有 20 帧

它盖住的是"出手 → 招式动画"这一段（掷点之前）。判决线（0.5 % = 192 px）看不见窗口
以外的东西，这一场的价值就在"逐帧 0 px"这条硬约束上（窗口内每一帧都得字节相同）。
整条回合的逐帧账以**表**的形式留在本 notes（§1.3/§2.1），没有门控。

### 5.7 随机流不做对齐

两侧的种子来源不同（ROM 是 `SeedRngAndSetTrainerId` 拿 `REG_TM1CNT_L`
那个硬件计时器，src/main.c:264-268；端口是 boot 常量 `0x1F2E3D4C` 那条 LCG 在开战
时抽一次当种子）。要让"同一个回合"逐帧对上，得先让端口和 ROM 在**同一段抽签历史**
上 —— 那是另一个工程（golden trace 里的 `rng`/`rng_calls` 能做到的是"端口自己两次跑
一致"，不是"端口与 ROM 一致"）。

### 5.8 ROM 侧这一场的中段缺一截

`moves_scan`（1100 帧）停在 Oak 那页等按键上，`moves_scan2`（800 帧）是从"按键过页"
起算的 —— 两段之间的那 620 帧是 `wait`，没有逐帧 shot（"等按键"没法从画面上认，
本片是按秒表的：那条 `wait 620` 是量出来的、写死的）。要更精确得给 mGBA 侧加一条
"等某个 RAM 值"的命令（M1008 §5.7 记过：这个 libmgba 里 `emu.addMemoryCallback`
不存在）。

### 5.9 mGBA 侧不能读 I/O 寄存器

M1008 §5.7 的老账在本片又一次被绕开：本片所有判定都是像素 + RAM（血条长度是逐行数
出来的，不是读 `gBattleMons`；这一回合的伤害 5 vs 4 是数血条右端退了几像素）。

## 6. 证据清单（都在 `/tmp/m1009/`）

| 路径 | 内容 |
|---|---|
| `port/scan/`（318 张 + `state.tsv`） | **最终源码**下端口那一回合的逐帧 capture 与逐帧状态（318 帧，§1.3 的表就是它） |
| `port/scan-fixed/`（192 张 + `state.tsv`） | §5.1 那处 bug 修上之后的版本（**实验**，§2.2） |
| `rom/moves_scan/`（1100 张） | ROM 侧第一段：选招那一拍起逐帧 shot（含打字、招式动画、敌箱血条下滑、暗场、Oak 页打字） |
| `rom/moves_scan/moves_list.png` | ROM 的招式表（与 oracle 的 `rom_battle_moves.png` 逐字节相同 —— 说明驱动落点没错） |
| `rom/moves_scan2/`（800 张 + `oak_page.png`） | ROM 侧第二段：`wait 620` + 按 A 过 Oak 页之后的逐帧 shot（敌对出招、效果消息、回到菜单） |
| `analysis/hashmap.txt` | 端口帧 → ROM 帧的**整帧**相等映射（那 24 帧就是它） |
| `analysis/region_map.txt` | 按区域（场地/敌箱/我箱/消息框/两只怪）的相等映射 |
| `analysis/turn_table.txt` | **逐帧账的主表**（最终源码）：i、端口相位/消息/anim 帧、逐字节对上的 ROM 帧、否则最近邻与残差 |
| `analysis/turn_table_fixexp.txt` | 同一张表，§5.1 修上之后那一版 |
| `analysis/align.txt` | 按偏移 k 的对齐扫描（证明没有别的偏移能对上） |
| `probe/port_turn.py`、`probe/rom_scan.py`、`probe/rom_scan2.py` | 三段驱动（可重跑） |
| `probe/ocr2.py` | 战斗消息框的 OCR（用端口自己的 `latin_normal.bin` 当模板）—— TAIL WHIP 那条就是这么读出来的 |
| `probe/table.py`、`probe/turn_table.py`、`probe/region_map.py` | 逐帧比对与相位映射 |
| `probe/viz.py` | 把帧打成 ASCII（本片的"看"） |
| `scene1/report.json`、`scene1.log` | 单场景那一跑（`bedroom,battle_turn`）：`battle_turn` 0.0 % / 0 px |
| `gates-tests.log` | 两道单测门（最终源码：1469 / 316） |
| `oracle/`、`oracle.log` | 全 77 场景那一跑（最终源码） |
| `content/`、`content.log` | 内容回归 |
| `playthrough/`、`playthrough.log` | playthrough（最终源码那一跑；`playthrough-fix.log` 是 §5.1 修上之后第二次尝试的失败记录） |

（`playthrough-fix.log` 是 §5.1 修上之后那两次失败里的第二次（m11，211 战 / 10 白屏 / 683.2 s）；
第一次（m08，109 战 / 7 白屏 / 326.7 s）的记录被它覆盖了，那一行在 §5.1 里原文引着。）

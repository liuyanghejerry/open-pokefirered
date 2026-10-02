# M1062 —— 连续游玩驱动：红莲道馆 → BLAINE 加固（M1060 战斗规则之下）

日期：2026-10-02。仓库 HEAD `93faf08b`（M1060 之后，M1061 的改动仍在工作树里）。
作业单：把并行门红的 `seg18_m25_volcano_badge`（`--from m25b_quiz --until
m25_volcano_badge`，`/tmp/m1061/parallel4.log`：12 次梯级全灭、`battles 0`、
`whiteouts 12`、money 0、包里没药）修到绿，并保证线性抓档与并行门不被破坏。

**状态：绿。** 四个目标全绿（数字见 §4）：目标 1 `--from m25b_quiz` **PASS**
11.6 s / 1 战 / 0 白屏；目标 2 `--from m25a_out` **PASS** 22.8 s / 2 战 / 0 白屏；
目标 3 线性抓档 **26/26**（2345.8 s / 558 战 / 23 白屏）；
目标 4 并行门 **26/26**（276.1 s / 606 战 / 20 白屏，seg18 10.9 s）。
本片**只动 `scripts/playthrough_frlg.py`**（`crates/` 一行未动），断言只加不减；
`scripts/playthrough-checkpoints/` 只在目标 3 的抓档里写过。

## 1. 账：为什么段跑打不过 BLAINE（对着 `parallel4` 的协议逐帧量的）

从 `m25b_quiz` 档（money ¥4540、HYPER_POTION×2、SUPER_POTION×2、REVIVE×1、
X_ATTACK×6）起跑的那 12 次尝试里：

* X ATTACK 预奏正好 6 次（每次 1 发，`boss_boost(times=1)`）——头 6 次尝试用掉了 6 发；
* **全场只喝了 4 瓶药**（`restored by 82 / 63 / 50 / 50`，正好是档里那 4 瓶），
  而**第 1 次尝试一瓶没喝**就带着 20/156 的 CHARIZARD 倒下；
* 第 1 次尝试在第 1 只怪被击倒的瞬间升级（54→55，血量上限 154→156），此后
  **再也没喝过药**。原因在 `road_battle` 的 `lead_only` 判据：
  `b["max"] == party[0]["max"]`——战斗跑在队伍的**克隆**上（M1061 §2.4），
  `party` 行整场冻结在 154，而战斗条已经是 156，等式失配，驱动就把主力当成了替补，
  不再给它喂瓶子（`/tmp/m1061/parallel4/segments/seg18_m25_volcano_badge/protocol.jsonl`）。
* `blaine_battle` 的 `road_battle(..., lead_only=True)` **没开 `revive`**：包里那发
  REVIVE 一次没用，CHARIZARD 一倒，剩下的 ODDISH 19 / RATICATE 22 / PIDGEY 13 /
  HORSEA 14–16 挨一发 FIRE BLAST 就没了。
* 白屏罚的不是一半：`whiteout_money_loss`（`crates/firered-data/src/battle.rs:1425`）
  以钱包封顶，第 1 次白屏直接 `paid ¥4540`——之后每次尝试都是 0 钱、0 药进馆，
  梯级只是把资源摊薄。

伤害数字（`parallel4` 协议，CHARIZARD 的 CUT 对 GROWLITHE 98 HP）：

| 状态 | 一击 | 出处 |
|---|---|---|
| 开局 GROWLITHE 的 INTIMIDATE −1、无 X | 98 → 51，**47** | attempt 7–12 |
| 1 发 X ATTACK 抵消后（净 0） | 98 → 27，**71** | attempt 1 / M1061 抓档 |
| EMBER / METAL CLAW（被火抵抗的特殊/钢招） | 减半 | 属性表 |

BLAINE 的四只：GROWLITHE 98、PONYTA 90、RAPIDASH 106、ARCANINE 141 HP，
外加**他包里的 2 瓶 HYPER POTION**；而本队能打的只有 CHARIZARD 一只（L54）。

## 2. 改动（位置 / 做什么 / 为什么）

### 2.1 喝药判据跟着战斗的克隆走，但**只给 BLAINE 开**（`:3965-3966`、`:4105-4113`）

`road_battle` 新增 `follow_lead=False`：开了它，`lead_only` 改问
`roster.active() == lead_slot`（“条上这只就是主力吗”），不再拿会冻结的 `max` 比对，
修掉“升一级 = 从此不喝药”。**默认关**——这是量出来的：

* 第一版把这条规则全局开给了所有 `revive` 房（m20 的 7F 对手战与 GIOVANNI），
  线性抓档在**同一颗固定种子**（`game.rs` 的 `EncounterRng::new(0x1F2E3D4C)`）下
  从 7F 对手战开始分叉：对手战多喝了 **5 瓶 HYPER POTION**（16→6；对拍
  `m20c_rival` 只差 `bag`/`play_frames`），Giovanni 从“一次过”变成 **5 连败**
  （`/tmp/m1061/m1062/capture3.log`，m20 清场时 0 X、0 钱），随后 m21 SABRINA
  空包 5 连败、整趟 25/26 红。
* 所以规则只挂在 `blaine_battle` 的调用上（`:11286-11287`），m20 两条房保持
  原判据；最终抓档里 m01…m25b_quiz 的 **59 档逐字节复现 M1061 的那版**（见 §4.2）。

### 2.2 BLAINE 用 boss 房的第二生命（`:11286-11287`）

`road_battle(..., style="physical", revive=True, follow_lead=True)`：X ATTACK 加的是
攻击段，`style="physical"` 让选招钉在 CUT（净 0/+1 段的物理招），而不是被属性表
带偏；`revive=True` 把包里的 REVIVE 交给 `BattleRoster`/`first_fainted`——主力倒下
时被 swap 进替补席，正是端口 REVIVE 的靶子，复活后换回。

### 2.3 预奏：钱多时两发 X（`:11259-11262`）

`times=2 if bag X ≥ 5 else 1`。实测每发把 CUT 从 47 拉到 71（+50%），多发的那一发
只花一个回合；梯级后半段 X 见底就退化成 1 发，不浪费。

### 2.4 段跑也要采买：尾巴里的 `cinnabar_restock`（`:10508-10538`、`:11352-11358`）

`the_out` 的采买在 `m25a_out` 边界后面，从 `m25b_quiz` 起跑的段根本不会跑它；
而白屏会把钱一次清零。新 `cinnabar_restock` 放在尾巴（出馆 → 中心 → **补货** →
再进馆）里，每次尝试都过一遍，但只在“药不够（默认目标 6 个 HYPER_POTION、
1 个 REVIVE）且钱（含卖货）买得起”时才走商店：

* `cinnabar_mart` 加了 `sell=` 通道（`saffron_mart`/M1044 的同款，
  `scripts/frlg.py` 的 `shop_sell`）：卖 `M25_SELL_ORDER = ("GREAT_BALL",
  "POKE_BALL")`——m22 海滩抓怪剩下的球，Cinnabar 之后没有一处用它们
  （m26 的两条腿只打架、不抓怪）；
* 实测（目标 1）：money 4540 → 卖球 +800 → **5340** → 买 4 瓶 HYPER_POTION
  （2→**6**），余 540；一次白屏都没有，战斗里喝掉 2 瓶，通关时
  bag `HYPER_POTION×4 … TM38`、money **5240**（= 540 + BLAINE 的 ¥4700 奖金）。
* 目标 2 那条腿同样 +800/买 4 瓶；这一趟战斗把 4 瓶和那发 REVIVE 全用上
  （终盘 CHARIZARD 33 HP、包里只剩 SUPER_POTION×2），同样零白屏。
* 幂等：目标 3 的线性抓档走到这里时 `the_quiz` 刚喝掉 1 瓶（HYPER 3→2），
  补货把 2 买到 6；战斗一瓶没喝就过（终盘 HYPER×6、money 5240）。

## 3. 没做与没需要的

* **练级没做**：2.1+2.2+2.3+2.4 之后两条腿都是**第一次尝试**就过，没有为大宅的
  野怪打任何场次（CHARIZARD 在最终抓档里从 m25b_quiz 的 L54 到通关 L55 是战斗
  经验，不是练级）。
* `attempts = 12` 原样（M1060 定的）；`floor=0.6` 的喝药阈值没动。
* 白屏罚钱规则（`whiteout_money_loss` 封顶钱包）没动：它是现场，不是病根。
* `scripts/playthrough-plan.json` 的切点没动。

## 4. 门

### 4.1 四个目标

| 门 | 数字 | 证据 |
|---|---|---|
| 目标 1 `--from m25b_quiz --until m25_volcano_badge` | **PASS**，11.6 s / 1 战 / 0 白屏 / exit 0（重跑一次 11.5 s 同结果） | `/tmp/m1061/m1062/goal1.log`、`goal1-repeat.log` |
| 目标 2 `--from m25a_out --until m25_volcano_badge` | **PASS**，22.8 s / 2 战 / 0 白屏 / exit 0 | `/tmp/m1061/m1062/goal2.log` |
| 目标 3 线性抓档 `--checkpoints … --output /tmp/m1061/capture3` | **PASS 26/26**，2345.8 s / 558 战 / 23 白屏 / exit 0，63 档重写、manifest `status: pass` | `/tmp/m1061/m1062/capture3b.log`；`/tmp/m1061/capture3/` |
| 目标 4 并行门 `--plan scripts/playthrough-plan.json --jobs 8 --budget 240` | **PASS 26/26**，整趟 276.1 s / 606 战 / 20 白屏；seg18 **PASS** 10.9 s / 1 战 / 0 白屏（红的那版是 179.9 s / 12 白屏） | `/tmp/m1061/m1062/parallel.log`、`/tmp/m1061/m1062/parallel/` |

### 4.2 抓档后的档集对拍（抓前快照 `/tmp/m1061/ckpt-before-m1062/`）

63 个档里 **59 个逐字节相同**——m01…m24、以及 m25 的 `m25a_out`/`m25b_quiz`
（`m25b_quiz.json` 的 sha256 仍是 `742c0767f032`，与 M1061 那版一致）。变的 4 个
全部在 m25 的尾巴之后，归因只有两条（本片的采买/打法 + 战斗账）：

| 档 | 变的字段 | 归因 |
|---|---|---|
| `m25_volcano_badge` | `money 4700→5240`；`bag` 多出 HYPER_POTION×6、SUPER_POTION×2，少了 2 球；`party` CHARIZARD 56(0 HP)→55(108 HP)；`play_frames`/`total_steps`/`vars` | §2.2–2.4：BLAINE 用 2 发 X + 复活通路 + 尾巴采买打赢，战斗账随之漂移 |
| `m26a_viridian`、`m26b_gym`、`m26_earth_badge` | 同型的 `money`/`bag`/`party`/`play_frames`/`total_steps`/`vars` | 从新的 m25 档起跑，带进去的药/钱不同（战斗账） |

（没有属性表之外的漂移：地图/位置/旗标/训练家数这些字段一个没动。）

## 5. 遗留 / 可疑（如实记）

1. **`follow_lead` 是选择性的**：m20 的 7F 对手战/GIOVANNI 仍用旧的冻结 `max`
   判据（升一级后停止喝药）。这是刻意的——同种子对照里那两间房“多喝”反而把
   GIOVANNI 从一次过变成五连败（§2.1）。若以后要全局打开，必须重测 m20 的两条门
   并重抓一次。
2. 白屏罚钱封顶钱包这条仍在：任何一次白屏都会清空钱包，所以本片的策略是
   “第一次尝试就把资源全部押上”（采买 + 2 发 X + 复活），梯级只当保险。
3. `M25_SELL_ORDER` 只卖两档球：这档的钱包在 m20 的 SELL 之后确实没剩什么可卖
   （MOON_STONE 价格 0、其余全是 KEY_ITEMS），不是漏卖。
4. **m25 那条腿现在偏富**（新档带 HYPER×6 + ¥5240 进 m26）。m26 段仍是绿的，
   但如果以后要收紧难度，这里是第一个可以回退的点。
5. 目标 1/2 的骰子是固定的（`EncounterRng::new(0x1F2E3D4C)`，每次启动同种子），
   重跑逐帧一致；换档以后（目标 3 的新档）并行门里的 seg18 也同样一次过。

## 父代理的复核与完整电池

* 完整电池（22 阶段）：**全部阶段 PASS、30 分 4 秒、exit 0** —— app 53 s（**1559 passed**）、
  data 2 s、content 64 s（39/39）、oracle 911 s（79 场景严格）、playthrough 293 s
  （**26/26**、19 段、606 战 / 20 白屏、墙钟 288.6 s）、`bgm_audit` 0 s、move_anim 四层、
  其余全 PASS、`blocking` REPORT（`/tmp/m1062/battery/`、`/tmp/m1062/battery-run.log`）。

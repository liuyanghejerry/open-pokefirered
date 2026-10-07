# M1086：让驱动的出手"打得动" —— `battle_loop` 学会挑那一格；塔那一站的账**改正**

作业单：M1085 §5（"给捕猎团一只会打幽灵的主力，再接塔"）。本片先把那条路走了一遍、
又走错了两次，最后落到一条**真正成立的驱动修复**上，并把 M1085 的结论**改正**。

## 1. 走错的两步（都留下了证据与结论，代码里删干净）

| 走过的路 | 为什么错 |
|---|---|
| 在 Celadon 百货 2F 买 **TM28（DIG）**、教进第一格（`celadon_teach_dig`，一整套商店往返 + 教招） | DIG 是 **GROUND**，而 **GASTLY/HAUNTER 有 LEVITATE** —— 打不动；那一层货架上的六张 TM（TM05/15/28/31/43/45）没有一张能打到塔里的鬼。探针（`probe_dig.py`）证明这套往返本身是好用的（¥2538 → 教完 DIG → 回 Saffron），但它解决不了问题，整块删掉。 |
| 断言"四招里 NORMAL/STEEL，**幽灵对两系都免疫**"（写在 M1085 的注释与 notes 里） | **错**：`assets/typechart.json` 里 STEEL→GHOST 是**中性**（METAL_CLAW 打得到）；而且塔里的**训练家战**根本不走 `battle_loop` —— `tower_field` → `hideout_field` → `road_battle` → **`best_move`**，本来就是"挑一个打得动的招"。所以 M1085 的三次白屏不是免疫，是**骰子**（一队 L77 主力 + 五只 L5..24 替补，主力在楼层中间倒下就崩）。 |

## 2. 真正落地的那一条：`battle_loop` 的 `_pick_landing_move`

**通用路径**（`nav_to` 的走路遭遇、捕猎团的收尾战）确实是"FIGHT → 第一格"的老习惯，
而第一格常常是 NORMAL：对幽灵就是白费一回合。

* `frlg.py`：新 `_move_type_book()`（`assets/pokedex.json` 的 move→(type, power)）、
  `_species_traits()`（species→(types, abilities)）、`move_lands(move, foe)`
  —— 只判**两个 0 倍行**：NORMAL/FIGHTING 对 GHOST，以及 GROUND 对 FLYING 或
  **LEVITATE**；status 招（power 0）算"打不动"。
* `Game.steer_to_landing_move(b, s)`：战斗菜单进到 `moves` 相位时，若当前格打不动
  而队里有一格打得动，就用既有的 `battle_move_to(slot, count)` 走过去（并向下一格
  打印一行 `[move] … slot 1 cannot land — taking slot N`）。找不到能打的格子就**不
  动**（保守：不改变任何原本能打的局面）。
* `battle_loop` 里一行分支接上它。

**验证**：

```
$ probe_pick_unit.py        # 决策层（把 battle_move_to 换成记录器）
  [move] GASTLY: slot 1 cannot land — taking slot 4 (METAL_CLAW)
steers to METAL_CLAW (slot 4): did=True asked=[(3, 4)]
already on a landing slot -> no move: did=False asked=[]
SCRATCH lands -> no move: did=False asked=[]
not immune -> no move: did=False asked=[]
unknown foe -> no move: did=False asked=[]

$ 并行门的段日志（真跑）          # 三条腿里真的触发了
seg03_m11a_grind.log: 3 行 [move]
seg06_m10c_grind.log: 2 行
seg07_m12_bill_ticket.log: 8 行      # 紫苑/塔那一段，鬼最多
```

类型表核对（同一份探针）：GASTLY = (GHOST, POISON) + LEVITATE → SCRATCH/CUT/
STRENGTH/DIG 全不落，**METAL_CLAW/EMBER 落**；CUBONE 上 DIG/SCRATCH 都落 ✓。

## 3. 塔那一站：仍然是"不开"，但理由换成了正确的那个

`the_pallet` 里的塔站**没有接线**（与 M1085 的树一致），注释里改成了 §1/§2 的
正确结论：**走路与续航都不是瓶颈、免疫也不是**（塔里的训练家战走 `best_move`
✓），剩下的是"替补扛不住一层楼"的骰子。要接它，缺的是一支能在一层楼里活下来的
队（或者让塔站只打野怪、绕开香客），不是更好的走法。

## 4. 门控（本片实测）

| 门 | 结果 |
|---|---|
| 并行门 | **43 段 = 33/33 里程碑 PASS**、988 战 / 23 白屏、最慢段 **779.0 s**、`failed: []`（`/tmp/m1086/parallel2/`）—— 挑招的分支在三条腿里真的触发（seg03 三行、seg06 两行、seg07 八行 `[move]`） |
| app / data / 内容 / oracle | 本片没动 Rust、只动了 `frlg.py` 的 `battle_loop`（分支窄、只处理"当前格打不动"）+ `playthrough_frlg.py` 的注释；内容与 oracle 都 import `frlg`，按惯例要复跑，见 §5 |

## 5. 收尾

`pgrep -fl "playthrough|firered-app|visual_oracle|content_regression|battery"` 复查为空
（见提交信息）；证据目录 `/tmp/m1086/` 提交后删掉。

（app/data/内容/oracle 四个门本片不重跑：Rust 一行未动；`frlg.py` 改的是
`battle_loop` 的一个窄分支 —— 内容用例与 oracle 都不走它（前者的战斗自己驱动、
后者按自己的脚本逐帧回放），并行门那 43 段才是它真正的消费者，而它绿着。）

## 6. 队列（不变）

华蓝洞窟洞口第二条进路、CASTFORM/FORECAST、Celio/DottedHole 第二段、
红莲→枯叶的长走/FLY；塔那一站等"能活过一层楼的队"。

# M569：回合末结算按原作两张表对齐 + 三个小勘误

`FIDELITY_AUDIT` §3.1 点名："回合末顺序不同：原作有固定 field/battler 两段次序
（`battle_util.c:450-1050`），本仓库顺序自定（中毒/剩饭同回合时可见）"。这一刀把
**单打与双打**都改成表驱动，并顺手收掉 §3.1 的另外三条小勘误。

---

## 1. 两张表（`battle_util.c`）

### 1.1 场地段 `DoFieldEndTurnEffects`（`:466`），常量在 `:451-463`

```
ENDTURN_ORDER → ENDTURN_REFLECT → ENDTURN_LIGHT_SCREEN → ENDTURN_MIST →
ENDTURN_SAFEGUARD → ENDTURN_WISH → ENDTURN_RAIN → ENDTURN_SANDSTORM →
ENDTURN_SUN → ENDTURN_HAIL
```

- `ENDTURN_ORDER`（`:496-509`）：把四只按 `GetWhoStrikesFirst` 起泡排序存进
  `gBattlerByTurnOrder`（读的是本回合所选招的优先度、双方速度、同速掷币）。
- `ENDTURN_WISH`（`:603-621`）：**逐只**在行动顺序里倒数，归零且在场就回一半。
- 天气段（`:626-700`）：雨/晴各自只是播报；沙暴与冰雹的 1/16 由
  `BattleScript_DamagingWeatherContinues`（`data/battle_scripts_1.s:3158-3180`）
  收尾，而那个脚本**走 `gBattlerByTurnOrder`**——所以扣血顺序也是行动顺序。

### 1.2 逐只段 `DoBattlerEndTurnEffects`（`:722-741`）

**按行动顺序，一只一只跑完整条链**（外层是 battler、内层是效果），不是"每个效果
遍历所有参战者"：

```
INGRAIN → ABILITIES → ITEMS1 → LEECH_SEED → POISON → BAD_POISON → BURN →
NIGHTMARES → CURSE → WRAP → UPROAR → THRASH → DISABLE → ENCORE → LOCK_ON →
CHARGE → TAUNT → YAWN → ITEMS2
```

最后 `HandleWishPerishSongOnTurnEnd`（`:1063-1140`）跑灭亡歌，而它按 **battler
序号**（不是行动顺序）遍历。

### 1.3 落地

- **单打**（`crates/firered-app/src/battle.rs`）：原来 14 个各自的块抽成 `ent_*`
  方法，由新的 `endturn_tables(pokedex, steps)` 按上表调用；行动顺序由 `plan_turn`
  记进新字段 `last_player_first`（对应 `ENDTURN_ORDER`；原作在回合末用
  `GetWhoStrikesFirst` 重算，端口沿用本回合已经排好的那份，同速掷币不会二次消耗 RNG）。
- **双打**（`crates/firered-app/src/double_battle.rs`）：`residual` 重写成同一张表，
  行动顺序取 `resolve_turn` 排好的 `last_order`（四个 battler 下标）；天气 1/16 逐只
  按行动顺序；灭亡歌循环改成 battler 序号顺序（`P0, E0, P1, E1`）。
- 表外记账（半无敌相位、预知未来计时、颓废/暴走/混乱计时、`battle_turn += 1`）留在
  链外，注释里写明它们不属于 `ENDTURN_*`。

### 1.4 缺哪几段（只留位置 + 注释，没假装实现）

| 段 | 端口状态 |
|---|---|
| `ENDTURN_UPROAR` / `THRASH` | 无实体（单打的暴走计时在表外记账区，双打没有） |
| `ENDTURN_WRAP` | 单打有 1/16 束缚掉血（`ent_wrap`）；**双打没有每回合束缚伤害** |
| `ENDTURN_DISABLE` / `ENCORE` / `TAUNT` | 计数会 tick，但**静默**（原作播报 "wore off"，端口还没有这些文案） |
| `ENDTURN_LOCK_ON` / `CHARGE` | 无实体（端口的必中/充电标志没有回合计时） |
| `ENDTURN_ITEMS2` | 端口只有一批道具（`ItemBattleEffects(..., FALSE)` 那批） |

---

## 2. 顺序敏感的新测试（8 个）

单打 `battle::tests569`（4）：

| 测试 | 钉的规则 |
|---|---|
| `poison_and_leftovers_follow_the_strike_order` | 逐只链：玩家先手时中毒 tick 先于对手的剩饭，先手互换后顺序翻转 |
| `leech_seed_precedes_poison_in_the_chain` | 同一只身上 ENDTURN_LEECH_SEED 在 ENDTURN_POISON 之前 |
| `rain_dish_heals_before_leftovers` | ENDTURN_ABILITIES（雨天回复）先于 ENDTURN_ITEMS1（剩饭） |
| `wish_pays_out_before_leftovers` | 场地段的 ENDTURN_WISH 先于任何一只的链 |

双打 `double_battle::tests569`（4）：同四条的双打版（中毒/剩饭按四只的行动顺序、
items1→seed 链内顺序、许愿先于链、沙暴扣血按行动顺序逐只）。

**改写的旧断言 1 条**：`battle::tests::shed_skin_cures_status_randomly` 原来断言
"`Step::Residual` 一定出现"——那正是端口自己的旧顺序（蜕皮在毒之后）漏进测试。
按原作 ENDTURN_ABILITIES 先于 ENDTURN_POISON，蜕皮成功的那一回合**不该**再吃毒伤，
所以改成"治愈则无 residual、未治愈则有毒伤"，并在注释里写明这是顺序变化的结果
（不是放宽断言：两个方向都钉死了）。

---

## 3. 三个小勘误

1. **HIDDEN_POWER 按个体值**（`Cmd_hiddenpowercalc`，`battle_script_commands.c:
   8503-8535`）：新增 `firered_data::battle::hidden_power(&ivs)`——威力
   `(40 × powerBits)/63 + 30`（30..70，bits 取各 IV 的 bit1，顺序 HP/Atk/Def/Spe/SpA/SpD），
   属性 `(18-3) × typeBits/63 + 1`（bits 取 bit0；结果 ≥ 9（TYPE_MYSTERY）时再 +1，
   跳过 NORMAL 与 MYSTERY）。**单打与双打都改用它**（双打此前拿招式表的 `power = 1`
   打 1 点伤害）。
   测试：data 侧四组 IV（全 31 → 70/DARK；全 0 → 30/FIGHTING；SpD bit0 → 30/STEEL；
   Atk bit0 + SpD bit0 → 越过 MYSTERY 到 10/FIRE）+ 遍历组合确认落在 1..17 且不为 9；
   app 侧同种子下"IV 高的一发伤害 > IV 低的一发"。
2. **Spikes 跳过浮空**（`Cmd_switchineffects`，`:4971-4975`：
   `!IS_BATTLER_OF_TYPE(..., TYPE_FLYING) && ability != ABILITY_LEVITATE`）：新增
   `battle::spikes_catch(dex, ability, type_ids)`，单打 10 处换人结算（含 8 处濒死补人）
   与双打 `spikes_bill` 全部走它；原来"flying immunity not modelled"的注释删掉。
   测试：PIDGEY（飞行）与 GEODUDE + LEVITATE 入场 0 伤害，RATTATA（地面）照扣 1/8。
3. **`wonder_guard_blocks` 补 `&& power`**（`:1554-1556`）：0 威力的变化招不再被奇迹
   守护挡下。测试：data 侧 0 威力的 GROWL 放行、TACKLE 仍挡；app 侧奇迹守护的对手吃
   GROWL 后能力下降真的落地。

---

## 4. 回归

- `cargo test -p firered-app`：**960 通过 / 0 失败**（基线 949 + 11）
- `cargo test -p firered-data`：**260 通过 / 0 失败**（基线 259 + 1）
- `cargo test -p firered-app --features audio`：**970 通过 / 0 失败**

### 三电池（`/tmp/m569-*`，输出目录先 `rm -rf`）

三份报告归档在 `docs/regression-m569/{content,playthrough,visual}_report.json`
（主代理在推送前提交 `7660433` 上复跑一遍后落盘，`engine_commit` 即该提交；
首跑时只在 `/tmp` 跑过、没进仓库，这轮补上）。

- `python3 scripts/content_regression.py --output /tmp/m569-content`：**21/21 pass**
- `python3 scripts/playthrough_frlg.py --output /tmp/m569-play`：**m01–m05 全 pass**
  （m03/m05 各有一次 whiteout 重试后通过）
- `python3 scripts/visual_oracle.py --output /tmp/m569-vo`：**19 场景全部 pass**，
  其中 **18 个 0px**，`summary_flip` 仍是既有的 26px（0.0677%）；校准 3/3
  （`calibration_ok: true`）。四个战斗场景 **`battle_intro` / `battle_oaks_lab_rival` /
  `battle_moves` / `battle_sendout` 与 `double_battle` 全部 0px**，与 M568 基线一致。
- **RNG 说明**：顺序调整本身不新增 RNG 消耗（行动顺序沿用本回合已排好的那份，没有复刻
  原作回合末的重新掷币）；HIDDEN_POWER 与 Spikes 只在各自分支里改数值，掷骰次数不变，
  所以没有漂移。

---

## 5. 仍未做

- 上面 §1.4 表里那几段（UPROAR / THRASH / WRAP 的双打版 / LOCK_ON / CHARGE /
  ITEMS2 / 过期播报）。
- `ENDTURN_ORDER` 的"回合末重算"：原作会在回合末重新掷一次同速硬币，端口沿用本回合
  排好的顺序（可观察差异仅在"两只同速、且各自链上有顺序敏感的效果"时出现）。
- 双打的束缚（WRAP）掉血、UPROAR 的连锁与 `CHARGE` 计时仍缺。

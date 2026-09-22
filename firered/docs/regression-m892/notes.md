# M892 — 动态招式威力（MAGNITUDE）那条链

日期：2026-09-23。范围：`crates/firered-app/src/battle.rs`（`DynPower` /
`magnitude_power` / `magnitude_number`、`Step::Attack` 的 `dyn_power`、
`strike_inner` 里把抽签提到命中判定之前、`StrikeBeat::PreText` 两拍、
`start_move_anim` 的威力参数、`forced_move_power` 固定装置）、
`crates/firered-app/src/debug_srv.rs`（`force_move_power`）、
`crates/firered-app/src/move_anim.rs`（`AnimTask_IsPowerOver99`）、
`scripts/move_animation_differential.py`（那份独立的 Python 实现同步）、
`docs/regression-m892/`。

## 1. 动态威力：谁写、什么时候算、谁用

原作的线是一条**全局变量**的链（M882 §3 已经量过一半，这里补全）：

```
BattleScript_EffectMagnitude（data/battle_scripts_1.s:1679-1688）
  attackcanceler → attackstring → ppreduce → selectfirstvalidtarget
  → magnitudedamagecalculation        ← Cmd_magnitudedamagecalculation，:8284-8335
                                        roll = Random() % 100
                                        gDynamicBasePower = 10/30/50/70/90/110/150
                                        PREPARE_BYTE_NUMBER_BUFFER(gBattleTextBuff1, 2, magnitude)
  → pause B_WAIT_TIME_SHORT（32）→ printstring STRINGID_MAGNITUDESTRENGTH
  → waitmessage B_WAIT_TIME_LONG（64）→ BattleScript_HitsAllWithUndergroundBonusLoop
        → attackanimation → Cmd_attackanimation
              BtlController_EmitMoveAnimation(…, gBattleMovePower, …)   [:1688]
        → damagecalc → CalculateBaseDamage(…, powerOverride = gDynamicBasePower, …)
              gBattleMovePower = powerOverride                        （src/pokemon.c:2398-2401）
```

* **谁写**：`gDynamicBasePower` 的写者一共八处（另加隐藏威力的 `Cmd_hiddenpowercalc`）——
  `Cmd_magnitudedamagecalculation`（MAGNITUDE）、`Cmd_remaininghptopower`（FLAIL/REVERSAL）、
  `Cmd_rolloutdamagecalculation`（ROLLOUT/ICE_BALL）、`Cmd_furycuttercalc`（FURY_CUTTER）、
  `Cmd_friendshiptodamagecalculation`（RETURN/FRUSTRATION）、`Cmd_presentdamagecalculation`
  （PRESENT）、`Cmd_scaledamagebyhealthratio`（ERUPTION/WATER_SPOUT）、
  `Cmd_weightdamagecalculation`（LOW_KICK）。
* **什么时候算**：MAGNITUDE 那条在**命中判定之前**（脚本顺序如此，甚至在 `accuracycheck` 之前），
  抽出来的数既是伤害的 `powerOverride`，也是动画的 `gAnimMovePower`。
* **谁用**：伤害（`CalculateBaseDamage`）× 动画（`BtlController_EmitMoveAnimation`）。
  动画那一侧就是 M882 量到的振幅：`AnimTask_HorizontalShake` 的 `args[1] == 0` 时
  振幅 = `gAnimMovePower / 10 + 3`（battle_anim_ground.c:560-563）。

**端口这一侧**（M892）：

| 原作 | 端口 |
|---|---|
| `magnitudedamagecalculation`（抽签 + 写 `gDynamicBasePower`） | `strike_inner` 在命中判定之前、用 `magnitude_power(roll)` 抽一次（`battle.rs`），写进**这一步**的 `Step::Attack.dyn_power`（新字段 `DynPower { power, magnitude }`）——表在 `magnitude_power`，反查在 `magnitude_number` |
| 伤害的 `powerOverride` | 抽签结果直接写进那次伤害用的 `mv.power`（原来的 `MoveEffect::Magnitude` 分支删了，改成"已经抽过"） |
| 动画的 `gBattleMovePower` | `start_move_anim` 多一个 `power: Option<u16>`：有动态威力就用它，否则回落招式表（`None` = 别的那几招，行为与从前一致） |
| 抽签本身是 RNG | 调试协议新 `force_move_power`（`Battle::forced_move_power`）把**下一次**带动态威力的招式钉成给定桶（0 = 不钉），给 oracle 用；`magnitude_number` 负责把威力翻回台词里的数字 |

**没动的**：另外七个写者仍各自在伤害分支里算（动画那侧还是拿表里的威力）——同一条缝，
这一轮按"切小"没抬上来（§6）。

## 2. 台词与 `AnimTask_IsPowerOver99`

* **台词**：`printstring STRINGID_MAGNITUDESTRENGTH` = `sText_MagnitudeStrength`
  （`src/battle_message.c:208`）= **"MAGNITUDE {B_BUFF1}!"**，`{B_BUFF1}` 是
  `PREPARE_BYTE_NUMBER_BUFFER(gBattleTextBuff1, 2, magnitude)` 写进去的数字（4..10，
  不是 `%02d`：真机那一帧就是 "MAGNITUDE 8!"）。它在**攻击动画之前**打
  （`pause 32` → 打印 → `waitmessage 64` → 才进 hit chain），所以动画的几十帧里
  消息框一直是那一句。
  端口：`Step::Attack` 应用时若带 `magnitude`，先把攻击词照常铺上，再把
  `pending_magnitude`（那一句 + 这一招的 move/power）挂上，`strike` 进新的
  `StrikeBeat::PreText`：等攻击词打完 → `pause 32` → 换成 "MAGNITUDE {n}!" →
  `waitmessage 64`（A/B 可以提前结束，`Cmd_waitmessage` 的早退）→ **这时才**
  `start_move_anim(power)` → `StrikeBeat::Anim`。
* **`AnimTask_IsPowerOver99`**（battle_anim_ground.c:713-717）：`Move_MAGNITUDE` 的第一条
  命令。它只做`gBattleAnimArgs[15] = gAnimMovePower > 99`，**同一个回调里自毁**，
  所以紧跟的 `waitforvisualfinish` 隔一帧就过，`jumpargeq 15, …` 随后选
  `MagnitudeRegular`（≤99）或 `MagnitudeIntense`（带两次调色板闪烁）。
  端口过去把它当未知任务给兜底寿命（M882 量到多等 ~24 帧：摇晃从"自己的第 28 帧"才起），
  现在按"写 args[15] 后当场销毁"建模（`move_anim.rs` 的即时查询分支，注意它写的是
  **args[15]**，不是 `jumprettrue` 家族的 `ARG_RET_ID`=7）。
  **时长**：`move_animation_differential.py --selftest` 的 LAYER1 用一份独立的 Python
  实现重算整条动画的帧数与 SFX 时刻——MAGNITUDE 从 `rust=118 / python=143`（差 25 帧，
  正是那个兜底寿命）变成**两边一致**（同步了 Python 那份的 `AnimTask_IsPowerOver99`）；
  全 356 招 frames + SFX 逐条相同。

## 3. 时长前后

| | 修之前 | 修之后 |
|---|---|---|
| 动画起点（摇晃第一写） | 自己的第 **28** 帧（M882 实测；`IsPowerOver99` 的兜底寿命挡着） | 脚本自己的帧号：真机是激活后第 **3** 帧（M882 量过），端口现在也是——动画帧 **2** 还没动、**3** 动了（下面的配对用的是 2 和 4） |
| MAGNITUDE 的动画总帧数（差分自检） | 143（rust 与 Python 两边都 143：Python 照抄了同一套"未知任务"兜底寿命，所以自检**没红**，是假绿）| **118**，rust 与 Python 一致（356 招全过）；差的 25 帧正是那个兜底寿命 |
| 振幅 | 3（表里 `power = 1`） | `gDynamicBasePower / 10 + 3`（magnitude 5 → 30 → **6**；M882 那一场 magnitude 8 → 90 → **12**） |
| 消息框 | "CHARMANDER used MAGNITUDE!" | 先攻击词，再 **"MAGNITUDE {n}!"**，动画期间一直是它 |

## 4. oracle：**没有**上（原因写清），但逐帧证据有

**没上**：MAGNITUDE 那条链在**按键与动画之间**有 ~270 帧（攻击词 + 32 + 台词 + 64），
而 oracle 每一跑都会**重造** `battle_oaks_lab_battle_rival.ss1`（`[setup]` 那一步），
造出来的 state **逐跑不同字节**（四次跑的 md5：`40909d2a…`、`2d68b12c…`、`f0cc421d…`、
缓存的 `64ca9a8a…`）。抓帧只能写死帧数（ROM 驱动只有 `wait` / `shot` 的帧计数，
没有"等到动画已激活"这种状态判据），而**同一个目标屏**在三跑里要的
`hold A 4` → `wait` 分别是 **265 / 268 / 271**——每跑都得 +3 才追得上。两边能对上的
窗口只有"台词打完…摇晃第一写"这一段 ~18 帧（真机 4 帧/字打完 12 字的 "MAGNITUDE 5!"
= 48 帧，`waitmessage` 64 帧，再加起手 2 帧），也就是**写死一个 offset 就等于把确定性
押在 state 逐跑一致上**，而实测它不一致。不是抽签的问题（抽签已经用 `force_move_power`
钉死，两边的帧都是 "MAGNITUDE 5!"）。
按规矩：不用排除区、不放宽比例、不为绿改抽签，所以这个场景**没有注册**
（`SCENES` 仍是 58）；下面的逐帧配对是**手工**对齐的（不进门控）。

**有的证据**（一次探针 + 一次端口摆拍，两边都量化到 5-bit 后比）：

| 配对 | 结果 |
|---|---|
| 端口的动画帧 **2**（PreText 的 `waitmessage` 里，消息框是 "MAGNITUDE 5!"；地形还没动）↔ 真机探针帧 `h002`（还有 `h001`↔`f1`、`h004`↔`f2` 两个同相位的配对） | **0 px**（`preshake_rom_vs_port.png`） |
| 端口的动画帧 **4**（摇晃第一写之后的相位：地形 **−6**、双方各 **+3**）↔ 真机探针帧 `h006` | **0 px**（`shake_rom_vs_port.png`） |
| 端口的动画帧 **8**（整个摇晃周期绕回来的同相位：地形 −6、双方 +3）↔ 真机探针帧 `h008` | **0 px** |

后两张正是 M882 缺的那一屏，说明动态威力真的走到了动画里：`MagnitudeRegular`
（威力 ≤ 99 那条，脚本里两条 `AnimTask_HorizontalShake`——一条摇地形、一条摇双方）
把地形和两只怪都摇起来，振幅 = `gAnimMovePower / 10 + 3` = 30/10 + 3 = **6**（地形），
双方精灵跟着 **±3**、比地形晚一帧起。位移是**从图上量的**（两个量：椭圆左缘所在
row 104 上第一个非背景像素，跟两只怪各自色系的外框；两边同一套量法）：

| 帧 | 地形 | 敌方 | 我方 |
|---|---|---|---|
| 端口 `f2` / 真机 `h002` | 23（静止） | 0 | 0 |
| 端口 `f3` | 17（−6） | 0 | 0 |
| 端口 `f4` / 真机 `h006` | 17（−6） | +3 | +3 |
| 端口 `f5` | 29（+6） | +3 | +3 |
| 端口 `f6` / 真机 `h007` | 29（+6） | −3 | −3 |
| 端口 `f7` | 17（−6） | −3 | −3 |
| 端口 `f8` / 真机 `h008` | 17（−6） | +3 | +3 |

端口的完整周期是 4 帧（地形比两只怪早改一帧），真机探针帧每 2 帧取一次，取到的正是
周期里的那两相：`h006/h008/h010/h012` 与端口 `f4/f8` 同相（**都 0 px**），
`h007/h009/h011/h013` 与端口 `f6` 同相（也**都 0 px**）。拿一对**不相配**的
（`h006` ↔ 端口帧 2）比是 **3055 px**，跨相位的（`h007` ↔ `f5`）也有 **2019 px** ——
说明这些 0 px 不是"画面本来就一样"。

`force_move_power` 钉的桶与真机那一跑抽到的（magnitude 5）相同。**没注册**的部分只是
"某一跑的 state 抖动让固定 offset 不可靠"，机制本身两边一致。

## 5. 跑过的检查

| 检查 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1364 passed / 0 failed / 10 ignored**（新增三条：`magnitude_carries_its_power_and_prints_the_strength_line`、`is_power_over99_is_a_one_frame_query`、`magnitude_shakes_by_the_dynamic_power`） |
| `cargo test -p firered-data --lib` | **313 passed / 0 failed** |
| `cargo build -p firered-app --release` | 通过 |
| `python3 scripts/move_animation_differential.py --selftest` | **ALL PASS**：LAYER1 `356 moves, frames + SFX identical`、LAYER2 反汇编抽样 30 招、LAYER3 347 个 song id 全定义（`move_anim.log`） |
| `python3 scripts/blocking_dependencies.py` | 通过（报表，非闸门） |
| oracle `bedroom,battle_move_anim_earthquake,battle_move_anim_fissure`（父亲点名） | 三个都 **0 px / pass** |
| oracle 全 58 场景（严格模式，电池里那一跑） | exit 0，**58 个全 pass**（其中 52 个 0 px，其余是既有动画余量）；日志 `oracle_58scenes.log`、报表 `oracle_58scenes_report.json`——两份与 M891 那一跑**逐字节只差路径那一行**，说明本切片没动到任何既有场景 |
| `python3 scripts/content_regression.py` | **37/37**，exit 0（含 `bedroom_pc`；电池 `content` 阶段 PASS 48 s） |
| `python3 scripts/playthrough_frlg.py` | **13/13，841.1 s，exit 0**（467 场战斗、6 次白屏；与 M891 的 840.4 s / 467 / 6 同形；`playthrough.log`） |
| `bash scripts/battery.sh --out /tmp/m892/battery`（全量） | **20 个闸门阶段全 PASS + 1 报表，31 分 34 秒，exit 0**（oracle 465 s 全 58 场景、playthrough 842 s 13/13；`battery.log`） |

## 6. 还欠的 / 不确定

1. **另外七个 `gDynamicBasePower` 写者没抬到同一条缝**（FLAIL/REVERSAL、ROLLOUT/ICE_BALL、
   FURY_CUTTER、RETURN/FRUSTRATION、PRESENT、ERUPTION/WATER_SPOUT、LOW_KICK）：它们的伤害
   照旧对（各自的伤害分支自己算），但**动画那一侧还是拿招式表的威力**——`AnimTask_ShakeTargetBasedOnMovePowerOrDmg`
   那几个摇晃（FLAIL/REVERSAL/ROLLOUT/ENDEAVOR/RAGE/RAPID_SPIN/PURSUIT/ICE_BALL/SPIT_UP）
   在端口会用到错的威力。接法与 MAGNITUDE 一样（把威力提到 `strike_inner` 的
   `dyn_power`），只是各自的计算要先从伤害分支里搬出来。
2. **MAGNITUDE 的 oracle 场景没注册**（§4）：需要先让 `[setup]` 造出来的
   `battle_oaks_lab_rival.ss1` 逐跑一致，或者给 ROM 驱动器加一个"等到动画已激活"的
   状态判据（现在的 `wait`/`shot` 只有帧计数）。
3. **台词的打字阶段**：端口是整句一次出现（M891 §5 同一条），真机按 4 帧/字打；
   本切片只保证了"打完的那一帧"两边一致。这也是"攻击词 → 台词"那段间隔
   端口比真机短的原因（短掉的是攻击词自己那十几个字的打字时间），§4 里那个
   ~18 帧的窗口是**真机**那一侧的宽度。
4. `force_move_power` 是**给驱动器用的固定装置**（不模拟原作的任何东西）：它只在
   "下一个带动态威力的招式"上消费一次；0 表示不钉。

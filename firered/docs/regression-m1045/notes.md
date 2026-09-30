# M1045 —— 战斗两处端口 bug：换人时的"我方 HP 读成 0"与 DREAM EATER 的失败路径（动画闸门）

日期：2026-10-01。仓库 HEAD `876332aa`（M1044 已提交，工作树干净；本片只改
`crates/firered-app/src/battle.rs` 与两支单测，**没动驱动**）。作业单：M1044 §4-0c / §4-1
在驱动侧绕开的两处**根因**。

**一句话**：Bug A 的写入者是 **FUTURE_SIGHT 的延迟命中**（`plan_turn` 里那条"计时到点就
`target.hp -= 100`"的代码），它落在两条 strike 的伤害块**之外**，因此**没有 `tryfaintmon`**——
被打成 0 血的那只**留在场上**（`b.player.hp == 0` 而 `max`/队伍行照旧），要等到下一次真正
命中才补印一句"fainted!"；Bug B 是 `DREAM_EATER` 的"目标醒着"分支在端口里**多发了一个
`Step::Attack`**（原作这条支路根本不跑 `attackanimation`），而 `Step::Attack` 就是那条
"动画闸门"（`StrikeBeat::Anim`）——M1044 抓到的挂死正是它。两处都按原作的脚本改了。

**状态**：`cargo test -p firered-app --lib` **1513 / 0 / 11 ignored**（基线 1511 + 本片 2 支）、
`-p firered-data --lib` **321**、内容回归 **37/37**、m21 单腿 **PASS**、并行 **21/21**（见 §5）。

---

## 1. Bug A：战斗里的"我方 HP"被对手的 FUTURE_SIGHT 打成 0（M1044 §4-0c）

### 1.1 逐帧现场（改前）

现场不是靠猜的：本片先给端口加了一段**只在 `M1045_WATCH` 环境变量下**写文件的逐帧日志
（`Battle::update` 前后各读一次状态，跑 `playthrough_frlg.py` 的 m21 单腿），拿到
`/tmp/m1045/leg-watch*/…`。SABRINA 那一场（她的第二只 VENOMOTH 换上来的那一帧）：

```
[W] phase=moves   beat=(0, 75) hp=106->106 party0=106->106 pos=8->8  foe=MR_MIME  foehp=76   msg=["What will","CHARIZARD do?"]
  [P] plan-start                 hp=106 move=CUT
  [P] after-enemy-switch         hp=106 switch=false
  [P] after-enemy-item           hp=106
  [P] after-pick-enemy-move      hp=106 foe_move=PSYBEAM
  [P] strike-start               hp=106 by_player=true  mv=CUT        ← 我方 CUT 打死 MR_MIME
  [P] attack-step-pushed         hp=106 damage=108 eff=10 atk_player=true  foe_hp=76
  [P] exp-start                  hp=106 fainted=Some("MR_MIME")
  [P] sendout-chain-start        hp=106 queue=2                      ← VENOMOTH 换上来的那一段
  [P] strike-start               hp=106 by_player=false mv=PSYBEAM
  [P] attack-step-pushed         hp=106 damage=18 eff=10 atk_player=false
  [P] pre-player-faint-check     hp=88  atk_player=false mv=PSYBEAM  ← 挨打之后是对的
  [P] future-tick                hp=88  by_player=false turns=0 dmg=100
  [P] future-struck              hp=0   by_player=false dmg=100       ← **就是这一笔**
  [P] pre-endturn                hp=0
  [P] plan-end                   hp=0   steps=7
[W] phase=resolving beat=(0,139) hp=106->0 party0=106->106 pos=8->0  foe=VENOMOTH foehp=101 msg=["CHARIZARD used","CUT!"]
```

同一趟里**合法**的那次掉血（对照）：

```
  [P] attack-step-pushed  hp=1  damage=27 eff=20 atk_player=false     ← WATER_GUN 真把 1 血打空
  [P] pre-player-faint-check hp=0 atk_player=false mv=WATER_GUN
  [W] phase=resolving … hp=1->0 party0=97->1 …                        ← party0 被同步成 1，随后换人
```

**读法**：`88 → 0` 那一步是**对手上一回合存的 FUTURE_SIGHT**（`by_player=false`，固定
100 伤害）"打出来了"；它把 HP 直接写成 0，**却没有跟一句 `fainted!`/换人**。驱动只读
`battle.hp` ⇒ 剩下的药一瓶不喝（M1044 §4-0c 的账）。**并且**：`b.player.hp == 0` 这个
状态会一直挂到"下一次真命中"，那时端口才（迟来地）印 `CHARIZARD fainted!` 并把后备换上场
—— M1044 记的"直到对手第三只倒下才恢复"就是这个**迟到的 faint**。

（另一趟里同一处也复现过：`plan-end hp=0 steps=7`，以及第一次跑到的 106→0。）

### 1.2 根因（代码位置）

`crates/firered-app/src/battle.rs`，`plan_turn` 末尾的 FUTURE_SIGHT 计时块（改前）：

```rust
// FUTURE_SIGHT timer: strike when it hits zero (fixed 100 dmg).
if let Some((by_player, turns, dmg)) = self.future_shot {
    if turns > 0 {
        let turns = turns - 1;
        if turns == 0 {
            let target = if by_player { &mut self.enemy } else { &mut self.player };
            target.hp = target.hp.saturating_sub(dmg);   // ← 只扣血
            steps.push(Step::ShowText("The future sight struck!".into()));
            self.future_shot = None;
        } ...
```

它**落在两条 strike 的伤害块之外**：`strike_inner` 里"打空血 → `Step::Faint` → 换人/判负"
那一串（`tryfaintmon`）只在 `if !missed && eff_x10 > 0 && damage > 0 { … }` 里面跑。所以
延迟命中把某一边打成 0 血时，**没有任何人做那一步**。

**原作**（`data/battle_scripts_1.s`）：

```
BattleScript_MonTookFutureAttack::
	printstring STRINGID_PKMNTOOKATTACK      @ "The future sight struck!"
	waitmessage B_WAIT_TIME_LONG
	…
BattleScript_DoFutureAttackHit::
	… hitanimation BS_TARGET / waitstate / healthbarupdate / datahpupdate
	tryfaintmon BS_TARGET                     @ ← 端口缺的就是这一句
	checkteamslost BattleScript_FutureAttackEnd
```

顺带量到的一件事（**不在本片修**，见 §6）：原作 `futureSightCounter[gBattlerTarget] = 3`、
每个回合末减一，**第三回合**才落；端口用 `Some((attacker, 2, 100))`＋每个 `plan_turn` 减一，
所以它**提前一回合落**（端口自己的 `future_sight_strikes_late` 单测把这条现状钉住了）。

### 1.3 改法

1. 抽出 `Battle::faint_followup(&mut self, pokedex, enemy_fainted, steps)`
   （`battle.rs`，放在 `enemy_spikes_chain` 旁边）：把 `tryfaintmon` 那一段（`Faint` /
   `FaintNamed` + `enemy_spikes_chain` / `backup_spikes_chain` 的 SPIKES 走一遍 +
   `AutoSwitchBackup` 或 `Step::End(Won/Lost)`）收成一个函数，语义与 strike 内联的那几段一致。
2. FUTURE_SIGHT 计时块命中后接一句：

```rust
let fainted = if by_player { self.enemy.hp == 0 } else { self.player.hp == 0 };
if fainted { self.faint_followup(pokedex, by_player, &mut steps); }
```

   其余不动（strike 里原有的内联块保持原样，本片不重构它们，避免动到别的门的语义）。

### 1.4 单测

`the_delayed_future_sight_faints_the_mon_it_drops`（`battle.rs`，`mod tests`）：
两支各跑一次 —— 对手的 FUTURE_SIGHT 落到我方（`player.hp = 80`，100 伤害打空）⇒ 断言
`player.hp == 0` ∧ 有 `Step::Faint { enemy_fainted: false }` ∧ 有 `AutoSwitchBackup`；
我方的 FUTURE_SIGHT 落到对手（`enemy.hp = 60`）⇒ 断言有 `Faint { enemy_fainted: true }`
∧ 有 "… sent out PIDGEY!"（队列里下一只真的上场了），并且 `enemy.species == "PIDGEY"`。
两支都在 `0..40` 个种子内找"这一招命中"的那一次（90% 命中）。

---

## 2. Bug B：DREAM_EATER 打醒着的目标 → 挂死（M1044 §4-1）

### 2.1 现场与"改前量到的东西"

M1044 记的现场：CHANNELER AMANDA 的 HAUNTER 对我方的 RATICATE（NORMAL、只剩 STRUGGLE）
用 DREAM EATER，目标醒着 ⇒ 端口走 `plan_turn` 的失败分支 ⇒ 战斗停在 `phase: resolving`，
`beat.t` 13→269 再从头涨、8000 次按 A 不推进（证据原在 `/tmp/m1044/`，本片跑前已被清理）。

**本片先量到的是"这一族的结构"**（逐帧日志 + 单测，见 §2.3）：失败分支先把这一拍的脚本列出来：

```
[0] Attack DREAM_EATER dmg=0 by_player=false      ← 打开 strike 链（StrikeBeat::Anim）
[1] ShowText "It wasn't affected!"
[2] Attack STRUGGLE dmg=0 by_player=true
```

`Step::Attack` 就是那道"动画闸门"：它的处理会 `start_move_anim`（或 `pending_anim` 等
打印完成），此后**整拍的时间轴交给动画自己的门**（`StrikeBeat::Anim` 等动画结束、
`Bar` 等血条、`Printed` 等 resultmessage）。M1044 诊断的 `StrikeBeat::Anim` 持有条件正是
这一支。**原作的这条支路根本不跑动画**：

```
BattleScript_EffectDreamEater::
	attackcanceler
	jumpifstatus2 BS_TARGET, STATUS2_SUBSTITUTE, BattleScript_DreamEaterNoEffect
	jumpifstatus BS_TARGET, STATUS1_SLEEP, BattleScript_DreamEaterWorked
BattleScript_DreamEaterNoEffect::
	attackstring
	ppreduce
	waitmessage B_WAIT_TIME_LONG
	goto BattleScript_WasntAffected            @ pause / printstring / waitmessage / MoveEnd
```

—— 只有**两句话 + 节拍**，没有 `attackanimation` / `hitanimation` / `healthbarupdate`。

**诚实一句**（留给下一片）：本片在端口侧**没能把那次挂死逐帧复现**——用
HAUNTER（只带 DREAM_EATER）对上 RATICATE（只剩 STRUGGLE、各种血量/后备组合、对手先手/
后手、甚至把 `player.hp` 手动置 0 模拟 Bug A 的污染）跑了 60+ 组，**每一次都在 ~560 帧内
回到动作菜单**。M1044 的那次挂死要的环境本片没有复现出来（它的时序证据已经随 `/tmp/m1044`
消失）。所以 §2.2 的改法是**按原作把这道门拆掉**（而不是"修好那道门"）：只要这条支路不再
创建动画，`StrikeBeat::Anim` 就没有可持有的对象，M1044 描述的那个形态**在结构上不再可能**。

### 2.2 改法（`battle.rs`，`strike_inner` 的 `EFFECT_DREAM_EATER` 失败支路）

```rust
if !sleeping || subbed {
    let name = if attacker_is_player { b.player.display_name().to_string() } else { b.foe_name() };
    steps.push(Step::ShowTextPage(format!("{name} used"), format!("{}!", move_label(&mv_name))));
    steps.push(Step::ShowText("It wasn't affected!".into()));
    return;
}
```

即：**把 `Step::Attack` 换成两行 `ShowText`**（"Wild HAUNTER used / DREAM EATER!" 与
"It wasn't affected!"），节拍照常（每步 `typed_cost() + B_WAIT_TIME_LONG`），回合照常推进。
PP 的账没变（这条支路在端口里本来就在 `ppreduce` 之前 return，见 §6.2）。

### 2.3 单测

`a_failed_dream_eater_prints_and_ends_its_beat`（`battle.rs`，`mod tests`）：搭好那一拍
（HAUNTER 只带 DREAM_EATER vs RATICATE 只剩 STRUGGLE），`plan_turn` 之后断言

* 脚本里有 `["Wild HAUNTER used", "DREAM EATER!"]` 与 `["It wasn't affected!"]`；
* 脚本里**没有** `Step::Attack { move_name: "DREAM_EATER", … }`（也就没有动画门）；
* 逐帧（每帧按一次 A，最多 1200 帧）**回到 `BattlePhase::Menu`**，即"这一拍结束、回合推进"。

---

## 3. 同族清单："失败就没动画 / 动画闸门没人放"的分支（量出来，**不要求全修**）

`strike_inner` 里"先推 `Step::Attack`、紧跟一句失败台词"的分支共 **15 处**
（机械扫描：`Step::Attack {` 后 7 行内出现 `But it failed!` / `It wasn't affected` /
`It won't have any effect` / `can't use` / `It failed` 之类）。**注意**：这些**不等于**都该改
——原作里"先 `attackanimation` 再判失败"的招（例如 SPITE / PAIN_SPLIT 这类**命中后**才
副效果失败的）本来就该有动画；真正对不上原作的是"**动画之前就失败**"的那一族（M1015 §3.6
的 `RECOVER`/`REST`/`SOFTBOILED`/`SWALLOW` 那种满血就用）。

| # | 行（改后） | 分支 | 台词 | 原作该有动画？ |
|---|---|---:|---|---|
| 1 | 9808 | SNORE（醒着时用） | But it failed! | 无（原作 `BattleScript_Snore` 走失败） |
| 2 | ~9975 | METRONOME/SLEEP_TALK 的池子空 | But it failed! | 无 |
| 3 | ~10128 | TAUNT 下的非伤害招 | can't use… | 无 |
| 4 | ~10300 | CURSE 的"非幽灵"半（`But it failed!`） | But it failed! | 有（该半走的是普通 `attackanimation`） |
| 5/6 | ~10585 / ~10593 | MIRROR_MOVE 无可复制 | But it failed! | 无 |
| 7 | ~10675 | ASSIST 类（见该处注释） | But it failed! | 无 |
| 8 | ~10787 | SLEEP_TALK（醒着用） | But it failed! | 无 |
| 9 | ~10818 | SLEEP_TALK 抽到不可用槽 | But it failed! | 无 |
| 10 | ~10858 | FAKE_OUT（不是第一回合） | But it failed! | 无 |
| 11 | ~10974 | TELEPORT（训练家战） | But it failed! | 无 |
| 12 | ~11095 | **SWALLOW**（满血 / 没蓄力）—— M1015 §3.6 那一族 | But it failed! | **无**（原作 `It won't have any effect` 分支不跑 `attackanimation`） |
| 13 | ~11288 | SPITE（PP 已空或没有"最后一个招"可削） | But it failed! | 有（命中后判定） |
| 14 | ~11375 | PAIN_SPLIT（两边同血） | But it failed! | 有（命中后判定） |
| 15 | ~12299 | 反弹（snatch/magic coat 通道）的兜底 | It failed… | 有（`rebound` 通道自带动画） |

**本片改的**只有 `EFFECT_DREAM_EATER` 的失败支路（在 10300 之前，`It wasn't affected!`）。
**下一片如果只挑一个**：第 12 行（SWALLOW/RECOVER/REST/SOFTBOILED 这一整族"满血回复"）
最值得跟——它是 M1015 §3.6 当年就因为"没动画"被记过的那一族，端口现在仍是"先推
`Step::Attack` 再印台词"。

---

## 4. 坑

1. **"对手侧的动作不该动 `b.player.hp`"这个直觉是错的**（至少在这一场里）：本片逐帧量到
   的写入者 `future-struck` 确实是**对手侧**的招，但那一笔**本身是合法的**（对手的
   FUTURE_SIGHT 就该打我方 100）——坏的是它**后面缺 `tryfaintmon`**。作业单里那句括注
   是假设，量到的机制比它更具体：**"HP 写到 0 之后没有人宣布它倒下"**。
2. **`plan_turn` 里的两处"血量写入"都在 strike 之外**：FUTURE_SIGHT 计时块、（以及
   `endturn_tables` 的残余伤害）。strike 的伤害块自带 `hp_show`/`hp_anim` 的显示账，
   而这两处没有——凡是往这两处加写入，都要一起想"0 血之后谁负责"。
3. **`Step` 没有 `Debug`**：写断言/探针时不能用 `{steps:?}`（`cargo test` 直接编不过）。
   探针里请打行号/字段，或写个 `fn step_label(&Step) -> String`（本片用过一个，已随探针删掉）。
4. **驱动侧的那条兜底可以留着**（M1044 §3.3 第 1 条：战斗字段 0 而 `max` 是队长时改读队伍行）：
   根因已修（本片单测钉住），那条兜底**幂等**（读到的就是同一个值），删不删都行；本片没删。
   M1044 §4-0c "端口把战斗里的我方 HP 读成 0" 这一条**在本片结清**。
5. **逐帧证据的落盘**：挂 `M1045_WATCH` 的探针是**临时**代码，验证完已经**全部删除**
   （`battle.rs` 只留两处真改动 + 两支单测；`game.rs` `git diff` 为空）。§1.1 的逐帧账来自
   那些被删掉的探针（原始文件 `/tmp/m1045/frames*.log`：`frames4.log`/`frames5.log` 是
   定位探针那两趟，`frames.log` 是只带前后状态的头一趟）。

---

## 5. 门控（本片跑到的）

| 门 | 结果 | 证据 |
|---|---|---|
| `cargo test -p firered-app --lib` | **1513 passed / 0 failed / 11 ignored**（48.1 s，最终树再跑；基线 1511 + 本片 2 支） | `/tmp/m1045/evidence/unit-app-final.log`（首跑 `unit-app.log`） |
| `cargo test -p firered-data --lib` | **321 passed / 0 failed** | `/tmp/m1045/evidence/unit-data.log` |
| 内容回归 | **37/37 pass**、exit 0 | `/tmp/m1045/evidence/content.log` |
| m21 单腿（`--from m20_silph_co --until m21_marsh_badge`） | **PASS**（85.1 s、8 战 / 1 白屏，落点 `SaffronCity (46,14)`、包里 `TM04x1`） | `/tmp/m1045/leg-final.log`、`evidence/leg-final.log` |
| `playthrough_parallel.py --jobs 8 --budget 240 --plan auto` | **21/21、exit 0**（8 段全绿；`seg08_m21_marsh_badge`（`m19a_out → m21`，含 SABRINA）**211.9 s PASS** —— 正是 M1044 第一趟并行红掉的那一段；整场墙钟 321.7 s、battles 506 / whiteouts 12（只报不断言）） | `/tmp/m1045/parallel.log`、`evidence/parallel.log`、`evidence/parallel-segments.json` |
| **完整电池（21 阶段，父代理复核跑）** | **全部阶段 PASS、30 分 40 秒**；`oracle` 887 s（**全 79 场景严格**，唯一非零仍是 `battle_transition_trainer` 2 px）、`playthrough` **326 s / 21/21**（battles 506 / whiteouts 12，只报）、`move_anim` 四层 PASS | 证据 `/tmp/m1045/battery/`，日志 `/tmp/m1045/battery-run.log` |

（跑门控时的树：`crates/firered-app/src/battle.rs` 两处改动 + 两支单测；
`crates/firered-app/src/game.rs` 与 `crates/firered-data/` 一字未动。）

**SABRINA 那一场的复现证据**（本片量 Bug A 用的逐帧日志；探针是临时代码，验证后已删）：

| 路径 | 内容 |
|---|---|
| `/tmp/m1045/evidence/frames-before-bugA-full.txt` | 只记每帧前后状态的整趟（`[W]` 行），Bug A 的 5 段 `hp=0` 区间都在里面 |
| `/tmp/m1045/evidence/frames-before-bugA-probes-damage.txt` | 加了伤害落点探针那趟（`attack-step-pushed` / `pre-player-faint-check`：`hp=88` 是对的） |
| `/tmp/m1045/evidence/frames-before-bugA-probes-futuresight.txt` | 加了 FUTURE_SIGHT 探针那趟：`future-tick turns=0 dmg=100` → `future-struck hp=0` → `plan-end hp=0` |
| `/tmp/m1045/evidence/repro-b*.txt`、`sweep1.txt` | Bug B 的复现尝试（HAUNTER×RATICATE 的各种组合：都没挂，见 §2.1 末） |

---

## 6. 遗留（本片**没**做，留给下一片）

1. **FUTURE_SIGHT 的落点早一回合**：原作 `futureSightCounter = 3`、三回合后落；端口
   `Some((attacker, 2, 100))` 每 `plan_turn` 减一 ⇒ 落点早一回合，而且伤害是**固定 100**
   （原作存的是出招时算好的伤害）。端口自己的 `future_sight_strikes_late` 单测把现状钉着，
   本片不动它（改它会动到"每回合 RNG 的消耗"⇒ 所有腿都要重验）。
2. **早期 return 的招不花 PP**：端口把 `ppreduce` 放在 `strike_inner` 的中段，`SPLASH`/
   `DREAM_EATER` 这类"效果分支 early-return"的招**不花 PP**（原作 `ppreduce` 在每个
   move script 的头上）。这是**改前就有**的行为（本片只是把它记下来），改它要一支支对
   PP 的账，单开一片。
3. **`best_move` 的打分没有物/特分类**（M1044 §3.3 尾巴提过的那条）仍未动。
4. **M1044 §4-1 的挂死没有逐帧复现**（§2.1 末）：本片是从结构上拆掉那道门；如果下一片
   还想抓它，需要 M1044 当时的 `protocol.jsonl`/`leg2-battle-stall.txt`（已随 `/tmp/m1044`
   消失）或一个能"让队长在 AMANDA 那场倒下"的脚本化走法。

# M1014 —— 战斗回合的三处未对齐：大木教程页、打字机、拍长

日期：2026-09-29。任务书点名的三处（都出自 `docs/regression-m1009/notes.md` 的 §1/§2/§5，
M1009 量到但没做）：

1. **首战缺多页大木教程**（`battle_message.c:507` 一带的 `BATTLE_TYPE_FIRST_BATTLE`）；
2. **回合消息仍整行显示**（M1009 §2.1 第 2 类）；
3. **普通步骤仍有固定 `t > 60` 等待**（M1009 §5.4，`battle.rs:5109`）。

本片把三处**各自重新量了一遍**（ROM 侧逐帧 shot + 端口侧逐帧 capture，探针在
`/tmp/m1014/probe/`），结论是：三处**都是真缺口**，各自的量法与改动如下 —— 三处都
落进了 `crates/firered-app/src/battle.rs`，另外新增了一张逐帧窗口场景
（`battle_oak_page`，40 帧逐帧 **0 px**，已挂 `SEQUENCE_EXACT_SCENES`）。

一句话的账：

* **教程页**：原作在**敌箱血条落位**那一拍上插 `gText_InflictingDamageIsKey`
  （`CompleteOnHealthbarDone`，src/battle_controller_opponent.c:298-311 →
  `PrintOakText_InflictingDamageIsKey`，src/battle_controller_oak_old_man.c:719），
  端口整段没有 ⇒ 按原作的同一台状态机实现（暗场 4 步 → 换窗 → 打字机 → 等按键 →
  往回提亮），**新场景 40 帧逐帧 0 px**；
* **打字机**：原作每一行都走打印机（第一个字与窗框**同一帧**，之后每字 `per_char`
  帧、换行多 `per_char - 1` 帧），端口原来 `typed_frames` 从不重置 ⇒ **整行上屏**；
  改成每行都从落上来那一帧起打，且**招式动画等这一行打完才建**（原作
  `attackstring` 的 printer 占着这一侧控制器），两侧逐字表同拍（§1.2）；
* **拍长**：`t > 60` 是**端口的固定等待**，原作的每一拍是脚本自己的
  `waitmessage B_WAIT_TIME_LONG`（64 帧，`Cmd_waitmessage` 从打印机结束那一帧起
  数），按键是 `canABSpeedUpPrint`（只把打字结束掉，不推进脚本，src/text.c:645-655）
  ⇒ 端口改成"这一行打完 + 64 帧"，strike 链的动画/血条落位后接同一笔 64（§1.3）。

顺带量实并收掉一处**不在任务书里、但挡住教程页逐帧对齐**的账：`hp_show` 的释放时机
（一侧的血量变化属于**同一回合里后面那一拍**时，端口在**第一段**动画结束就把它放了，
血条框因此早跳 —— §1.4）。

**四道门**（§4）：app **1476 passed / 0 failed / 10 ignored**、data **320**、oracle
**78 场景全绿**（新场景 `battle_oak_page` 40 帧逐帧 0 px；非零的只有
`battle_transition_trainer` 那 2 px 老账）、内容 **37/37**、playthrough
**13/13（431 战 / 16 白屏，与 M1010 同数）**。

## 1. 三处的实测

### 1.0 探针与口径

* **ROM 侧**：headless mGBA（`tools/mgba/headless.c`，Lua 驱动），
  `battle_oaks_lab_rival.ss1`（研究所对手战，剧情第一场 = `BATTLE_TYPE_FIRST_BATTLE`）
  按 `battle_turn` 同一条驱动（39 个 A 拍 → 行动菜单 → A 开招式表 → `hold A 4`
  选 SCRATCH）逐帧 `shot`。
* **端口侧**：`--debug-server` 的 `Game` 驱动，同一场战斗逐帧 `capture_frame` +
  逐帧状态（`state.tsv`：phase / msg / anim / beat / oak_page / hp）。
* **读字**：消息框里 `ink = 非背景色`，字形模板取端口自己的
  `assets/font/latin_normal.bin`（M1009 的 `ocr2.py` 同一份），笔位是端口的
  `(10,122)/(10,138)`；逐帧找"已经上屏的最长前缀"，**残差 0 = 这一帧与"前 k 个字"
  逐像素相同**（`/tmp/m1014/probe/typer.py`）。同一把尺也用来读大木窗口（笔位
  `(16,121)`、行距 **15**，见 §1.2）。
* **比对**：与 oracle 同一条口径（5 bit/通道量化后**严格不等**）。

### 1.1 教程页：原作插在哪、长什么样

`BATTLE_TYPE_FIRST_BATTLE` 把两侧控制器换掉（src/battle_controllers.c:96-104：玩家侧
`SetControllerToOakOrOldMan`、对手侧照旧 `SetControllerToOpponent`），于是**四个钩子**
各插一页（`PrintOakTextWithMainBgDarkened`，src/battle_controller_oak_old_man.c:745-790；
字串在 src/battle_message.c:507-518，`FIRST_BATTLE_MSG_FLAG_*` 位在
include/battle_controllers.h:287-293）：

| 页 | 触发点 | 源码 | 这一场会不会出现 |
|---|---|---|---|
| `gText_InflictingDamageIsKey` | **敌箱血条落位**（`hpValue == -1`） | battle_controller_opponent.c:298-311（`FIRST_BATTLE_MSG_FLAG_INFLICT_DMG`） | **会**（SCRATCH 打中就有） |
| `gText_LoweringStats` | 玩家侧控制器打出 `STRINGID_DEFENDERSSTATFELL` | battle_controller_oak_old_man.c:1766-1775（`….STAT_CHG`） | 选 GROWL 时会（`\p` 单页） |
| `gText_KeepAnEyeOnHP` | 从包里用伤药 | battle_controller_oak_old_man.c:386-396（`….HP_RESTORE`） | 用伤药时会（**两页**，`\p` 分页） |
| 宝可梦栏那族 | 第一次打开宝可梦栏 | src/party_menu.c:5828-5845（`….PARTY_MENU`） | 开栏时会（`FirstBattleEnterParty_*`，四页） |

另外三页挂在**胜负/逃跑**那条链上（`STRINGID_PLAYERGOTMONEY` / `STRINGID_TRAINER1WINTEXT`
/ `STRINGID_DONTLEAVEBIRCH`，battle_controller_oak_old_man.c:1776-1783 与
battle_controller_opponent.c:1319-1327）。本片的这一场回合只走到第一页（SCRATCH 打中
→ 敌箱血条落位），所以**逐帧场景只钉第一页**；其余各页在 §5 里。

**页面自己的时间线**（逐帧量自 `/tmp/m1014/analysis/rom_oak_typing.txt` 与
`/tmp/m1009/rom/moves_scan`；**t = 0 = 敌箱血条最后一次可见变化那一帧**（f189）——
真机的钩子挂在血条任务收尾那一刻，比最后一格画面晚一两帧，所以 t 的绝对值有 ±2
的不确定；端口用的是**自己**的血条落位那一帧，逐帧门控锚在这一页**自己的第一张画**
上（§3.1），不受这点不确定影响）：

| t | 这一帧发生什么 | 量到的证据 |
|---|---|---|
| 0 | 敌箱血条落位（`MoveBattleBar` 归位），钩子挂上 `PrintOakText_InflictingDamageIsKey` | `/tmp/m1009/analysis` 的血条右端停在 x89（19→15，§1.4） |
| +10 | 暗场第一步（keep 7/8）：`BeginNormalPaletteFade(0xFFFFFF7E, 4, 0, 8, RGB_BLACK)` 的 5 位量化面 | 玩区像素 (255,255,222) → (222,222,189)；5 位域 31 → 27 = `31*7/8` 截断 |
| +16 | 第二步（keep 6） | (189,189,165)：31*6/8 = 23 → 189 |
| +22 | 第三步（keep 5） | (156,156,132)：31*5/8 = 19 → 156 |
| +28 | 第四步（keep 4 = 这一页的最终值） | (123,123,107)：31*4/8 = 15 → 123 |
| +35 | **换窗**：场地窗立起来（`BtlCtrl_DrawVoiceoverMessageFrame`）+ 第一个字 "O" | 窗行 112..160 整片变（11177 px）；typer 读出 1 个字 |
| +35 … +266 | 打字机：33 字 + 换行（多 3 帧）+ 25 字，**每字 4 帧** | 逐字帧见 `/tmp/m1014/analysis/rom_oak_typing.txt`（d=0 全表） |
| +266 … | 打完等按键（`\p` 的 `TextPrinterWaitWithDownArrow`），红箭头 9 帧一相 | 最后一字 f455、箭头 f460 起（行 138/139/140 循环） |
| 按下那一帧 | `\p` 把窗里的字清掉（`EXT_CTRL_CODE_PAUSE_UNTIL_PRESS`），窗框还在 | 按键后第一帧的窗里 0 个字（`oakcmp` 的 d=0 读数） |
| 按下 +11 … +29 | 往回提亮：`BeginNormalPaletteFade(0xFFFFFF7E, 4, 8, 0, RGB_BLACK)`，同样 4 步 6 帧（keep 5/6/7/8） | `/tmp/m1009/rom/moves_scan2` f007/f013/f019/f025（每次 18977 px 的整片变化） |
| 按下 +35 | 这一页交还（`BtlCtrl_RemoveVoiceoverMessageFrame` + `OpponentBufferExecCompleted`） | 之后 22 帧（脚本自己的命令）里下一条消息 f053 上来 |

端口这一版按**同一串常数**实现（`OAK_PAGE_DARK_START = 10`、`OAK_PAGE_DARK_STEP = 6`、
`OAK_PAGE_DARK_STEPS = 4`、`OAK_PAGE_SWAP = 35`、`OAK_PAGE_UNDARK_START = 11`、
`OAK_PAGE_END = 35`），页面只上一次（原作的 `FIRST_BATTLE_MSG_FLAG_*`），触发点是端口
自己的"敌箱血条落位"（`StrikeBeat::Bar` 落位那一拍 + `strike_bar_enemy == Some(true)`）。

### 1.2 打字机：两侧的逐字表（不依赖 RNG 的那条消息）

拿 `CHARMANDER used` / `SCRATCH!` 逐帧读（`/tmp/m1014/analysis/rom_typing.txt`、
`port_typing.txt`；探针 `typer.py`，残差 d=0 表示逐像素吻合）：

| 事件 | ROM（帧号 = 选招那一拍起算） | 端口（帧号 = 驱动那一拍起算） | 差 |
|---|---|---|---|
| 窗框 + 第 1 个字 | f007 | i0 | 锚差 1 帧（＝两侧驱动对"选招那一拍"的记法差） |
| 第 2 … 第 9 个字 | f011 / f015 / … / f039（每 4 帧） | i3 / i7 / … / i31（每 4 帧） | 同 |
| 第 10 个字（m-space 那一拍） | f043 | i35 | 同 |
| 换行 | +7 帧一拍（第 9 个 → 第 12 个） | 同 | 同（`per_char - 1` = 3 的额外账） |
| 第 23 个字（"!"，两行 23 字） | f098 | i90 | 同 |
| 整行打完 | 91 帧（f007 → f098） | 90 帧 | 同 |

也就是说：**每字 4 帧（MID 的 `sTextSpeedFrameDelays`）、换行多 3 帧、第一个字与窗框
同帧** —— 端口原来整行上屏（`typed_frames` 在回合里从不重置），这一版把每一行都交给
`typed_frames = per_char` 的打印机（第一个字落在落上来那一帧）。

**顺带改掉的一处顺序账**：原作 `attackstring`（打印）占着这一侧控制器
（`OpponentHandlePrintString` 结尾挂 `CompleteOnInactiveTextPrinter`，
src/battle_controller_opponent.c:1329-1345），`attackanimation` 是**这一行打完**才跑
（量到的：ROM 第一个字 f007、最后一个字 f098、动画第一张有内容的画面 f115 —— 中间
17 帧是脚本自己的命令；端口的动画现在跟着 `message_typed()` 建，`StrikeBeat::Anim`）。
这条不改的话，`battle_move_anim*` / `battle_turn` 那些"动画第 N 帧"的窗口会在**打字的
中途**取帧，消息框里的字与真机那一帧对不上。

### 1.3 拍长：那 60 帧是谁的账

**定位**：`battle.rs` 里 `BattlePhase::Resolving` 的推进条件原来是
`pass_beat || A || B || t > 60` —— 是**端口代码里的固定帧数**（不是驱动/harness 的
等待）：一拍的余量恒等于 60 帧，且**一次按键就能把整拍切掉**。

**原作的同一拍**：`Cmd_waitmessage`（src/battle_script_commands.c:2041-2058）
数的是 `B_WAIT_TIME_LONG`（64，include/constants/battle.h:308）**帧**，从**这一步的
打印机结束**那一刻起算（命令的 `gBattleControllerExecFlags == 0` 门），
**按键不推进它**：按键走的是 text.c 的 `canABSpeedUpPrint`（src/text.c:645-655），
只把打印机的 `delayCounter` 归零 —— 把**打字**提前结束，脚本自己的 64 帧照数。
`gPauseCounterBattle` 全游戏只有两处写（battle_main.c:2274 的开战清零、
battle_script_commands.c:2052/3767 的自增），没有任何按键早退。

**端口改后的一拍**（`step_beat`）：

| 情形 | 拍长 | 依据 |
|---|---|---|
| 这一步有一行字，没人按键 | `typed_cost() + 64`（打字 + `waitmessage`） | 上面两条 |
| 这一步有一行字，打印中按键 | 按键那一帧 + 64（打字被打断，64 从那帧起算） | `canABSpeedUpPrint` |
| strike 链跑完（血条落位） | 有 `resultmessage`：那行的 `typed_cost() + 64`；没有：**64** | `BattleScript_HitFromAtkString` 的 `critmessage`/`waitmessage 64`/`resultmessage`/`waitmessage 64`（data/battle_scripts_1.s:253-272） |
| 没有字的一步 | 64 | 同上 |

**这一笔 64 有直接量到**（不在教程页那一段里，在它后面）：M1009 的
`/tmp/m1009/rom/moves_scan2` 那一拍是敌方的 TAIL WHIP —— 招式动画 + 受击抖动在
f315 收完、**13 帧后**（f328）下一条消息（"CHARMANDER's DEFENSE / fell!"）整条
落上来（`/tmp/m1014/analysis/rom_statbeat.txt` 的 diffscan：f328 796 px 的换窗 +
第 1 个字，之后每 4 帧一个字），那 13 帧就是脚本自己的 `statbuffchange` /
`playstatchangeanimation` 那几条命令；这条消息 20+5 个字打完在 f427，**再 64 帧**
（f491）才是 `moveend` 之后的命令、f511 回到行动菜单 —— 即"一行打完 + 64"。

（M1009 量到的"每一拍 60 帧"在端口 192 帧的整条回合里就是它；改后同一场、同一招的
回合是 **336 帧**（逐帧状态 `/tmp/m1014/port/scan3/state.tsv`：打字 0..89、动画
90..114、血条 115..124、教程页 125 起），页面上限不再是"每拍 60"。）

### 1.4 顺带：血条框的"早跳"（挡住教程页逐帧对齐的那笔）

教程页逐帧比对的**第一版差 67 px**（`/tmp/m1014/analysis/oak_page_table.txt` 的
`page1`），差在**玩家血条框**（HP 数字 + 血条长度，bbox `(191,91,222,104)`）：端口的
框在**我方那一拍的动画结束**就跳到了被扣过的血量，原作那一帧还停在满血。

原因不在教程页，在 `hp_show` 的释放：端口原来在**每一段**动画结束时把两侧的持有值
一起放掉（`for enemy in [victim, !victim]` 全 `take`），而这一回合里玩家侧的血量变化
是**敌方那一拍**（后面那一拍）造成的 —— 于是玩家框在我方动画结束就跳了 ✗。
逐帧量（`/tmp/m1014/port/scan1` vs `scan3`）：端口自己的玩家血条从满格掉到 40 px 是在
**i=24**（我方动画刚结束），不是敌方 TACKLE 落地那几帧。

改法：持有值加一个"来源"标记 —— **目标是这一拍的那个**（受害方）永远在这一拍动画
结束时放；**另一侧**只在它持有的值来自**这一拍自己的反伤**时一起放
（M875 的 STRING SHOT 那条路），否则留着给**它自己那一拍**（`hp_hold_recoil`）。
改后教程页的 40 帧 **0 px**（`/tmp/m1014/analysis/oak_page_table.txt` 的 `page2`）。

（这份账**没有**放宽任何窗口或阈值：是端口的行为改对了，像素才归零。）

## 2. 端口改动

### 2.1 `crates/firered-app/src/battle.rs`

* **打印机**：新增 `Battle::show_box()` —— 把一行交给消息框时同时把 `typed_frames`
  起在 `per_char`（第一个字落在这一帧）；`apply_step_text` 末尾比较"这一行是不是换了"，
  换了就 `show_box` + 记这一拍的 `step_beat`（`:5915-5945` 一带）。
* **动画等打字**：`Step::Attack` 的新行先落，再决定动画：这一行已经打完就当场
  `start_move_anim`，否则挂 `pending_anim`，由 `StrikeBeat::Anim` 在
  `message_typed()` 那一帧建（`pending_anim` 字段 + `StrikeBeat::Anim` 分支）。
  `StrikeBeat::Anim` 在等打印时**持有**这一拍（不然链子会越过还没建的动画）。
* **拍长**：字段 `step_beat`（`apply_step_text` 里算、`resolving_beat_done()` 判：
  打字没完 → 按键就 `typed_frames = typed_cost()` 并把 `step_beat` 记成"这一帧 + 64"，
  否则等 `t >= step_beat`）；`StrikeBeat::Bar` 落位那一拍把 `step_beat` 改成
  `resultmessage` 的 `typed_cost() + 64`（没有 resultmessage 就是 64）。
  旧的 `t > 60` 删了。
* **大木教程页**：`OakPage` + `OakPageKind`（两页：`InflictingDamage` / `LoweringStats`）
  + 一串量出来的常数（`OAK_PAGE_*`）；`start_oak_page()`（一页一次，
  `first_battle_voiceover(loss_multistring)` 才认）、`tick_oak_page()`（页面自己的钟：
  等箱子的打印机 → 暗场 4 步 → 换窗 → 打字机 → 等按键 → 往回提亮）、
  `OakPage::keep()/revealed()/typed()`。触发点：`StrikeBeat::Bar` 落位且
  `strike_bar_enemy == Some(true)`（敌箱血条）→ `InflictingDamage`；
  `Step::StatChange` 里"目标是敌方 + 文字含 fell + 最后一击是我方" →
  `LoweringStats`（`last_attack_is_player`）。`BattlePhase::Resolving` 的开头让页面
  独占帧（暗场 + 窗口 + 打字机 + 按键），走完把帧还给原来那一拍。
* **画**：`draw()` 里页面在时用页面的 keep 压暗玩区（行 0..112，BG + OBJ 两半都用页面
  的 keep），窗口换成场地框（`draw_field_message_frame` + 白底），字画在
  `OAK_PAGE_PEN`（16,121）、行距 **15**（`B_WIN_OAK_OLD_MAN` 的 `lineSpacing = 1` +
  `FONT_MALE` 的 14 行高；量到的：第二行在 136，不是 137）；`box_hidden` 让端口自己的
  消息框（字 + 红箭头）在页面期间不画。
* **血条框释放时机**（§1.4）：`hp_hold_recoil` 字段 + `update()` 里动画结束那一段的
  释放条件。
* **调试面**：`battle.beat{t,len}` 与 `battle.oak_page{t,window,revealed,typed}`
  两个只读读数（`debug_beat()` / `debug_oak_page()`），给驱动定位相位用。

### 2.2 `crates/firered-app/src/game.rs`

* `debug_state()` 的 `battle` 里加 `beat` 与 `oak_page` 两个键（读上面两个读数）。
* 单测按新口径改写/新增（§3.3）：`run_battle_to_completion` 与一批"打完这场仗"的
  循环预算 2000/3000 → 8000/12000（**只加超时上限，断言一个字没动** ——
  它们此前靠"按一次 A 就切掉一拍"在几十帧里走完，如今按脚本自己的 64 帧走）。

### 2.3 `crates/firered-app/src/battle.rs`（单测）

* 新增：`the_attack_line_types_before_the_animation`（逐字表 + 动画等打字）、
  `a_step_beat_is_the_printers_own_time_plus_its_wait`（拍长 = 打字 + 64；
  按键只把打字结束掉）、`the_oak_page_runs_the_roms_own_timeline`（页面的整条钟：
  暗场四步 → 换窗 + 第一个字 → 打字机 → 等按键 → 往回提亮）、
  `lowering_the_foes_stats_pages_the_oak_lesson`（第二页的触发：我方 GROWL 的计划里
  有 Attack 步与"… fell!" 的 rider，之后 `gText_LoweringStats` 那一页上来）。
* 改写：`the_result_line_waits_for_the_animation`（动画等打字；`waitmessage` 的 64 帧
  推进脚本，按键不再"切拍"）、`strike_damage_and_jitter_wait_for_the_animation`
  （"这一拍在飞"的判据改成"框被持有"）、`level_up_box_shows_the_roms_own_rows`
  （预算 400 → 2000）、`trainer_ai_picks_better_move`（原版是**平手抽签**：野怪的
  `aiFlags` 为 0，SPLASH 与 TACKLE 都停在原作的常数 100（battle_ai_script_commands.c:
  298-300），抽中谁看随机 —— 改成"免疫的那一招"（地面目标挡电）＋种上 `aiFlags`，
  两个分数才真的不同（90 vs 100）；顺带加了 `debug_set_ai_flags` 这个测试用读数）。

### 2.4 `scripts/visual_oracle.py` / `scripts/battery.sh` / `docs/TEST_REGRESSION.md`

* 新场景 `battle_oak_page`（40 帧，`SCENE_OAK_FRAMES` / `SCENE_OAK_ROM_WAIT = 224` /
  `SCENE_OAK_PAGE_T = 35`）：ROM 驱动 `rom_battle_oak_page_scene_lines` 与
  `battle_turn` 同一条（多 `wait 224`），端口驱动在 `rust_scenes` 里（自己的 server；
  FIGHT → SCRATCH → 一帧一帧走到 `battle.oak_page.t == 35`，起点那条结构性断言要求
  `window == true && revealed == 1`，末尾那条要求第 40 帧上正好 10 个字）；
  挂进 `SCENES` / `SEQUENCE_SCENES` / `SCENE_SEQ_FRAMES` / `SEQUENCE_EXACT_SCENES` /
  `own_run`，文件头的场景索引也加了它。
* 电池与回归文档：`全 77 场景` → **`全 78 场景`**（八张逐帧窗口），app 单测数
  1472 → **1476**。

## 3. 逐帧账与单测

### 3.1 `battle_oak_page`（新场景，40 帧逐帧 0 px）

| i | ROM 帧 | 端口 | 残差 px | 这一帧是什么 |
|---|---|---|---|---|
| 0 | f224 | `oak_page.t = 35` | **0** | 场地窗立起来 + 第一个字 "O" |
| 1..3 | f225..f227 | t=36..38 | **0** | 同（每字 4 帧） |
| 4 | f228 | t=39 | **0** | "A" |
| 8 | f232 | t=43 | **0** | "K" |
| 12 | f236 | t=47 | **0** | ":"（第 5 个字） |
| … | … | … | **0** | 每 4 帧一个字（空格那一拍不可见） |
| 36..39 | f260..f263 | t=71..74 | **0** | 第 10 个字（"I"）与它的三帧 |

（逐帧表全文：`/tmp/m1014/analysis/oak_page_table.txt`；两侧的读字表同拍：1 / 2 / 3 /
5 / 6 / 7 / 8 / 9 / 10，`oakcmp.py` 每行最后一列。）

`--scenes bedroom,battle_turn,battle_oak_page` 单跑（`/tmp/m1014/scene5/report.json`）：
三张全 0 px，`strict_ok: true`。

### 3.2 `battle_turn`（M1009 的窗口，20 帧逐帧 0 px）

同一跑里 `battle_turn` 仍是 20 帧 **0 px**（`worst_frame` 0）。这一场没有被 M1014 动到：
窗口里的 20 帧两侧都带着**整行**（打字早就打完），改的只是端口**到达那里**的路径
（现在它先打字、再动画）。端口这一场从"选招那一拍"到窗口第一帧的长度：打字 95 帧、
动画从第 96 帧起（`/tmp/m1014/port/scan3/state.tsv` 的 i=90 是 `Move_SCRATCH/0`）。

### 3.3 单测（§2.3）与预算

改后 app 单测 **1476 passed / 0 failed / 10 ignored**；其中：

* 因新口径而"变慢"的那些战斗循环只是把**上限**从 2000/3000 提到 8000/12000
  （它们原来按一次 A 就切掉一拍，如今按脚本的 64 帧走），断言原样；
* `trainer_ai_picks_better_move` 的旧断言本来就建立在**抽签**上（见 §2.3），改成
  "分数真的不同"之后是确定性的。

## 4. 门控

（mGBA 的几道**串行**跑；没有跑 `scripts/battery.sh` —— 那是提交前的事。）

| 门控 | 结果 | 证据 |
|---|---|---|
| `cargo test -p firered-app --lib` | **1476 passed / 0 failed / 10 ignored**（50.9 s；基线 1470，本片 +4 个新单测、另有两处是并发会话在 data 侧补的） | `/tmp/m1014/logs/app-tests-final.log` |
| `cargo test -p firered-data --lib` | **320 passed / 0 failed**（1.9 s；基线 319） | `/tmp/m1014/logs/data-tests.log` |
| 视觉 oracle（全 **78** 场景，严格） | **78/78 pass**、`strict_ok: true`、`calibration_ok: true`、`needs_review: []`、**948.9 s**（M1009 的 77 场景是 931.7 s；先导跑 936.0 s）；非零的只有 `battle_transition_trainer` 的 **2 px**（`worst_frame` 73，与 M1007/M1008/M1009 同一处、**没有变差**）；新场景 `battle_oak_page` **0.0 % / 0 px**（40 帧逐帧 0 px 的断言也过）、`battle_turn` 20 帧 0 px、`battle_throw` 161 帧 0 px、`battle_transition` 83 帧 0 px | `/tmp/m1014/oracle2/report.json` |
| 内容回归 | **37/37 pass**（63.6 s，与 M1006–M1013 同一个数） | `/tmp/m1014/content/report.json` |
| playthrough | **pass，13/13**（`reached` 全 13 个里程碑）、`battles: 431`、`whiteouts: 16`、`wall_seconds: 1723.1 s` —— 战数/白屏与 M1010/M1013 的 431 / 16 **一模一样**（本片对**掷点与轨迹**零改动：改的都是帧的节奏），墙钟从 M1009 的 1060 s 涨到 1723 s 是**该涨的**：每一行现在按脚本自己的 64 帧走（M1009 那一跑里"按一次 A 就切掉一拍"），而这一条驱动要打 431 场 | `/tmp/m1014/playthrough/first-clear-report.json` |

本片的三条 mGBA 门（内容 / playthrough / oracle）、两道单测门与这份 notes 里的所有数字都出自
**同一份冻住的二进制**（`target/release/firered-app`，03:58:06，`scripts/.debug-binary-sha`
= `55c1c116a3ff3ec6`；最后一条 `crates/` 改动在 03:57:50 之前）：内容 04:0x、playthrough
04:09–04:42、oracle2 04:44–04:59。**没有**跑 `scripts/battery.sh`（提交前的事）。

**合并电池的结果（M1013 + M1014 同一棵树，提交前那一轮）**：**全部 PASS，54 分 13 秒**
（证据 `/tmp/m1014/battery/`，日志 `/tmp/m1014/battery-run.log`）—— app_tests **1476**
passed / 0 failed / 10 ignored（51s）、data_tests **320**（2s）、web_check、content 37/37
（62s）、oracle **78 场景严格**（885s，非零仍只有 `battle_transition_trainer` 那 2 px）、
playthrough **13/13**（1724s，431 战 / 16 白屏）、field_move 及其余 13 个对照阶段全过。

**旧场景的账**：`battle_turn`（0 px）与 `battle_oak_page`（0 px）之外的 76 张
与 M1013 那一跑一致 —— 本片改的是回合里的节奏（打字/拍长/动画时机/教程页），
不碰任何一场的"某一帧"锚（那些场景的锚都在动画自己的帧号或动作菜单上）。

## 5. 遗留

### 5.1 页面的等待箭头没画

原作那一页打完最后一个字之后会画出等待按键的红三角（量到：最后一字 f455，箭头 f460
起，`sDownArrowYCoords` 的 0/-1/0/+1 四相、9 帧一相，红色 (231,8,8)、9x5）。端口这一
版**没有**画它（端口自己那条消息框的箭头是 (255,0,0) + (41,49,49) 描边，与真机的
(231,8,8) 也不等），所以 `battle_oak_page` 的窗口收在第一个字之后第 40 帧 ——
箭头与"等按键"那一段（以及往回提亮那 4 步）都在窗口之外。要收就是把箭头的**颜色与
相位**一起对齐（`message_waits_for_a` 那条路目前只在端口自己的框上用），然后可以把
窗口往后接。

### 5.2 其余几页没做

只做了 `gText_InflictingDamageIsKey` 与 `gText_LoweringStats`（两页都是 `\p` 单页）。
没做的：`gText_KeepAnEyeOnHP`（**两页**，要打印机的分页）、宝可梦栏那一族
（`FirstBattleEnterParty_*`，四页，在 party menu 的屏幕上）、胜负/逃跑那三页
（`WinEarnsPrizeMoney` / `HowDisappointing` / `OakNoRunningFromATrainer`，都是 `\p`
多页）。`LoweringStats` 的触发条件在端口里是"目标是敌方 + 文字含 fell + 最后一击是
我方"（`last_attack_is_player`）—— 真机的条件是"**我方控制器**打出了
`STRINGID_DEFENDERSSTATFELL`"，两者在"敌方自降能力"的招式上会分叉（§5.4）。

### 5.3 `battle_use_potion` 那一场里的教程页

M868 的伤药场景走的就是第一场战斗：真机在**选完伤药之后**插 `gText_KeepAnEyeOnHP`
（`CompleteWhenChoseItem`），端口的这一场驱动里有 `MOVE_ITEM_VOICEOVER_TAPS = 9` 就是
给真机那几页按键的（见 `rom_use_potion_scene_lines` 的注释）。这一版**没有**动它：
那页是多页字串、且它落在"用道具"那条链上（§5.2），要一起做才不打架。

### 5.4 帧长账里还剩的两笔

* **动画比真机早 13 帧**：真机 `attackstring` 打完（f098）到动画第一张有内容的画面
  （f115）之间还有 13 帧的脚本命令（`ppreduce`/`critcalc`/`damagecalc`/`typecalc`…），
  端口是打完就建动画 ⇒ 端口的动画相位比真机早那十几帧（窗口都锚在动画自己的帧号上，
  所以逐帧场景不受影响；整条回合的帧数会短一点）。
* **敌箱血条的下滑速度**（M1009 §2.1 第 3 类）：端口 4 步、真机 ~53 帧 —— 这一版
  没动（它不在任务书的三处里）。

### 5.5 抽签这条路仍然不能门控

`trainer_ai_picks_better_move` 暴露的那件事值得写下来：**野怪没有 aiFlags**，于是
`BattleAI_ChooseMoveOrAction` 给每一招都留原作的常数 100，选招是**在并列里抽一个**
（battle_ai_script_commands.c:389-408，端口的 `pick_enemy_move` 同一条）。这一场
（研究所对手战）的双方招数与伤害都在两条不同的随机流上（M1009 §1.4），所以凡"这一拍
之后"的像素都不能当门控 —— 本片的新场景因此锚在**这一页自己的第一张画**上。

## 6. 证据清单（都在 `/tmp/m1014/`）

| 路径 | 内容 |
|---|---|
| `probe/typer.py` | 逐帧读"已经上屏的最长前缀"（消息框与场地框两种笔位；残差 0 = 逐像素吻合） |
| `probe/oakcmp.py` | 大木教程页的逐帧对照（像素残差 + 两侧各自的读字表） |
| `probe/diffscan.py` / `dump.py` | 逐帧差分（bbox + 像素数）与一处区域的 ASCII 打印 |
| `probe/port_turn.py` / `port_page.py` | 端口侧两段驱动（一整回合 / 从换窗那一帧起 40 帧） |
| `analysis/rom_typing.txt`、`port_typing.txt` | §1.2 的两侧逐字表 |
| `analysis/rom_oak_typing.txt` | §1.1 的页面打字机逐字表（d=0 全表） |
| `analysis/oak_page_table.txt` | `page1`（改前 67 px，玩家血条框）/ `page2`（改后 0 px）的逐帧对照 |
| `port/scan0`、`scan1`、`scan2`、`scan3` | 端口整回合的逐帧 capture + `state.tsv`（scan3 = 最终源码） |
| `port/page1`、`page2` | 教程页 40 帧（改前 / 改后） |
| `scene5/` | `--scenes bedroom,battle_turn,battle_oak_page` 单跑（三张 0 px） |
| `oracle/`、`oracle2/` | 全 78 场景那一跑（`oracle2/` 是**冻住二进制之后**的最终一跑，本 notes §4 的数字取自它；`oracle/` 是同一份源码的先导跑） |
| `content/`、`playthrough/` | 另外两道门的全量跑 |
| `logs/` | 各跑的日志（`app-tests-final.log` / `data-tests.log` / `oracle2.log` / `content.log` / `playthrough.log`） |

# M1023 —— `Cmd_end` 的第三道闸：`monbg` 副本的活任务链接上了（+3），SE 那道闸量清了但没改

日期：2026-09-29。起点 `e029b9f1`（M1022 提交）。改动全部留在工作树（未提交、未 push）。
探针读数在 §1–§3，端口改法在 §4，逐招尾帧表在 §5，门控在 §6，遗留与下一片入口在 §8。

> **一句话结论**：`Cmd_end`（src/battle_anim.c:466-513）的第一道闸其实是**三个**条件
> （`gAnimVisualTaskCount` / `gAnimSoundTaskCount` / `sMonAnimTaskIdArray[0..1]`），
> 端口只抄了前两个。本片把 `monbg` 建的那支活任务建模进来，`clearmonbg` 的
> `Task_ClearMonBg` 按**读数**（不是按源码那条 `data[1] != 1`）做成"命令帧之后再数三拍
> 才放行"，于是每一条 `monbg` 招式的收尾各长 **+3 帧**——POUND 15→18、TACKLE 23→26、
> WATER_GUN 117→120、POISON_STING 103→106，与真机探针逐帧量到的
> `sMonAnimTaskIdArray[0]` 释放帧（15→18 / 23→26 / 23→26 / 119→122）**一致**。
> 剩下的 12/12/3/3 帧差**全在 SE 那一道闸**上：端口用的是渲染波形的长度
> （`assets/sfx/index.json` 的 `seconds`），而 `IsSEPlaying()`（src/sound.c:612）看的是
> **播放器状态位**（`gMPlayInfo_SE*.status & 0xFFFF`，SE 的**图案长度**，实测比波形长
> 2–3 倍）。那一条本片只量了、没改（§8.1 给了下一片的入口与所需数据）。

---

## 1. 探针（`tools/mgba/visual.lua` 的 `endgates`）

照 `monsprites`（M1017）的样子加了一条逐帧 dump，一条命令产出三份 TSV：

| 文件 | 每帧写什么 |
|---|---|
| `<stem>.gates.tsv` | `gAnimScriptActive`、两个计数器、以及命令行里 `--watch` 点名的 u32（本片用来点 `sBattleAnimScriptPtr`、`sAnimFramesToWait`+两个计数器合成的一个字、`sSoundAnimFramesToWait`+`sMonAnimTaskIdArray` 合成的字、`gTasks` 两槽、`gMPlayInfo_SE1/SE2.status`） |
| `<stem>.tasks.tsv` | `gTasks` 里**每一个活任务**：`func`、`priority`、`data[0..7]` |
| `<stem>.delta.tsv` | 相邻两帧之间**变过的每一个字节**：全 IWRAM（m4a 的播放器结构是 COMMON_DATA，就在那里）+ `gAnimScriptActive` 周围 0x200 字节的 EWRAM（battle_anim.c 自己的 `.ewram` 块）。`old` 是真实的上一帧值，所以某个地址第一次出现那行就带着它之前的值 |

`gTasks` 用 `cry_probe.lua` 的同一条签名扫描找（16 个 0x28 字节的记录、+0 是 ROM 回调、
+4 是 0/1），**它扫出来的 `03005090` 与 ROM 自己代码里的字面量一致**（§2）。

驱动器：`move_anim_sweep.py --gateprobe [--watch a,b,…]`（与 `--monprobe` 逐字相同的
`load`/`set_move`/驱动尾/`waitanim`，只把 `monsprites` 换成 `endgates`），所以这一串帧
与既有的招式场景、与 `--monprobe` 的 TSV **同一批帧**。

跑过的四次（mGBA 串行，每次 5–10 秒）：

```
python3 scripts/move_anim_sweep.py --gateprobe --moves TACKLE,POUND,WATER_GUN,TAIL_WHIP \
    --frames 240 --states /tmp/m1017/sweep_final/states --output /tmp/m1023/gate1
… --moves TACKLE,TAIL_WHIP …              --output /tmp/m1023/gate2   # ident 扫描
… --moves TACKLE,POUND --watch 02037ED4,02037EE0,02037F10,030050B8,…   --output /tmp/m1023/gate3
… --moves QUICK_ATTACK --watch …                                       --output /tmp/m1023/gate4
```

抓到的帧数：TACKLE 38 / POUND 30 / WATER_GUN 123 / TAIL_WHIP 76 / QUICK_ATTACK 29 —— 与
M1019 §2.2 的真机帧数**逐招相同**（同一份 ROM、同一批 savestate，复现得了）。

## 2. 地址：全部用读数确认（外加 ROM 自己的字面量）

| 名字 | 地址 | 怎么确认的 |
|---|---|---|
| `gAnimScriptActive` | `02037EE1` | 既有（M583/M1015），本片读数一致 |
| `gAnimVisualTaskCount` | `02037EE2` | 逐帧值与"活着的 visual task 数"逐帧对得上（TACKLE 0→1→3→2→0 与 `gTasks` 表同步） |
| `gAnimSoundTaskCount` | `02037EE3` | TAIL_WHIP 的 `loopsewithpan` 声音任务：f1 起 1、f50 归 0 |
| `sAnimFramesToWait` | `02037EE0`（s8） | `delay 6` 那几帧 06,05,04,03,02,01,00 |
| `sBattleAnimScriptPtr` | `02037ED4` | 一个指针，低位字节在每个"命令组"的帧上跳（f1/f4/f12/f23…），与脚本逐条对得上 |
| `gAnimScriptCallback` | `02037EDC` | 在两个回调地址之间来回切（29↔FD / 28↔27） |
| `sSoundAnimFramesToWait` | `02037F12` | 只在 SE 排空的那些帧 0→1→2→…（POUND f19 起 1…、TAIL_WHIP f64 起 1…） |
| **`sMonAnimTaskIdArray[0]/[1]`** | **`02037F14` / `02037F15`** | ① `monbg` 那一帧 0xFF→任务槽号、`clearmonbg` 清掉那一帧回 0xFF；② **ROM 自己的代码**：`Task_ClearMonBg`（入口 `0807331C`）里 `ldr r6,[pc,#64]` 装的就是 `02037F14`（我在 `baserom.gba` 上按 Thumb 手工解的码，见 §3.3）。M1019 笔记里那条**推断**地址不可靠，以本条为准 |
| `gTasks` | `03005090` | 签名扫描；`Task_ClearMonBg` 里 `ldr r1,[pc,#108]` 装的也是 `03005090` |
| `gMPlayInfo_SE1.status` | `03007344` | IWRAM 全表扫 `ID_NUMBER`（`0x68736D53`，就是结构里的 `ident`，m4a_internal.h:8）扫到 8 个：`03002C98`(=gSoundInfo.ident)、`03005F50`(cry song)、`03006FA4`/`03006FE4`(两个 cry 播放器)、**`03007334`/`03007374`/`030073B4`/`03007404`** = BGM/SE1/SE2/[memAccArea 0x10]/SE3（四个 0x40 一个、最后一个前面正好空 0x10）。`ident` 在 +0x34 → `status` 在 +0x04 → SE1 `03007344`、SE2 `03007384`；**行为也对**：SE_M_TAIL_WHIP（`assets/sfx/index.json` 里 player=2）只动 `03007384`，TACKLE 的 SE_M_COMET_PUNCH（player=1）只动 `03007344` |

## 3. 逐帧读数（探针原始，`/tmp/m1023/gate*/rom/*.tsv`）

### 3.1 `monbg` 任务链的生命周期：**创建帧不动、第三拍才清**

`gTasks` 的槽 0 = `Task_InitUpdateMonBg`（`func 08073175`，prio 10），槽 1 =
`Task_ClearMonBg`（`func 0807331D`，prio 5）。下表的帧号 = 探针的帧号（= `animshots`
第 k 张 PNG = 端口第 k 帧，见 §5 的口径说明），`d1` 是 `Task_ClearMonBg` 的 `data[1]`。

| 招式 | `monbg` 帧 | `sMonAnimTaskIdArray[0]` | `clearmonbg` 帧（任务建起来） | 任务 `d1` 逐帧 | 清掉/释放帧 | 命令帧→释放 |
|---|---:|---|---:|---|---|---:|
| POUND | 4 | 0xFF→0 | 15 | 15:1, 16:2, 17:2 | **18**（槽0/槽1 同时消失，数组→0xFF） | **+3** |
| TACKLE | 4 | 0xFF→0 | 23 | 23:1, 24:2, 25:2 | **26** | **+3** |
| QUICK_ATTACK | 4 | — | 23 | 23:1, 24:2, 25:2 | **26** | **+3** |
| WATER_GUN (`monbg ANIM_DEF_PARTNER`) | 7 | 0xFF→0 | — | — | **122** | — |

三条读数：
1. **创建那一帧里任务就跑过一次**（`clearmonbg` 的帧上 `d1` 已经是 1），第二帧再跑一次
   （`d1` = 2），**但工作不在那一拍做**：两个招式的 `d1` 在 2 上停两帧，工作（
   `ResetBattleAnimBg` + `DestroyTask(sMonAnimTaskIdArray[0])` + 数组置 0xFF +
   自毁）落在**命令帧之后的第三帧**。三个招式都是 +3，QUICK_ATTACK 也是 +3，所以这不是
   某一招的巧合。
2. **源码与读数不一致**：`Task_ClearMonBg`（src/battle_anim.c:792-813）的原文是
   `data[1]++; if (data[1] != 1) { …工作… }`，也就是"第二拍就干"。我把 ROM 里那支函数
   在 `baserom.gba` 上按 Thumb 解了一边（`0807331C`：`ldrh r0,[r4,#0xA]; adds r0,#1;
   strh r0,[r4,#0xA]; …; cmp r0,#1; beq 尾声`），**代码确实是"第二拍干"**，
   而逐帧读数三次都量到第三拍。以读数为准（作业单 §"以读数为准"）：端口按 **+3** 实现，
   源码这一拍的差记在这里，等以后有更细的探针（比如把 `RunTasks` 的调用点也 dump 出来）
   再钉。
3. 顺带把 `Task_InitUpdateMonBg` 的 `data[0..6]` 读全了：`d0=8`（立绘 sprite 槽）、
   `d1=176`/`d2=52`（x+y）、`d3=-144`/`d4=-20`（BG 偏移）、`d5=0`（`toBG_2`，走 BG1）、
   `d6=1`（battlerId = 对手）。端口不建模这条路径的渲染（M1022 §8.1 的遗留），
   本片只把**生命周期**接上。

### 3.2 SE 那道闸：看的是播放器状态位，不是波形长度

`gMPlayInfo_SE1/SE2.status` 的逐帧值（§2 的地址）：

| 招式（开 SE 的命令帧） | 观察到的 `status` | 读数 |
|---|---|---|
| TACKLE（`playsewithpan SE_M_COMET_PUNCH` f12） | f0–f12 `80000000`（PAUSE）→ f13 起 `00000003` → f38 才清 | SE1 的 TRACK 位**亮 26 帧**（f13–f38），动画在第 38 帧结束 |
| POUND（`SE_M_DOUBLE_SLAP` f4） | f4 = 0（`MPlayStart` 清 status）→ f5 起 `1` → f30 清 | 亮 25 帧；`end` 之后排空 11 拍（`sSoundAnimFramesToWait` f19–f29） |
| QUICK_ATTACK（`SE_M_VITAL_THROW2` f10） | f26 起排空 3 拍（f27/f28 计数 1/2），f29 结束 | SE 的位在 `end`（f23）之后还亮了 3 帧 |
| TAIL_WHIP（`loopsewithpan SE_M_TAIL_WHIP …,24,3`） | SE2：f2 起 `1`、f25→0、f26→1、f50→0、f51→1，一直亮到 f75 | 三次播放各自的图案都在 25 帧上下；`end`（f63）之后排空 **12** 拍 |
| WATER_GUN（4 个 SE） | f8 起 `1`、f26 `80000000`、f49 `1`、f61 `1`、f73 `1`、f98 `80000000` | 最后一个 SE 在 f98 就结束，早于 `end`（f119）→ 这道闸在 WATER_GUN 上**不**留帧 |

端口现在的模型（`MoveAnim::se_until[player] = 播放帧 + round(seconds*60)`）用的是
`assets/sfx/index.json` 里**渲染波形**的长度：SE_M_COMET_PUNCH 0.15 s = 9 帧（真机
26 帧）、SE_M_TAIL_WHIP 0.199 s = 12 帧（真机 25 帧）、SE_M_VITAL_THROW2 14 帧（真机
18+）。这就是 §5 里剩下的 12/12/3/3/13 帧差**全部**的来源。

### 3.3 ROM 侧代码核对（`baserom.gba` 手工解 Thumb）

`0807331C`（= `Task_ClearMonBg` 入口，`gTasks[1].func = 0807331D` 那个地址）：

```
0807331C: B5F0  push {r4-r7, lr}
08073324: 491B  ldr r1, [pc,#108]      ; 08073394 -> 0x03005090  = gTasks
0807332E: 8960  ldrh r0, [r4,#0xA]     ; data[1]
08073330: 3001  adds r0, #1
08073332: 8160  strh r0, [r4,#0xA]     ; data[1]++
08073338: 2801  cmp r0, #1
0807333A: D028  beq 0x0807338E         ; == 1 -> 尾声
…
08073354: 4E10  ldr r6, [pc,#64]       ; 08073398 -> 0x02037F14 = sMonAnimTaskIdArray[0]
08073356: 7830  ldrb r0, [r6]
08073358: 28FF  cmp r0, #255           ; == TASK_NONE -> 跳过
0807335C…     bl ResetBattleAnimBg
08073362/66   bl DestroyTask
08073368/6A   movs r0,#0xFF; strb r0,[r6]   ; sMonAnimTaskIdArray[0] = TASK_NONE
0807336C…     data[0] > 1 ? 再清 [1] 那一侧
08073388/8C   bl DestroyTask(taskId)
```

**这一条同时把两个地址钉死了**：`gTasks = 03005090`、`sMonAnimTaskIdArray[0] =
02037F14`（不是我推的、不是笔记里猜的那个）。数组里存的槽号 0（`02037F15` 那一侧
在单打里始终 0xFF = `TASK_NONE`，第二支任务要的是"对手的搭档"，单打里没有）。

---

## 4. 端口改了什么

| 文件 | 改动 | 为什么 |
|---|---|---|
| `crates/firered-app/src/move_anim.rs` | 新增 `CLEAR_MON_BG_RUNS = 3`、`MoveAnim::mon_bg_task: [bool; 2]`、`clear_mon_bg: Option<u32>`；`Cmd_end` 的闸门加上这两个；`monbg` 置位、`clearmonbg` 建清任务的牌子（`monbg_static`/`clearmonbg_static` 不建，见 §8.3）；`tick()` 里每帧数一拍、到 3 放行；3 支单测 + 1 支既有测试按新语义重写 | §3.1 的读数：`end` 要等 `monbg` 副本的活任务，`clearmonbg` 之后还要三拍 |
| `scripts/move_animation_differential.py` | 模型的 `mon_bg`/`clear_mon_bg` 状态与同一条规则（`CLEAR_MON_BG_RUNS = 3`）、`end` 的闸门同步 | 第 1 层逐招比帧数，两套实现必须同一语义（否则 `--selftest` 立刻红） |
| `tools/mgba/visual.lua` | 新增 `endgates <count> <stem> [addr…]` 命令 + 文件头说明 | §1 的探针（本片的证据全部来自它） |
| `scripts/move_anim_sweep.py` | 新增 `--gateprobe` / `--watch` | 复用既有驱动（同一批帧、同一批 savestate） |
| `docs/regression-m1023/notes.md` | 这份 | — |

**没碰 `battle.rs`**：端口画的还是"立绘 sprite + 一帧滞后的偏移"，`monbg` 这条路径的
BG 渲染仍不建模（M1022 §8.1 的遗留）；本片只把**寿命**接上，所以像素对比里
`monbg` 族招式的残差不会因为本片而变（§5）。

## 5. 逐招尾帧：改前 / 改后（含反例）

"改前"用**当前 HEAD 的同一份 Python 模型**、只把 `end` 的 `mon_bg` 那一项去掉跑出来的
（第 1 层证明 Rust 与 Python 逐招同帧数，所以这就是端口的数）；"改后"是现在的工作树。
真机帧数来自 M1019 §2.2 那一张表（本片 `--gateprobe` 复量过 TACKLE/POUND/WATER_GUN/
TAIL_WHIP/QUICK_ATTACK，逐招相同）。

| 招式 | 真机 | 改前 | 改后 | 改前−真机 | 改后−真机 | 说明 |
|---|---:|---:|---:|---:|---:|---|
| TACKLE | 38 | 23 | **26** | −15 | **−12** | +3 = `monbg` 闸（读数 23→26）✓ |
| POUND | 30 | 15 | **18** | −15 | **−12** | +3（读数 15→18）✓ |
| WATER_GUN | 123 | 117 | **120** | −6 | **−3** | +3（读数 →122）✓ |
| POISON_STING | 109 | 103 | **106** | −6 | **−3** | +3 ✓ |
| TAIL_WHIP | 76 | 63 | 63 | −13 | −13 | 脚本里没有 `monbg`，本片不碰它 ✓（它的 13 帧全在 SE 上） |
| GROWL（反例，负） | 64 | 94 | 94 | +30 | +30 | 不动 ✓ |
| VINE_WHIP（反例，负） | 31 | 37 | 37 | +6 | +6 | 不动 ✓ |
| SCREECH（反例，负） | 62 | 63 | 63 | +1 | +1 | 不动 ✓ |
| LEECH_LIFE（反例，0） | 200 | 236 | **239** | +36 | **+39** ✗ | 见 §5.2 |
| QUICK_ATTACK（反例，0） | 29 | 29 | **32** | 0 | **+3** ✗ | 见 §5.2 |
| EMBER / BUBBLE / AGILITY / HORN_ATTACK | — | — | 71 / 156 / 76 / 47 | — | — | 逐帧不变（无 `monbg` 或闸本来就不立） |

`/tmp/m1023/sweep`（作业单 §4 的那条命令，五招）：

```
move              rom  port  cmp  worst   at   total  bbox / note
TACKLE             38    26   26   1272    6   12503  …
POUND              30    18   18    727    7    3179  …
WATER_GUN         123   120  120    352   48    4417  …
POISON_STING      109   106  106    322   83   12453  …
TAIL_WHIP          76    63   63      0    1       0  None first frame 0
```

（帧数逐招与 §5 表一致；TAIL_WHIP 在工具口径下仍是 **0 px**，M1022 的结论没被本片动掉。）

### 5.1 为什么 +3 而不是 +15：剩下的是 SE 闸

以 TACKLE 为例（全部是读数）：真机 `end` 在 f23 就上，闸门分两段——`monbg` 副本
（f23–f25，f26 放行）+ SE（f26–f37，f38 结束）；端口现在的第二段是 **0**，因为
`se_until = 12 + round(0.15×60) = 21` 早就过了。把 SE 的长度换成真机量到的
"TRACK 位亮的帧数"（26 帧，f12→f38），端口就是 `max(26, 12+26)=38`，**逐帧正好**。
POUND 同一条账：真机 SE 亮 25 帧（f4 播、f30 结束）→ 端口 `max(18, 4+25) = 29/30` ✓。
所以下一片把 SE 那道闸接上，作业单要的 **0/±1** 就能到。

### 5.2 两条变差的：`LEECH_LIFE` / `QUICK_ATTACK`（不藏）

* **QUICK_ATTACK 0 → +3**：真机在这招上 **本来就有** 那三拍（探针：`clearmonbg` f23、
  数组 f26 才释放、`end` f23、SE 排空 f26–f28、第 29 帧结束）。端口改前的 29 是
  **两个错互相抵掉**：它的 `end` 比真机晚 6 帧到（f29 vs 真机 f23），而少掉的那 6 帧
  正好是"`monbg` 3 + SE 3"。本片补上正确的 3 帧 `monbg` 闸之后，抵消不成立了。
  要回到 29，得先把端口 QUICK_ATTACK 的 `end` 为什么晚 6 帧查清（它的
  `waitforvisualfinish` 那一段，`AnimTask_TraceMonBlended` 的寿命是嫌疑），
  这是本片**没查完**的一笔。
* **LEECH_LIFE 236 → 239**：这招真机 200 帧、**改前**端口就已经是 236（+36）——
  那是 M1020–M1022 之间某一处带来的、与本片无关的旧账（M1019 的表里还是 200）。
  本片只是在上面又加了正确的 3 帧 `monbg` 闸（真机这招也走 `monbg`+`clearmonbg`）。
  两条都写在这里，别当成"本片改坏的"。
* 其余"负/0"的反例（GROWL +30、VINE_WHIP +6、SCREECH +1）**一帧没动**。

## 6. 门控

| 门 | 结果 | 证据 |
|---|---|---|
| `cargo test -p firered-app --lib` | 见 §6.1 | `/tmp/m1023/app_tests.log` |
| `cargo test -p firered-data --lib` | 见 §6.1 | `/tmp/m1023/data_tests.log` |
| `move_animation_differential.py --selftest` | **四层全 PASS**：LAYER1 `356 moves, frames + SFX identical`（Rust 与 Python 的新状态机逐招对上）、LAYER2 30 招、LAYER3 347 个 song id、LAYER4 `560 sites implemented, 171 missing / 113 names`（与 M1022 同一组数字） | `/tmp/m1023/selftest.log` |
| 视觉 oracle（11 张：`bedroom` 校准 + 十张 `battle_move_anim*`） | 见 §6.2 | `/tmp/m1023/oracle/`、`oracle.log` |
| 内容回归 | 见 §6.2 | `/tmp/m1023/content/report.json` |
| 真机逐帧探针 | TACKLE/POUND/WATER_GUN/TAIL_WHIP/QUICK_ATTACK 五个招式：`gates`/`tasks`/`delta` 三份 TSV + `ident` 扫描 | `/tmp/m1023/gate1..gate4/` |
| 差分（五招） | 帧数逐招与 §5 表一致、TAIL_WHIP 0 px | `/tmp/m1023/sweep/`、`sweep.log` |
| **电池**（子集：app/data/web/content/oracle/move_anim/coverage/coverage_calibrate/story_text/pokemon_data/trainers_data/field_moves_table；父代理复核跑，playthrough 两个阶段留给 M1024 自己在树上跑） | **全部 PASS**、**17 分 11 秒**；`oracle` 走**全 79 场景严格**（§10.5 那一跑） | 证据 `/tmp/m1023/battery2/`，日志 `/tmp/m1023/battery2-run.log` |

**阈值/断言一个都没放宽**：`--selftest` 的断言、oracle 的严格口径、`move_anim_sweep`
的 `--align` 全是默认；§5.2 的两条变差照原样写在表里。

### 6.1 cargo 两道门（最终源码上跑的）

```
cargo test -p firered-app  --lib   ->  1490 passed; 0 failed; 10 ignored   (48.6 s)
cargo test -p firered-data --lib   ->   320 passed; 0 failed               ( 2.0 s)
```

app 的 1488（M1022 基线）→ **1490**：本片加了 2 支测试（§6.3），另把 1 支旧测试
（`pound_full_script_matches_hand_math`）的结尾帧数从 15 改成 18、1 支
（`zero_time_commands_share_one_frame`）的脚本补上 `clearmonbg`。

### 6.2 oracle 与内容回归

* **oracle 11 张**（`/tmp/m1023/oracle/report.json`）：**11/11 逐张 0 px**、
  `strict=true`、`strict_ok=true`、`calibration_ok=true`、`needs_review=[]`、
  墙钟 73.3 s（`bedroom` 校准 + 十张 `battle_move_anim*`）。
  本片动的是**收尾的帧数**，不改任何一帧的画面，所以"逐张 0 px"是预期。
  （第一次跑的时候与 `cargo test` 抢端口，报了 `ConnectionRefusedError`；串行重跑即此结果。）
* **内容回归 37/37 pass**、exit 0（`/tmp/m1023/content/report.json`，62.3 s）。

### 6.3 单测（app 1488 → 1490）

| 测试名 | 钉住什么 |
|---|---|
| `move_anim::tests::monbg_holds_end_until_clearmonbg_releases_it` | (a)+(b)：`monbg; clearmonbg; end` 的第 1–3 帧 `end` 都不放行、第 4 帧放行（= 命令帧 + 3）；**没有 `clearmonbg` 的脚本**（`monbg; delay 1; end`）跑 50 帧都不结束——照原文 `end` 会一直等，端口如实如此 |
| `move_anim::tests::the_monbg_gate_does_not_add_to_the_se_tail` | (c) 两道闸**不叠加**：`monbg; playsewithpan 132; clearmonbg; end` 共 10 帧 = SE 自己的 9 帧（不是 9+3），因为副本还立着的时候 `sSoundAnimFramesToWait` 被清 0（src/battle_anim.c:472-475） |
| `move_anim::tests::zero_time_commands_share_one_frame`（改写） | 零时命令同帧：现在把 `clearmonbg` 也算进去，帧数 1 → 4 |
| `move_anim::tests::pound_full_script_matches_hand_math`（改结尾） | POUND 全脚本手算：结尾 15 → **18**（真机探针 f15 命令 → f18 释放）|
| `move_anim::tests::every_move_terminates_within_budget` | 356 招都跑得完（新闸不会把某一招卡死）——本片跑过，绿 |

M1017/M1021/M1022 的抖动/椭圆测试全绿（`--lib move_anim::tests::` 共 106+ 支）。

## 7. 怎么复核（父代理用）

```
cd firered
git diff --stat
cargo test -p firered-app --lib
cargo test -p firered-data --lib
python3 scripts/move_animation_differential.py --selftest           # 四层
python3 scripts/content_regression.py --output /tmp/x-content       # 37/37
python3 scripts/visual_oracle.py --scenes bedroom,battle_move_anim,battle_move_anim_pound,battle_move_anim_sting,battle_move_anim_watergun,battle_move_anim_growl,battle_move_anim_jumpkick,battle_move_anim_stringshot,battle_move_anim_earthquake,battle_move_anim_earthquake_terrain,battle_move_anim_fissure --output /tmp/x-oracle
python3 scripts/move_anim_sweep.py --moves TACKLE,POUND,WATER_GUN,POISON_STING,TAIL_WHIP \
    --frames 240 --states /tmp/m1017/sweep_final/states --output /tmp/x-sweep
# 探针（真机侧，串行；约 10 秒）
python3 scripts/move_anim_sweep.py --gateprobe --moves TACKLE,QUICK_ATTACK --frames 240 \
    --states /tmp/m1017/sweep_final/states --output /tmp/x-gate \
    --watch 02037ED4,02037EE0,02037F12,030050BC,030050C2,03005094,03007344,03007384
```

## 8. 遗留 / 下一片入口

### 8.1 SE 那道闸（这一片的最大一笔，量清了没改）

端口要用的是"**播放器 TRACK 位亮的帧数**"，它等于 SE 的**图案长度**（MIDI 的总时长，
参考仓库 `sound/songs/midi/se_*.mid`：`MThd` 的 division 24、tempo 400000 µs/四分音符
→ 1 tick ≈ 1 帧 @60fps）。`assets/sfx/index.json` 现在只记渲染波形的 `seconds`
（`render_se` 到最后一个音符的结尾就停），所以普遍短 2–3 倍。要做的：

1. 转换器里把每个 SE 的**图案长度（帧）**也写进 `index.json`（`midi_notes` 已经解析出
   `div/tempos/notes`，总时长就是 `tick_to_seconds(div, tempos)(最后一个事件的 tick)`；
   循环 SE 用现成的 `loop_seconds` 那条路），重生成 `assets/sfx/`；
2. Rust `MoveAnim::play_se` 与 Python `SE_TABLE` 改成用这个帧数（而不是 `seconds*60`）；
3. 预期（都是读数）：TACKLE 26→38、POUND 18→30、TAIL_WHIP 63→76、QUICK_ATTACK 那边
   要把 3.2 表里"SE 还在 `end` 之后亮 3 帧"的那一段也接上；
4. 顺带 `SE_HALT_FRAMES = 90` 那条路（`MUSICPLAYER_STATUS_PAUSE` ↔ `m4aMPlayStop`）也要
   一起看：探针里 `80000000` 这个 PAUSE 值出现得很规律（每个 SE 结束之后）。

### 8.2 WATER_GUN 剩下的 −3、POISON_STING 剩下的 −3

WATER_GUN 的 SE 在 `end` 之前就结束了（§3.2），所以它的 −3 **不是** SE 那一笔：
`vtc` 归零在 f118、数组清在 f122、真机最后一帧 f122 —— 端口的 `end` 比真机早到 3 帧，
嫌疑在它的 `gWaterGunDropletSpriteTemplate`（55 帧那个）或 `ShakeMon2` 的寿命。
POISON_STING 要等 SE 那一笔做完再看（它的 SE 也可能盖住这一段）。

### 8.3 `monbg_static` / `clearmonbg_static`：没建任务

`Cmd_monbg_static`（src/battle_anim.c:816-…）是 `monbg` 的"不建任务"版本，
`Cmd_clearmonbg_static` 同理。本片按原文把两条 static 命令**不置位、不建清任务**
（只留 fx 日志），但**没有量过**哪种招式用它们、真机那一支是不是真的连数组都不写。
早期招式表里没有 static 变体（`assets/move_anims.json` 里能查到），下一片顺手确认。

### 8.4 那条"+3"的机制（源码说是 1，读数是 3）

§3.1(2)。读数是三招一致的 +3，端口跟着读数走；但 `Task_ClearMonBg` 的机器码是
"第二拍干"。要钉死得再 dump 一层（比如每帧把 `RunTasks` 走到第几个任务、
或者 `gTasks[].next` 链），本片没做。

### 8.5 门控本身

* oracle 只单跑了**相关的那 11 张**（`bedroom` + 十张 `battle_move_anim*`），全量 79 张
  留给父代理；`scripts/battery.sh` 本片**没跑**（作业单要求）。
* `docs/regression-m1019/notes.md` §5.1 里那条"把三个全局 dump 出来"的遗留，
  本片做完了（地址、读数都在 §2/§3），可以把那条标记成已完成。

## 9. 证据清单（都在 `/tmp/m1023/`）

| 路径 | 内容 |
|---|---|
| `gate1/rom/{TACKLE,POUND,WATER_GUN,TAIL_WHIP}.{gates,tasks,delta}.tsv` | 第一次探针（发现 `sMonAnimTaskIdArray` 与 SE 状态字） |
| `gate2/rom_gateprobe.log` | `ident` 扫描（8 个 `ID_NUMBER` 地址） |
| `gate3/rom/{TACKLE,POUND}.gates.tsv` | `--watch` 版：脚本指针、计数器、两个任务槽、SE1/SE2 status 的逐帧绝对值 |
| `gate4/rom/QUICK_ATTACK.gates.tsv` | QUICK_ATTACK 的 +3 与 SE 排空三拍 |
| `sweep/`、`sweep.log` | 五招改后的逐帧（帧数、最差帧、总像素） |
| `app_tests.log`、`data_tests.log` | 两道 cargo 门 |
| `selftest.log` | 四层自检 |
| `oracle/`、`oracle.log`、`content/`、`content.log` | 十一张场景的单跑与内容回归 |
| `mad_backup.py` | 诊断用的 `move_animation_differential.py` 备份（工作树那一份没被这个改动碰过） |

---

## 10. 续跑：`battle_turn` 窗口重derive（+3 的真实后果）

### 10.1 现场与原因

全量 oracle 在 `battle_turn` 上红了（`visual_oracle.py` 里那条守卫
"the animation outlived the window"）。这一场从**端口动画第 `SCENE_TURN_ANIM_FRAME`(5)
帧**起抓 `SCENE_TURN_FRAMES`(20) 帧（端口 5..24 = 真机 f115..f134），窗口末尾那条结构
断言要求"再走一帧动画就结束"——它当初是按端口 SCRATCH **25 帧**写的。§4 的 +3 把端口的
SCRATCH 拉到 **28 帧**，于是窗口末尾（f24）离动画结束还剩 3 帧，守卫如实响了。**这是 +3
的真实后果，不是守卫该放宽**（守卫放宽成"动画可能还没完"就把这条硬约束废掉了）。

### 10.2 先把数字量准（两侧都复量）

| | SCRATCH 帧数 | 依据 |
|---|---:|---|
| 真机 | **29** | `--gateprobe --moves SCRATCH`（`/tmp/m1023/gate_scratch/`）：`gAnimScriptActive` 立着 29 个状态（f0..f28）；M1019 §2.3 的 29 复量一致 |
| 端口改前（M1019/HEAD） | 25 | M1019 §2.2 表 + 本片基线 |
| 端口改后 | **28** | Python 模型 / audit（与 Rust 逐招同帧数，第 1 层） |

三帧加在**末尾**，逐帧证据（`/tmp/m1023/gate_scratch/rom/SCRATCH.gates.tsv`）：

```
帧      vtc  sMonAnimTaskIdArray[0]   gTasks 槽0(monbg)  槽1(Task_ClearMonBg).data[1]
f24     0    0                       活                  —
f25     0    0                      活                  1     <- clearmonbg 命令帧
f26     0    0                      活                  2
f27     0    0                      活                  2
f28     0 -> 0xFF（释放）             死（同帧）           死    <- 动画最后的活动状态
```

也就是真机 `clearmonbg` 在 f25、副本 f28 才放行（又是 **+3**，本片第四次量到同一条），
`end` 在 f25 到达之后被这道闸按住 f25..f27，f28 放行 → 29 帧收尾。端口现在走的是同一条
时间线（`clearmonbg` 在第 25 帧、第 28 帧放行 → 28 帧收尾），差的那 1 帧是"两端各差一点"
的旧账（真机 29 / 端口 28），与本窗口无关。

### 10.3 窗口怎么改（常数新旧值）

**选的作业单"首选"那条**：窗口跟着长到覆盖端口动画的最后一段，锚不动。

| 常数 | 旧 | 新 | 为什么 |
|---|---:|---:|---|
| `SCENE_TURN_FRAMES` | 20 | **23** | 端口帧 5..27 = 真机 f115..f137：前 20 帧一字不动，**新增的 3 帧**（端口 25..27 = 真机 f135..f137）正是 §10.2 那三拍 |
| `SCENE_TURN_ROM_WAIT` | 115 | **115（不动）** | 锚是"动画第一张画了东西的画面"，+3 在末尾，锚不用移 |
| `SCENE_TURN_ANIM_FRAME` | 5 | **5（不动）** | 同上（也是那条"动画表头第 4 帧是错的、让过去"的口径） |

窗口末尾的那条结构断言**一个字没改**（它本来就是按 `SCENE_TURN_FRAMES` 算的）：
23 帧走完端口正停在第 `5+23-1 = 27` 帧 = 它自己最后一帧，再走一帧 `label` 就换了。
**没有放宽任何阈值/断言**：窗口从 20 帧变成 23 帧是**多比 3 帧**（更严），判决口径
（`strict`、0 px）一律照旧。另一条备选（两侧锚一起后移 5→8 / 115→118、保持 20 帧）
只比 20 帧，比这条弱，没用上。

### 10.4 新增帧的逐帧像素账（`/tmp/m1023/oracle_bt/shots/`）

`visual_oracle.py` 自己的口径（`vo.load` 的 5 bit/通道量化 + `diff_stats` 的平移搜索），
逐帧真机 PNG ↔ 端口 PNG：

| 窗口帧 | 端口 anim 帧 | 真机绝对帧 | 原始 px | oracle px | offset |
|---:|---:|---:|---:|---:|---|
| f00..f19 | 5..24 | f115..f134 | 0 | 0 | [0,0] |
| **f20** | **25** | **f135** | **0** | **0** | [0,0] |
| **f21** | **26** | **f136** | **0** | **0** | [0,0] |
| **f22** | **27** | **f137** | **0** | **0** | [0,0] |

23 帧**全部 0 px**（总和 0，最差 0）—— 新增的三拍两侧都停在同一个静止画面上
（真机那三拍被 `monbg` 副本闸按住、端口同样），所以这 3 帧**对得上**，
不需要按作业单 §3 走"停下报告"那条路。

### 10.5 门控（续跑这一轮，最终源码）

| 门 | 结果 | 证据 |
|---|---|---|
| oracle 单跑 `bedroom,battle_turn` | **2/2 逐张 0 px**、`strict_ok=true` | `/tmp/m1023/oracle_bt/report.json`、`oracle_bt.log` |
| oracle **全 79 场景** | 见 §10.6 | `/tmp/m1023/oracle_full/`、`oracle_full.log` |
| `cargo test -p firered-app --lib` | **1490 passed / 0 failed / 10 ignored**（与上一轮一字不差） | `/tmp/m1023/app_tests2.log` |
| `cargo test -p firered-data --lib` | **320 passed / 0 failed** | `/tmp/m1023/data_tests2.log` |
| `move_animation_differential.py --selftest` | **四层全 PASS** | `/tmp/m1023/selftest2.log` |

### 10.6 全量 oracle（79 场景，最终源码）

```
python3 scripts/visual_oracle.py --output /tmp/m1023/oracle_full
```

**79/79 场景 `verdict: pass`、`strict=true`、`strict_ok=true`、`calibration_ok=true`、
`needs_review=[]`**，墙钟 **908.3 s**（~15 分钟，与 M1019/M1022 的 904/906 s 同量级）。
唯一非零仍是那笔旧账 **`battle_transition_trainer` 2 px**（帧 73–94，bbox
`[129,100,207,148]`，与前面每一片同一组数字）；校准三件套 `rom_self_zero 0`、
`ours_self_zero 0`、`injection_detected 64 px` 全 ok。
关键几条：`battle_turn` **23 帧全 0**、`battle_oak_page` 40 帧全 0、`battle_throw` 161 帧全 0。

（`battle_oak_page` / `battle_throw` 这两场本片上一轮没单跑过 —— 它们的端口锚都是
**页面/投球自己的计数器**、ROM 锚是固定 `wait`，所以 +3 不会移相，这里由全量跑验证。）

### 10.7 没碰的

`playthrough_frlg.py`、`battery.sh`、`TEST_REGRESSION.md`、`playthrough_parallel.py`、
`docs/regression-m1024/` —— 都是另一个代理（M1024）的工作树改动，本片一个字节没动
（`git diff` 只多出 `scripts/visual_oracle.py` 这一份本片自己的改动）。

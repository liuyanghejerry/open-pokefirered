# M869 — `battle_use_potion` 的两边驱动收敛，场景进 `SCENES`，门控 0 px

日期：2026-09-22。范围：`scripts/visual_oracle.py`（驱动 + 场景注册）、
`crates/firered-app/src/battle.rs`（道具结果行画在**标准窗口**里）、
`scripts/battery.sh` + `docs/TEST_REGRESSION.md`（45 → 46 场景）、
`docs/regression-m868/notes.md`（§8 一处过期说法）、`docs/regression-m869/`（证据）。

## 1. 两边驱动怎么收敛的（每一拍落在哪）

ROM 侧的探针：把 `rom_use_potion_scene_lines` 生成的脚本**逐条插一张 shot**
（`shot` 每条恰好推进 1 帧），跑一遍 `/tmp/m869/beats*.txt`，直接看每一拍：

| 拍 | 画面 |
|---|---|
| 动作菜单 → `hold RIGHT 4` + `hold A 4` | 背包页（ITEMS，光标在 SUPER POTION 那行）|
| `hold A 4` | 行菜单（"SUPER POTION is selected." + USE/CANCEL）|
| `hold A 4` | **聚会话屏**第一次打开："Use on which POKéMON?" 被 Oak 的旁白盖住 |
| 之后 9 次 `hold A 4`（每次 `wait 120`） | 旁白 4 页：`OAK: It's important to get to know your POKéMON thoroughly.`（两页）→ `This is a list of your POKéMON…` → `Open this to check the skills and moves of your POKéMON.` → `You also choose POKéMON here if you want to use an item on one.` |
| 第 10 次 `hold A 4` | **选人那一按**：箱子 HP 开始爬（8→11→19→20，1 点/帧），台词带清空开始打字 |
| `wait 200` | 箱子 `20/20`、标准窗口里 `CHARMANDER's HP was restored by 12 point(s).` 停住等按键（`{PAUSE_UNTIL_PRESS}`）|

所以常数是 `MOVE_ITEM_VOICEOVER_TAPS = 9` + **再来一按就是选人** +
`wait 60`（爬行）+ `wait 200`（打完）——不是"连按 N 下碰运气"：每两拍（press + wait）
之间都有一张截图对过（证据 `docs/regression-m869/frames/beats/`）。

端口侧：M868 的两个坑都修了 ——

* 道具要在**战斗开始之前**进背包（战斗持的是自己的背包副本，`Battle::new`；
  `give_item` 放在 `rust_enter_rival_battle` 之后就只会进野外那份，战斗里是空的）；
* 等**聚会话屏真的打开**再按键：用 harness 自己的 `battle_action("BAG")` +
  `bag_use(item)`（`use_battle_item` 的两步，网格走位是既有实现），然后轮询
  `battle.phase == "bag"`（聚会话屏就在这个 phase 里），再 A 选人、轮询
  `party[0].hp == max`（爬行落地的判据）后 `wait MOVE_ITEM_SETTLE` 抓帧。

## 2. 门控的逐帧数字

```
$ python3 scripts/visual_oracle.py --scenes bedroom,battle_use_potion --output /tmp/m869-acc
[compare] bedroom: 0.0% (0px) offset=[0, 0] bbox=None -> pass
[compare] battle_use_potion: 0.0% (0px) offset=[0, 0] bbox=None -> pass
EXIT=0
```

`SCENES` 里现在是 **46 个场景**（`battle_use_potion` 接在
`battle_move_anim_watergun` 之后），`battery.sh` 与 `docs/TEST_REGRESSION.md` 的
"45 场景"同步改成 46。

迭代过程（每一次都只差一处，数字都是这一场景的）：

| 版本 | diff | 差在哪 |
|---|---:|---|
| M868 第一次配对 | 7354 px | 两边根本不在同一状态（ROM 已经推到对手回合、端口还在动作菜单）|
| 驱动收敛后 | 8136 px | 只有消息带（y≥113）差：端口把结果行画在**聚会话屏自己的小带**里 |
| 改成**标准窗口**（`draw_std_window`）| 4769 px | 窗口位置对了，但"标准窗口"用的是战斗那套配色 |
| 量出窗框环色（深环/高光/阴影/内环）| 2136 px | 环色对了，环的角落与文字基线还差 |
| 文字度量（墨色 99,99,99 + 8,121、行距 15）| 66 px | 只剩窗框四角 |
| 聚会话屏那条带不再画结果行（它的降部漏在第 159 行）| 18 px | 只剩四角 |
| 四角按 ROM 逐像素表（含上下不对称）| **0 px** | — |

窗口的形状是量出来的，不是猜的：`sSinglePartyMenuWindowTemplate` 的 6 号窗口 =
tile (1, 15) + 28x4 格（`src/data/party_menu.h:124-`），`PartyMenuPrintText`
用标准框画它（party_menu.c:2570-2576）；屏幕上它落在 (1,113)..(238,158)，环色
依次 (41,49,49) / (140,140,206 顶左 · 74,74,107 底右) / (115,107,132) /
(222,214,214)，四角的对角像素另有自己的art（顶左那格是阴影、底左的 (1,1) 仍是深环、
对角两角的内环上提一格、相邻两格是 (173,189,173) 的混色）——全部按 ROM 那一帧
逐像素写进 `draw_item_party_message`。

## 3. 补的单测

M868 的 §8 说"爬行节拍"还没有独立测试 —— 实际在收工前已经补了
`battle::tests::the_party_screens_heal_crawls_a_point_a_frame`
（`crates/firered-app/src/battle.rs:31820`）：`PartyMenuModifyHP` 的 **1 点/帧**
（逐帧断言 `party[0].hp` 与 `player.hp` 同步爬）、落地才出现台词
`"CHARMANDER's HP was restored\nby 19 point(s)."`、以及那条是"用掉了"
（`item_party_used`，按一次键才关屏走回合）。本轮把它在 notes 里说清楚（M868 §8
的行已改）。

## 4. 跑过的检查与结果

| 检查 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1315 passed / 0 failed / 10 ignored** |
| `cargo test -p firered-data --lib` | **313 passed** |
| `python3 scripts/visual_oracle.py --scenes bedroom,battle_use_potion --output <空目录>` | **exit 0**（两张都 0 px）|
| `python3 scripts/content_regression.py --output <空目录>` | **37/37** |

驱动脚本（`frlg.py` / `playthrough_frlg.py`）本轮没动，所以没有重跑
playthrough；**全量电池留到下次改动 Rust 时再跑**（M868 收工时是全绿：
`docs/regression-m868/battery.log`，25 分 31 秒 / exit 0）——本轮的 Rust 改动只有
一处**渲染**（道具结果行画在标准窗口里，只在"聚会话屏 + 结果行在场"这一状态下
被调用），单测与 content 都过了。

## 5. 还欠的 / 不确定

* 场景抓的是**结果行停住**那一格（稳定态）。箱内血条爬行的那十几帧没有逐帧门控
  （ROM 是 1 点/帧、端口也是，两边没对齐过相位）；要加就得照
  `field_move_compare.py` 的做法按帧序列比。
* `Task_DoUseItemAnim`（用道具时聚会话屏上的道具图标动画）端口仍未建模
  （M868 §8），本轮的抓帧落在它之后，没被照出来。
* 窗框四角的 art 是**逐像素抄 ROM 那一帧**的；换一种窗口尺寸/布局
  （双重战斗的聚会话屏，`sDoublePartyMenuWindowTemplate`）就不适用了。
* 双重战斗（`double_battle.rs`）的道具流程仍未跟着改（M868 §8）。

# M918 — 教练立绘的**抛球姿势帧**：整套五帧收进来 + 按原作动画表取帧

日期：2026-09-24。M917 落地 +6 之后，`battle_throw` 窗口剩三块（立绘抛球姿势、f00..f12
的宽带、球自己的 ±2–4 px）。这一片收第一块：立绘的抛球动画。

## 1. 原作机制

* 立绘的图是 `gTrainerBackPicTable` 的 **64x320 五帧**（idle + 抛球动画四帧），
  `PlayerHandleIntroTrainerBallThrow` 在抛出那一格做 `StartSpriteAnim(sprite, 1)`
  （src/battle_controller_player.c:2720）。
* 动画表 `sAnimCmd_Red_1`（src/data/trainer_graphics/back_pic_anims.h:1-8）：

```
    FRAME(1, 20)   FRAME(2, 6)   FRAME(3, 6)   FRAME(4, 24)   FRAME(0, 1)   END
```

  共 57 帧，最后回到 idle。

而端口的资产 `assets/trainer_back_pics/red_back_pic.bin` 只有**第 0 帧**（16384 B =
64x64x4），抽取器 `extract_trainer_back_pics` 明写着「the battle draws frame 0」——
所以抛球那 50 帧里，真机是抛球姿势、端口一直举着 idle 图。

## 2. 改了什么

* 抽取器 `tools/firered-asset-converter/convert.py`：整张 64x320 都导（循环到
  `img.height`），注释同步；两个资产重生成（**81920 B = 5 帧**，字节逐位照抽取器
  同一套逻辑生成）。
* `firered-data`：新增 `trainer_back_pic_frame(name, frame)`（64x64 切片）、
  `TRAINER_BACK_THROW_ANIM`（就是上面那张表）与 `trainer_back_throw_frame(t)`
  （t 帧之后该显示哪一帧，动画走完停在 idle）；`trainer_back_pic(name)` 保留为
  frame 0（原调用方不动）。
* `battle.rs`：立绘的绘制按 `trainer_back_throw_frame(t)` 取帧（`sendout` 为 None
  时仍取 0）。

## 3. 效果（`battle_throw` 窗口，离线比对）

| 帧段 | M917 落地后 | 本片之后 |
|---|---|---|
| f00 | 1546 px | **1366 px** |
| f01 | 1484 | 1270 |
| f02 | 1424 | 1120 |
| f04 | 1231 | 823 |
| f12 | 299 | 225 |
| f18..f42 | 195–229（球） | 195–229（球，未动） |
| 合计 | 18060 | **14089** |

## 4. 还没收的（`battle_throw` 才能登记）

* **走位相位差 ~14 帧**：f00 的并排图显示真机那边立绘已经几乎出屏（只见手臂），
  端口的还露着头/肩/抛球的手；按 120 px / 50 帧折算是真机的走位比端口早约 **14 帧**
  起步。注意这与 M915 用「左带色块量」得出的 27 帧（走位起点 → 球的第一帧）**冲突**
  ——M915 那个读数的窗口只有 x4..34、随立绘形状变化，可信度低于这一次的整图并列。
  要定准得量**真机立绘逐帧的 bbox**（本片没做），再和
  `PlayerHandleIntroTrainerBallThrow` 的起点对齐；若真是 14 帧，`SEND_OUT_LEAD`
  与玩家侧整条常数要一起挪（再一次级联，参考 M916/M917 的教训：先修测试的脆弱点）。
* **球自己的 ±2–4 px**（M913 §4 的弧线尾部）。
* 场景登记：脚手架留在树里（`SCENE_THROW_*`、`rom_battle_throw_scene_lines`、
  `capture_throw` 与派发），仍**不在** `SCENES`；量它要临时加进去（本片就是这么量的）。

## 5. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | 1389 passed / 0 failed / 10 ignored |
| 受影响场景（bedroom/battle_intro/battle_sendout/double_battle/battle_moves） | 全 0 px |
| oracle 全 70 场景（严格模式） | 全 pass |
| `playthrough_frlg.py` | 13/13（592 战 / 5 白屏，1231.9s —— 与 M917 同形） |
| 电池（21 阶段，`/tmp/m918/battery/`） | **全部 PASS**（41 分 49 秒） |

> data_tests 里 `firered-data` 的资产尺寸/帧数断言（若有）都过了 —— 两个 back pic 从
> 16384 B 变 81920 B 没有触发任何数据层断言，说明它们只按切片取用。

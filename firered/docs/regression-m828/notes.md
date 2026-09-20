# M828 — 开机链第三屏：开场电影第一幕（草的近景，`IntroCB_Scene1`）

## 这一屏是什么

原作版权页 → GF 标志之后是**开场电影**：第一幕是草的近景（`src/intro.c` 的
`IntroCB_Scene1` + `Scene1_Task_AnimateGrass` + `Scene1_Task_BgZoom`），约 40 帧：
白的闪入（`BlendPalettes(…,16,RGB_WHITE)` + `BeginNormalPaletteFade(…, -2, 16, 0,
RGB_WHITE)`）、草的三帧循环（每 6 帧一换，靠 BG 的 Y = `tFrame << 15`，8.8 定点即
128px 一帧）、第 20 帧起"变焦"（背景自己的三帧，每 4 帧）＋草向下滑走
（`tScroll += 0x120`，`BG_COORD_SUB`），第 30 帧白的瞬时擦除交给第二幕。

## 落地

- **素材**（converter 的 `extract_scene1`）：`gf_s1_grass.bin` 与 `gf_s1_bg.bin`，
  各自是 `scene_1/{grass,bg}.png` 过 `{grass,bg}.bin` 图块表后的 240x416 长条
  （图块表的 0..415 行；三帧相隔 128px，所以 160 高的窗口会伸进下一帧——这正是 ROM
  的做法）。索引 0 当作透明、露出背景层与背板。
- **场景**（`firered_app::boot::Scene1`）：按 ROM 的状态机与两个 task 逐拍实现；画面
  仍被 GF 那一幕的 96px 信箱窗口裁着（`DISPCNT` 的 WIN1 一直没关），背板是 GF 那幕
  载入的 BG 调色板 0（深蓝 `(24,41,74)`）——草与光的空隙里露出来的就是它。

## 验收：逐像素对 ROM

`scripts/boot_compare.py` 的门控帧扩到八个：

```
{"90":0, "130":0, "200":0, "206":0, "500":0, "700":0, "710":0, "756":0}  verdict: pass
```

其中 710 是第一幕的白色闪入（画面全白）、756 是它交给第二幕的那一帧。

白闪的曲线也逐帧量过：

| 帧 | 708 | 710 | 712 | 714 | 716 | 718 |
|---|---|---|---|---|---|---|
| ROM | 1.00 | 1.00 | 0.72 | 0.49 | 0.21 | 0 |
| 端口 | — | 1.00 | 0.74 | 0.47 | 0.21 | 0 |

也就是**两单位一帧**（`deltaY = 2 + 2`、OBJ 半场每两帧落一步）；端口从斜坡开始与
ROM 逐帧吻合，只有"全白多停一帧"这一处差（ROM 的 `BlendPalettes` 与 fade 自己的
第一次 update）。`SCENE1_SETUP_FRAMES = 3` 是量出来的。

## 测试

- `boot.rs::the_first_shot_runs_the_rom_beats`（新）：白闪起来 → 八帧擦净 → 草每六帧
  换帧（三帧都出现过）→ 三十帧后带白擦交出。

## 电池

| 套件 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1245 passed / 0 failed / 5 ignored**（+1） |
| `cargo test -p firered-data --lib` | **310 passed** |
| `scripts/content_regression.py` | **35/35** |
| `scripts/playthrough_frlg.py` | **13/13** |
| `scripts/boot_compare.py` | **八帧全 0 px** |
| `scripts/verify_script_coverage.py` | 0 problems |

## 已知差异 / 下一步

- **草那一窗里的残差 6–9k px**：构图、层次、白闪曲线都对上了，差的是"光"的形状与
  位置——`bg` 层的白斑在端口里比 ROM 小一圈。下一步按 `sBgTemplates_Scene1` 的两层
  做逐像素定位（怀疑在 `bg.bin` 的第二屏块或 `ChangeBgY` 的初始 Y 上）。
- **GF 那一幕的收尾比 ROM 长约 5 帧**（M827 的 660/680 残差就是它）；端口用
  `SCENE1_SETUP_FRAMES` 对齐了第一幕的绝对帧号，根因还在上一幕里。
- **第二幕（`IntroCB_Scene2`：平移 + 耿鬼/尼多力诺）与第三幕（那场打斗）还没做**，
  所以第一幕演完仍直接交标题；`Root` 那个 enum 里位置留着。
- 开场电影的 `MUS_INTRO_FIGHT`、GF 的 `MUS_GAME_FREAK` 都还没起：`firered_data::sfx`
  缺这几条 id 常量，得先补音频 id 表。

# M826 — 开机链的第一屏：版权页（`SetUpCopyrightScreen`）

## 缺口

端口开机直接进标题（M359 做的），原作之前还有一条链：版权页 → GAME FREAK 标志 →
开场电影（草 → 耿鬼/尼多力诺 → 打斗）→ 标题（`src/main.c:231`
`CB2_InitCopyrightScreenAfterBootup` → `src/intro.c:916-1016`）。这条链在端口里
**一屏都没有**。

本轮做第一屏：版权页。

## 落地

- **素材**：`tools/firered-asset-converter` 加 `extract_boot_screens()` 与 `--boot-only`
  （不用再传地图列表）——把 `graphics/intro/copyright.png` 的 4bpp 图块按
  `copyright.bin` 的 32x32 图块表拼出来（调色板 bank 0，正是
  `LoadCopyrightGraphics` 把 `sCopyright_Pal` 放到 `BG_PLT_ID(0)` 的样子），
  裁成屏幕的 240x160 RGBA 写进 `assets/boot/copyright.bin`。
- **`firered_data::boot`**：`COPYRIGHT_RGBA` + 尺寸，由 `include_bytes!` 带进来。
- **`firered_app::boot::BootScreens`**：`SetUpCopyrightScreen` 的时钟——
  `BeginNormalPaletteFade(…, 0, 16, 0, RGB_BLACK)` 16 帧淡入、停到 `case 140`、
  再 16 帧淡出（141 是等淡出走完），共 156 帧；`draw` 就是那张图 + 逐帧的调色板混合。
- **`firered_app::boot::Root`**：窗口版的主循环包一层——开机先由 `BootScreens` 占屏，
  演完把 `FireRedGame` 交给 `TitleScreen`（正是原作的 callback 链）。调试服务器与
  `--script` 那条路直接构造 `FireRedGame`，不受影响。
- **CLI**：`--screenshot --boot --frames N` 抓开机第 N 帧，供对照/回归用。

## 验收：直接对着 ROM 比像素

`scripts/boot_compare.py`（照 `title_compare.py` 的手法）：用 `/tmp/mgba-headless` +
`tools/mgba/visual.lua` 在真 ROM 上抓开机第 90、130 帧（版权页停留期内），端口用
`--boot --frames` 抓同样的帧，两边都量化到 GBA 的 5 位通道后逐像素比。

```
{"90": {"diff_px": 0}, "130": {"diff_px": 0}}
verdict: pass
```

**零像素差**。对照图在 `/tmp/boot-cmp2/cmp_boot_90.png`（左 ROM、中端口、右差异图，
差异图全黑）。

## 测试

- `boot.rs::the_copyright_screen_holds_the_rom_timeline`（新）：156 帧内每帧都在版权页，
  第 156 帧才交棒。
- `boot.rs::the_copyright_screen_draws_the_rom_picture`（新）：第 0 帧全黑（淡入起点）、
  停留期里 © 那几行确实画出来（亮像素 > 800）、淡出后又全黑。
- `firered-data/src/boot.rs::the_copyright_picture_is_the_roms_own`（新）：240x160 RGBA、
  非黑像素落在 1200..1500（实测 1342）。

## 电池

| 套件 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1243 passed / 0 failed / 5 ignored**（+2） |
| `cargo test -p firered-data --lib` | **310 passed**（+1） |
| `scripts/content_regression.py` | **35/35** |
| `scripts/playthrough_frlg.py` | **13/13** |
| `scripts/boot_compare.py` | **0 px 差（90 帧 / 130 帧）** |
| `scripts/verify_script_coverage.py` | 0 problems |

## 下一步（同一条链）

- 版权页之后照原作是 **GAME FREAK 标志**（`IntroCB_GF_OpenWindow/Star/RevealName`：
  窗口从中间张到 ±48、星与大小闪光、名字/标志的混合淡入），素材在
  `graphics/intro/game_freak/`（bg/logo/game_freak/presents/star/sparkles_*）。
- 再往后是开场电影三幕（`graphics/intro/scene_1..3`，含耿鬼/尼多力诺那场打斗）。
- 现在端口是"版权页 → 标题"，中间两段还没有；`Root` 那个 enum 就是给它们留的位置。

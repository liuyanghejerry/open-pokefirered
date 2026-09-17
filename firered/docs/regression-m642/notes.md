# M642 — 淡变的真实速率：`UpdateNormalPaletteFade` 的 BG/OBJ 交替（M640/M641 的勘误与修正）

做「队伍屏淡变」取证时量到一个更根本的东西：**原作的调色板淡变每两帧才走一步**。

## 一、原作机制（src/palette.c:393-460）

`UpdateNormalPaletteFade` 每次更新只处理**一半**调色板：

```c
if (!gPaletteFade.objPaletteToggle) { /* BG 半场：这里才检查 delayCounter */ ... BlendPalette(BG...) }
else                               { /* OBJ 半场 */ ... }
gPaletteFade.objPaletteToggle ^= 1;
if (!gPaletteFade.objPaletteToggle)   // 刚刚处理的是 OBJ ⇒ 只有这时才步进 y
    ... y += deltaY ...
```

也就是说：`y` 每**两次**更新才动一次，屏幕上的可见速率是 `deltaY` 每 **2** 帧。
`BeginNormalPaletteFade` 自己先跑一次更新（把 toggle 留在 OBJ 半场）。

M640 当时把这条算错了：按"每帧一步"实现，端口淡变是原作的**两倍快**；oracle 的
`option_menu_fade` 场景只比"某个相位的单帧"，两侧各自标定相位，所以没抓到速率差。

（勘误的勘误，docs/regression-m645：`shot` **确实**自己推进 1 帧——裸连拍三张的日志
是 f=11051/11052/11053，`shot; wait 1` 的口对就是 2 帧一组；本轮一度写成"shot 不
推进帧"是错的，已改回 M640 的原说法。）

## 二、真机证据（OPTION / 队伍两屏）

- OPTION 淡入：两张之间隔 2 帧的采样得到 y = 14, 12, 10, 8, 6, 4, 2, 0 —— 每 2 帧一步
  ⇒ deltaY 2 且半速 ✓。
- 队伍屏**出场**（`ExitPartyMenu`，`(-2, 0, 16)` ⇒ deltaY 4）：采样 (189,189,148) →
  (123,123,99) → 黑，正好是 y = 4 → 8 → ≥12，每 2 帧一步的 4 步 ⇒ deltaY 4 且半速 ✓。
- 队伍屏**进场**（`ShowPartyMenu`，`(-2, 16, 0)` ⇒ deltaY 4）采样到 y = 10, 8, 6, 4, 2, 0
  每 2 帧一步 —— 看似 deltaY 2，但那几帧正好叠着"窗口分帧装载"（同 M641 记的背包
  差异），所以进场段还不能只按 y 读数下结论；出场段是无歧义的。

## 三、端口修正

`PaletteFade` 增加 `obj_toggle`，`tick()` 按原作逐句翻译：BG 半场检查 delayCounter，
toggle 之后若回到"BG 刚处理完"的那一半才步进 `y`。于是：

- `begin(16, 0)`（OPTION/背包进场）：y = 16 → 14(第 2 帧) → 12(第 4 帧) → … 每 2 帧一步；
- `begin_with_delay(0, 16, -2)`（背包/队伍出场，deltaY 4）：每 2 帧 4 步。
- 用具名测试锁住：`fade_delays_carry_speed_and_pauses`（[0,4,4,8,8,12,12,16,16,16] 与
  delay 2 的前 8 项）、`the_palette_fade_matches_the_roms_frames`（y 与屏幕读数的对应）。

## 四、验证

- 端口 OPTION 淡入逐帧：y = 14(f0) → 12(f2) → 10(f4) → 8(f6) → … → 0(f14)，
  与真机"每 2 帧一步"一致 ✓。
- oracle `option_menu_fade`（ROM 侧 `hold A 4` + 52 帧 = y 8；端口侧按 A 后 9 帧 = 同一
  相位）**0 px** ✓；`option_menu`、`bedroom` 同批 0 px。
- `cargo test -p firered-app` 1116 通过（27 处测试夹具的等待帧数按新速率翻倍：淡变期间
  输入被吞是原作行为，不能为了过测试关掉）。
- oracle 全电池 33 场景：**30 pass + 3 个既有 needs_review**（223 / 371 / 228 px，与
  上一轮逐像素相同）；playthrough **11/11**（553 场战斗、10 次全灭）。

## 五、遗留

1. **队伍屏淡变本身还没接**（`ShowPartyMenu` / `ExitPartyMenu`，参数已量到 deltaY 4、
   出场无歧义）；进场段要和"窗口分帧装载"一起做才能完全对齐。
2. M641 里"背包进场多出 y=14/12 两帧"的差异依旧（装载状态机未建模）。
3. 队伍屏进场的窗口装载顺序（`ShowPartyMenu` 的 gMain.state 0..22）值得单独抄一遍。

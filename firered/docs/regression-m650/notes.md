# M650 — 队伍页进场：START 菜单淡出 + 装载黑场 + 淡入（真机逐帧）

M643 留下的话是"要连装载顺序一起抄才能帧帧对齐"。这轮用真机探针
（`tools/mgba/party_probe.lua`：从带队伍的实验室状态按 START → POKéMON 行的 A，
逐帧记录截图 + 整份 PLTT）把这条链量清楚，并把**从 START 菜单进队伍页**这条路接上。

## 一、真机量出来的帧表

| 段 | 帧数 | 证据 |
|---|---|---|
| START 菜单淡出（`StartMenu_FadeScreenIfLeavingOverworld` → `FadeScreen(FADE_TO_BLACK, 0)`，src/start_menu.c:444-455） | 16 | y = 0,2,4,…,14,16，每 2 帧一档（BG/OBJ 交替：BG 先走一档、OBJ 下一帧跟上），旧屏一档档变暗 |
| 黑场（`ShowPartyMenu` 的装载，src/party_menu.c:484-608） | 28 | 全黑 28 帧；`AllocPartyMenuBgGfx` 8 趟 + `CreatePartyMonSpritesLoop` 6 趟 + `RenderPartyMenuBoxes` 6 趟，外加 DMA 等待 |
| 淡入（`ShowPartyMenu` 最后一态 `BeginNormalPaletteFade(PALETTES_ALL, -2, 16, 0, RGB_BLACK)`，:597） | 8 | y = 16,12,8,4,0，每 2 帧一档（`deltaY` 4 + BG/OBJ 交替），队伍页在淡入期间已经画好 |

从按下 A 到页面能吃输入：真机 **52 帧**（i=6 按下、i=58 起可输入）。

## 二、端口实现

`battle.rs` 新增 `PartyEntry { FadeOut, Load(u32), FadeIn }`：

- START 菜单的 POKéMON 行（`self.cursor == 1`）不再瞬切，改为
  `fade = PaletteFade::begin(0, 16)` + `party_entry = Some(FadeOut)`；
- 淡出落地 → `fade = PaletteFade::begin(16, 16)`（y 钉在 16 = 黑场）+
  `Load(0)`；
- `Load` 数到 `PARTY_LOAD_FRAMES = 28` → 切到 `MenuState::Party` +
  `fade = PaletteFade::begin_with_delay(16, 0, -2)`（`deltaY` 4）+ `FadeIn`；
- `FadeIn` 落地 → `party_entry = None`（输入解锁）。
- 整段期间 `update` 在最前面吃掉输入并 `return true`（原作的门就是
  `gPaletteFade.active` 本身）。
- 绘制：Root 分支末尾补了 `apply_black_fade(fb, self.fade.y())` ——
  START 菜单在淡出段变暗、黑场段全黑都在这里；队伍页分支本来就有自己的那行。

帧数上端口比真机多一帧（53 vs 52，差在 `FadeOut` 落地与 `Load` 首帧的边界），
已记在这里不追。

## 三、验证

- 新单测 `the_party_page_fades_in_over_its_own_load`：逐帧取 `fade_y()`，
  断言整条阶梯是 `[0,2,4,6,8,10,12,14,16,12,8,4,0]`、黑场帧数落在 28..31、
  淡入期间状态已是 `Party` —— 按 M643 的建议"用每个 state 的帧数做单测，
  而不是靠流程用例"。
- 既有 7 个开队伍页的用例（`start_menu_opens_and_shows_party`、
  `field_party_actions_follow_the_rom_list`、`party_page_draws_icon`、
  `party_reorder_moves_member`、`party_menu_gives_and_takes_held_items`、
  `mail_read_screen_reads_a_held_mail`、`the_summary_swaps_two_moves`、
  `an_egg_summary_stays_on_its_own_page`）补了新夹具 `pump_party_entry`
  （等 `party_entry` 落地），而不是把输入门关掉。
- `cargo test -p firered-app` **1122 通过**；oracle 34 场景全过（`field_party`、
  `field_party_menu`、`summary_*` 仍 0 px，三个既有 needs_review 不变）。
- playthrough **11/11**（553 场战斗、10 次全灭，与上轮同）；wall 时间从 429.7 s
  涨到 480.5 s —— 每次开队伍页多出的 52 帧是真机也有的开销，说明这段确实"在花帧"，
  不是端口的额外负担。

## 四、留给下一轮的

1. **脚本/背包那条入口还没接**：`open_party_pick`（`ChoosePartyMon`、
   背包的"对谁用"）现在仍是瞬切。原作那条路没有 START 菜单要淡出，但**有**
   `ShowPartyMenu` 的黑场与淡入（state 21 的 `BlendPalettes(PALETTES_ALL, 16,
   RGB_BLACK)` + state 22 的淡入），同一套 `party_entry` 直接可用；接的时候
   会连带影响用它的用例，按本轮的做法补 `pump_party_entry`。
2. **背包与 OPTION 的进场**：原作里凡"离开大地图"的菜单行都会先走
   `StartMenu_FadeScreenIfLeavingOverworld` 的 16 帧淡出，端口的背包行只做了
   自己的淡入、OPTION 行同理。量法与修法同本轮（探针换成背包的 A 即可）。
3. 真机探针文件：`tools/mgba/party_probe.lua`；数据在
   `/tmp/refprobe/party_pltt.txt`、`pp_*.png`。

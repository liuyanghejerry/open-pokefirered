# M594 — 招牌框（signpost 石板）+ 下箭头"只在打印机停住时才有"

用户这一轮的方向：**不推剧情，先把前期剧情用到的功能特性对齐、把底层机制建好**。
M593 做掉了普通对话文本框的框体/笔位/下箭头，这一轮把同一族里剩下的两件事做掉：

1. **招牌框**：按 A 面对一块"牌子"时，原作画的是**灰色石板**（`signpost.png` +
   `stdpal_1`），不是蓝色对话框。端口之前只有一种框（M593 之后的蓝色那套）。
2. **下箭头的出现时机**：原作只在**打印机自己停住**时画箭头（`\l` 的滚动提示、
   `\p` 的翻页处）；**整条消息打完时没有箭头**（那是脚本的 `waitbuttonpress` 在等）。
   端口之前把"这一页打完了"也当成要有箭头 —— 于是每一条消息末尾都多出一个 ▼。

## 一、原作配方

### 1.1 招牌框的触发：看**面前的 metatile**，不是看脚本

`MsgSetSignpost()`（`src/script.c:279`）的调用点只有两类（`field_control_avatar.c`）：

- 按 A 面对一个 **bg event** 且**面前的 metatile 是招牌类**（`:509`
  `if (signpostType != SIGNPOST_NA) MsgSetSignpost();`）；
- 或者面前是 **POKé CENTER / MART / 靛蓝高原**的招牌 metatile（`:580-595`，脚本从
  metatile 直接选，不经过 bg event）。

`GetFacingSignpostType`（`:787-804`）就看 metatile behavior：

| behavior | 值 | 触发条件 |
|---|---|---|
| `MB_SIGNPOST` | 0x84 | 任意方向（**所有城镇/道路牌子**） |
| `MB_POKEMON_CENTER_SIGN` | 0x87 | 只在朝北 |
| `MB_POKEMART_SIGN` | 0x88 | 只在朝北 |
| `MB_INDIGO_PLATEAU_SIGN_1/2` | 0x91/0x92 | 任意方向 |

于是"电视机/NES/PC 上的 bg event"**不是**招牌（它们的 metatile 不是招牌类）——
这正好和 M593 量到的 TV 用蓝框一致；"路牌/民家牌子"是招牌 ✓。

### 1.2 招牌框的形制

`LoadSignpostWindowFrameGfx`（`src/new_menu_helpers.c:712`）把 `signpost.png`
（40x32 = 5x4 = 20 个瓦片）与 `GetTextWindowPalette(1)` = **stdpal_1** 装进
DLG 槽，`WindowFunc_DrawDialogueFrame` 的 **else 分支**（`:553-578`）负责铺：
和蓝框**唯一的差别**是收口瓦片（5/6/8/9 的 V 翻转）放在**窗口第 17 行**、
直边（10..13 的 V 翻转）放在**第 18 行**——蓝框是反过来的（`:537-544`）。

stdpal_1 的前 10 个颜色和 stdpal_0（= 端口的 `WINDOW_PALETTE`）**完全一样**
（`TEXT_COLOR_*` 同一套），只有框体用的 b/c/e/f 不同：石板是灰的
（f = 106,115,123，b/c/e = 205,205,222），蓝框是蓝的。

### 1.3 箭头只在打印机停住时

`Std_MsgboxSign`（`data/scripts/std_msgbox.inc:10`）=
`lockall / message / waitmessage / waitbuttonpress / releaseall`：文本打完
**打印机就结束了**（`RenderText` 走到结尾，不再有 WAIT 状态），框子是脚本的
`waitbuttonpress` 在举着 —— 所以**没有 ▼**。有 ▼ 的是打印机的两种停：
`RENDER_STATE_CLEAR`（`\p`，后面还有字）与 `RENDER_STATE_SCROLL_START`
（`\l` 的滚动提示），两者都走 `TextPrinterWaitWithDownArrow`（`src/text.c:550-581`）。

ROM 像素证据：`field_sign` 场景（打完之后）窗口内**一个红像素都没有**；
`field_dialogue` 场景（`\l` 停住）有 ▼。

## 二、改了什么

- **资产**：`extract_text_window` 多抽一张 `signpost.png` → `assets/text_window/
  signpost.bin`（640 字节 4bpp）+ 生成常量 `SIGNPOST_TILES`。
- **调色板**：`firered_data::text_codes::SIGNPOST_PALETTE`（stdpal_1）。
- **框体**：`draw_field_message_frame(fb, signpost)` 按变体选
  （美术 / 调色板 / 位图宽度 48 或 40 / 收口行 17 或 18）；
  **顺带修掉一个 M593 漏掉的洞**：碑文的 0/4 号瓦片有内容（角），第一版只画了
  1/2/3 与侧柱 —— 单测抓到的。
- **触发**：`FireRedGame::msg_signpost`（`sMsgIsSignpost` 的位）+ 每次按 A 时
  `self.msg_signpost = self.faced_signpost();`（`faced_signpost` 就是上表的
  `GetFacingSignpostType`，behavior 走 `map.behavior_at`）。
- **下箭头**：`Dialogue::printer_waits_with_arrow()` —— `\l` 停 / `\p` 且有下一页
  → 画箭头的相位钟与绘制都改用它；`waiting_press()`（输入语义）不动。
- **动 tile 的时钟**（oracle 抓出来的第三个问题）：`tick_tileset_anims` 原来挂在
  `update` 的自由行动分支里，**对话框一开就整块跳过** —— 也就是开着消息框时花、水
  全冻住。原作 `UpdateTilesetAnimations` 挂在大地图回调上，每帧都跑。改法：把这次
  tick 提到 `update` 开头（`tick_script_run` 之后），删掉原处那一次。证据很直白：
  `field_sign` 场景里框下那条地图带在 80 帧内**一个像素都不变**，而原作有 5 个花相位
  在动；修完 80 帧里有 16 帧与原作逐像素相同。
- **oracle 新场景 `field_sign`**（第 23 个）：ROM 从 `pallet_outdoor.ss1` 走到
  民家牌子下 (4,8)、怼墙朝北、按 A；端口 warp 同格。牌子下方那两行是地图，
  而 Pallet Town 的花是**动 tile**（General 的 Flower，周期 16 帧、5 帧一轮），
  所以这个场景抓 32 帧：前 16 帧逐帧（定下箭头的 4 个相位），后 16 帧每 16 帧一张
  （定花的相位），比较端取最好的一张（`ANIMATED_SCENES`）。

## 三、验证

- `field_sign` **0 px**（`phase_frame` 18）；`field_dialogue` 仍 **0 px**；
  全电池 **23 个场景 20 个零差异**（余下是既有的 `summary_flip` 26 px 与两条招式
  动画 223/371 px），校准 3/3，wall 140.5s。
- 内容回归 **23/23**（35.8s，`/tmp/m594-content`）；连续流程 **pass**：11/11 里程碑
  （m01–m09 + m11 + m10）、**553** 场战斗、10 次白屏、wall **425.2s**
  （`docs/regression-m594/playthrough_report.json`）。
- 单测：
  - `a_sign_gets_the_grey_plaque_frame`：真人输入走一遍 —— 站 (4,8) 朝上按 A
    → `msg_signpost` 为真、石板像素（edge 106,115,123 / fill 205,205,222）出现在
    蓝框会画蓝的位置；NPC 对话清掉这面旗。
  - `tileset_animations_tick_behind_a_message_box`：开着牌子框跑 40 帧，General 的
    508 号瓦片（花）必须变过 —— 把那次 tick 关掉即红（已实测）。
  - app **1089** / data **271**。

## 四、留着没做的（下一批前期特性）

- **metatile 招牌**（MART / CENTER 的牌子）本身还没有脚本通道：端口进商店/中心是
  手写的门逻辑，招牌文本（`EventScript_PokemartSign` / `PokecenterSign`）没接。
  M594 只把**框**按 behavior 判对了。
- **开场三屏**（操作说明 / 皮卡丘页 / Oak 讲话）：ROM 里各有自己的窗口模板
  （(0,7) 30x4、(6,3) 24x6、(6,15) 24x…）与笔位（(2,0)/(3,5)/(0,1)），
  端口的 `IntroScene` 还是一套固定布局的手绘框。
- **YES/NO 框**：端口 `draw_yes_no_window` 是手绘（0xF8F8F8 + 1px 边），原作是
  用户框型（`DrawStdFrameWithCustomTileAndPalette` + `typeN.png`）——
  battle.rs 里已经有 `draw_user_window` 的现成美术可复用。
- **地图名横幅**（进每张图都弹）没有像素级覆盖。

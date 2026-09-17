# M612 — 开场的性别问题（BOY/GIRL 窗口 + 玩家立绘）

之前的端口「从不问性别」（`SaveState::player_female` 的注释就这么写的），Oak 讲话里缺了
ROM 的那一环。这轮按 `src/oak_speech.c:1043-1100` 补上。

## 一、ROM 的样子

| 环节 | ROM |
|---|---|
| 消息 | `gOakSpeech_Text_AskPlayerGender` = "Now tell me. Are you a boy?\nOr are you a girl?"（`Task_OakSpeech_AskPlayerGender`） |
| 窗口 | `sIntro_WindowTemplates[WIN_INTRO_BOYGIRL]` = **(18,9) 9x4**，`DrawStdFrameWithCustomTileAndPalette(…, 14)` 的标准菜单框，`FillWindowPixelBuffer(PIXEL_FILL(1))` 填白 |
| 文本 | "BOY" 与 "GIRL"，FONT_NORMAL，笔位 **(8,1)** / **(8,17)**，颜色 `{1,2,3}`（白字 + 深灰影 + 浅灰影） |
| 光标 | `Menu_InitCursor(win, FONT_NORMAL, 0, 1, maxLetterHeight + 2 = 16, 2, 0)` → 标准 ▶ 放在窗口自己的 (0,1)，两行相隔 16 |
| 立绘 | `Task_OakSpeech_LoadPlayerPic` 用 `LoadTrainerPic(OBJ_EVENT_GFX_RED/LEAF, 0)` —— 这一页开始显示**玩家**立绘（在 Oak 立绘的位置） |
| 输入 | UP/DOWN 选，A 确认（写 `gSaveBlock2Ptr->playerGender`），**B 什么都不做**（`MENU_B_PRESSED` 直接 return） |

## 二、端口

- `INTRO_PAGES` 在「But first…」与「Let's begin with your name.」之间插入这一页（数组 14 → 15）。
- `IntroScene::gender_page()`（按文本判定）→ 该页画 BOY/GIRL 窗口：`battle::draw_user_window`
  画标准菜单框（palette 14 的那套），填白，两行文本用 `text_window_ink/shadow`，
  `battle::draw_menu_cursor` 放在窗口 (0,1) 起、行距 16。
- 立绘：`blit_intro_sprite` 换成 `RED_PIC` / `LEAF_PIC`（按当前选择）——两者与 Oak 立绘一样是
  64x96、同一个 (88,16) 单元；4bpp/8bpp 与调色板走 `extract_intro` 的同一路径。
- 输入：该页（且本段印完）时 UP/DOWN 只改选择、A 记下并翻页、B 无效；答案存在
  `IntroScene::player_female`，场景结束时随名字一起交回 `FireRedGame.player_female`
  （= `gSaveBlock2Ptr->playerGender`）。

## 三、验证

- 单测 `the_gender_question_answers_with_the_window`：默认 BOY；DOWN 改 GIRL 且**不翻页**；
  A 才翻页。
- 端口探针 `/tmp/fd/port_gender.py` 驱动到该页并抓图：消息、窗口（(144,72) 72x32）、
  BOY/GIRL、▶ 光标、Red 的立绘都对上；DOWN 后光标到 GIRL 行，A 之后下一页显示 Leaf 立绘。
- **没做的一步**：与真机逐像素比。这条页面的 ROM 探针一直没落到（19/20/21 次按键的
  探针分别停在「But first…」与前后的打字机上；这一段还有 Oak 立绘淡出+计时器，按键
  节奏很难一次对准）。布局全部来自源码，渲染是肉眼核对；下次接着抓真机帧补上。
- app 1108 通过 / data 271；oracle 全电池不回归。

## 四、M613 补：真机帧拿到了，逐像素比出两处差距

真机帧的拿法：从 oracle 的 `intro_oak.ss1` 出发，`hold A 4; wait 40` 每轮**存一份 savestate**
（`save` 不耗帧），再逐个 `load + wait 4 + shot` 扫一遍 —— **i27** 就是性别问题那一页
（`/tmp/fd/gshots/i27.png`），i33 起已经是命名屏。以后要加 oracle 场景，setup drive 里
`i == 29 + 27 == 56` 存一份即可。

比对结果（端口 `boy.png` vs 真机 i27，8 bit）：

| 区域 | 差异 | 结论 |
|---|---|---|
| 消息 + 窗口 + BOY/GIRL + ▶ | 位置全对 | 布局与源码一致 |
| 立绘 | —— | **修掉一处时序错**：真机在提问前 `ClearTrainerPic()`，提问这一页**没有立绘**；玩家立绘从下一句（"Let's begin with your name."）才出现。端口原来提问时就把立绘换成玩家，已改 |
| 平台那一片 | **1116 px → 修掉** | 真机在这一页的平台上显示的是**背景** (66,140,132)，端口画的是平台自己的浅绿 (206,239,222)。原因找到了：`Task_OakSpeech_FadeOutOak` 用 `CreateFadeInTask` 把 BG2-over-(BG1\|OBJ) 的 alpha 设成 `BLDALPHA_BLEND(16, 0)`（src/oak_speech.c:1620），**OBJ 权重是 0** —— 提问这一页平台不可见，玩家立绘那一页（`Task_OakSpeech_LoadPlayerPic` 另发一次 fade）才回来。端口改成提问页不画平台 |
| 窗口框 | 38 px → 6 px | 三处小差：`draw_user_window` 的中间圈颜色 168→**173**（真机 5bit 21 的展开值，168 差了一档；oracle 量化到 5bit 看不出来，8bit 才暴露）；这个窗口的 ▶ 是**干净的 1-2-3-4-5-4-3-2-1 三角**（不在窗口左缘而在窗口内 1px、往下 3 行起），不是战斗菜单那支更钝的箭头；影子是同一个三角沿两轴各挪一格 |

（同一个 i27 帧上，消息与窗口的其余差异 < 350 px，且都落在平台那一片的坐标范围内。）

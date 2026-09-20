# M846 — 图鉴登记页的三拍（`Task_DexScreen_RegisterMonToPokedex` 逐帧对齐）

## 缺口

M818 把新物种的图鉴页接上了（捕获链最后一块），但那只是"把页面摆上去"：
`docs/regression-m818/notes.md` 结尾列了原作还差的三件——**白闪**、**选择光标的
30 帧**、**紧接着自动翻到的条目页**；M819 的候选清单里记成"登记页那三笔画面
细节"。端口当时是：登记页直接出现、光标常亮、条目页要玩家自己按 A。

## ROM 的做法

新物种的页面由 `Cmd_displaydexinfo`（src/battle_script_commands.c:9662-9700）与
`Task_DexScreen_RegisterMonToPokedex`（src/pokedex_screen.c:3326-3432）两半演：

```
战斗：BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, RGB_WHITE)   ← case 0 闪白
      FreeAllWindowBuffers() + DexScreen_RegisterMonToPokedex(species)  ← case 1
图鉴：case 3  CreateCategoryListGfx(TRUE) + CreateCategoryPageSelectionCursor(0xFF)
      case 4  BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0xffff)  ← 从白里淡入
      case 5  data[0] = 30 + ListMenuAddCursorObjectInternal(光标外框)
      case 6  CreateCategoryPageSelectionCursor(cursorPos) + 每帧一次，
              data[0] 减到 0 → 取下外框 → case 7
      case 8  DexScreen_DrawMonDexPage(TRUE)   ← 条目页（除底栏外被框压住）
      case 9  data[0] = 0, data[1] = 0 并落进 case 10 的 else
      case 10 DexScreen_DexPageZoomEffectFrame(0, 0..5) 六帧，data[1] == 6 时
              清 BG0 的框 + PlayCry_NormalNoDucking(物种) → case 11
      case 11 只认 A 或 B（START 不理），按下即 DoClosePokedex 关整屏
```

两处容易漏的细节：`justRegistered == TRUE` 时**页眉只印居中分类名、不印 PAGE
计数**，**底栏只印 `{A}NEXT`**（没有 `{START}CRY`、也没有 `NEXT DATA/CANCEL`）；
而底栏窗口（window 1）是两页**共用**的，所以 `case 8` 那一帧条目页还没露面，
`{A}NEXT` 就已经换上了。

## 实测（真机逐帧）

驱动器：`tools/mgba/dex_registration_capture.lua`（新）。图鉴页只在"抓到没见过的
物种"之后出现，所以驱动得把 ROM 送进一场野生战：从视觉 oracle 的 `mail_text.ss1`
（研究所里、队伍有一只 Lv6）五下 B 回到地面 → 补图鉴旗标与 99 个精灵球
（口袋在 SaveBlock1 + 0x430，数量按 `gSaveBlock2Ptr->encryptionKey` 异或，
src/load_save.c:274）→ `stamp_warp` 让研究所出口垫子落到 1 号道路 (18,12)
（草从 (18,13) 开始）→ 进草直到遇到 Lv4 波波 → 战斗菜单 BAG → 三次 RIGHT 到
精灵球口袋 → 第八个球抓到（本驱动的固定序列）。脚本先跑一遍 **probe** 找"整个
调色板全白"的那段（图鉴屏自己的装载），第二遍用同样的输入重放（同一存档 +
同样输入 = 逐帧确定）并抓 [t0−2, t0+110] 的每一帧。

本次抓取的**绝对帧**（对齐点是"页面自己的颜色到位"那一帧，`page0 = 39861`）。
下表右列是端口钟上的 `t = 绝对帧 − 39809`：ROM 的 39809 那一帧只是"起淡"
（还没变色，与 39810 逐像素相同），端口的 `t = 0` 就是它。

| 绝对帧 | 端口 `t` | 画面 | 出处 |
|---|---|---|---|
| 39810..39825 | 1..16 | 闪白 16 步（每帧 1 档，第 16 步全白；第 0 帧只是"起淡"） | `case 0` |
| 39826..39846 | 17..37 | 全白 21 帧（图鉴屏自己装载） | `DexScreen_LoadResources` |
| 39847..39860 | 38..51 | 从白里淡入，**14 帧**可见步（y 14→1；y 16/15 还在白里） | `case 4` |
| **39861** | **52** | **页面自己的颜色到位** | `case 4` 结束 |
| 39861..39877 | 52..68 | 光标停在新那一格，**17 帧** | `case 5/6` 的 30 帧（头 13 帧压在淡入里） |
| 39891 | 82 | **`{A}NEXT` 换上**（条目页那一帧，其余还在框下） | `case 8` |
| 39892 | 83 | 空转（`data[0]=0/data[1]=0` 与 fallthrough 的 `data[0]--`） | `case 9` |
| 39893..39898 | 84..89 | 面板从名牌里长出来，**六帧** scale 0..5 | `case 10` |
| 39899 | 90 | 框清掉、条目页露面、放叫声 | `case 10` 尾 |
| 39900+ | 91+ | 认 A/B（按一次关整屏） | `case 11` |

probe 报的 `t0 = 39810`（两遍一致）就是上表第一行；抓取窗口是 `[t0−2, t0+110]`。

细节读数：

- **白闪**：全白那段 21 帧（39826–39846）；它的**最后一帧到页面自己颜色**
  （39861）**15 帧**，两边一致。ROM 的第一帧全白（39825）其实还留着 6952 个
  非白像素——图鉴屏已经开始往窗口里写了（它是在"调色板在淡、屏幕在被写"的
  中间状态上抓到的），端口把画面当整体混，所以那一段读成 22 帧；这一项只报
  不算过（见下）。
- **光标相位**：ROM 的脉冲颜色在 t 53 / 57 / 61 / 65 各换一次，配
  `sDexScreen_CategoryCursorPals` 的表就是 palIdx **3 → 0 → 1 → 2 → 3**：
  页面回来的那一刻计时器已在 15（pair 3），之后每 4 帧一档，到 `case 6` 取下
  外框后**停在 pair 3**（调色板最后一次写入留在那儿，外框没了、底色还是它）。
- **缩放几何**：`DexScreen_DexPageZoomEffectFrame` 左缘 = 名牌格 − 2·scale、
  上缘 = 名牌格 − scale、宽 6 + 4·scale、高 3 + 2·scale，四周按屏幕夹住。一格
  的页面（名牌在 (11,11)）实测左缘六帧 = **11, 9, 7, 5, 3, 1 格**（每帧 16 px）。
- **底栏共用**：`{A}NEXT` 在 t 82 就上屏，比缩放早两帧。
- **声音**：全段只有一处分：`case 10` 尾（t 90）的 `PlayCry_NormalNoDucking`。

## 落地（端口）

- **`battle.rs::DexRegistration`**（新）：上面的钟（`WHITE_OUT 16`、
  `WHITE_HOLD 21`、`FADE_IN 14`、`CURSOR_VISIBLE 17`、`ZOOM 6`，以及
  `PAGE_AT 38` / `FADE_IN_END 52` / `CURSOR_END 69` / `MON_PAGE_AT 82` /
  `ZOOM_AT 84` / `CRY_AT 90`）。`white()` 给出每帧的白混合系数、
  `cursor_pal()` 给出脉冲档位（含"取下外框后停在 3"）、`zoom()` 给出六档缩放、
  `ready()` 从 `CRY_AT + 1` 起认按键——原作的 `JOY_NEW` 只看它跑的那一帧的
  边沿，所以条目页露面的那一帧也吞按键。
- **`StartMenu::dex_registration`**：登记态。`update` 里新加一条带守卫的分支，
  在自己的钟上走帧：`ready()` 之前**所有按键都吞**（A/B/START），之后 **A 或 B
  ⇒ 关掉整个菜单**（不像普通栖息地页那样 B 回目录）。`CRY_AT` 那一帧发
  `SfxBus::cry`（`PlayCry_NormalNoDucking`）。
- **`draw_dex_registration`**（新）：按钟画四张图——淡入起的栖息地页（`show_cursor`
  从 `FADE_IN_END` 起、`outline` 只在 `cursor_up()` 的 17 帧里）、`case 8` 那一帧
  换上的底栏、六帧缩放框、`CRY_AT` 起的条目页。外加 `blend_toward_white`（把
  整帧往 `RGB_WHITE` 按 5 位混合搬，ROM 混的是调色板、端口画面已经画成像素）。
- **`draw_dex_page_zoom`**（新）：`DexScreen_DexPageZoomEffectFrame` 的几何，照
  decomp 逐行（4/5/6/7/8/9/10/11 与 1/2 的瓦片、H 翻的右/下边、内部中缝）。
  条目页自己那一块 `draw_dex_mon_page` 里的面板正是 scale = 6 的同一张。
- **`DexCategoryPage::just_registered` / `outline`**：登记页的页眉**居中分类名、
  不印 PAGE 计数、底栏不印字**；外框与"选中格的颜色"拆成两个字段（ROM 取外框后
  颜色留着）。`draw_dex_mon_page` 多两个参数：`header`（页眉那行不是本页的，
  登记页从栖息地页带过来的是分类名）与 `just_registered`（底栏只印 `{A}NEXT`）。
- **`game.rs::open_dex_entry`**：从"直接摆页面"改成把 `DexRegistration` 立起来
  （t = 0），其余照 M818（关掉后接起名/回野外）。

## 与 ROM 逐帧比（`scripts/dex_registration_compare.py`）

脚本自己跑一遍真机抓取（probe + capture，共 ~80k 帧，11 秒），再把端口的
`dex_registration_frame_dump`（`#[ignore]`，PIDGEY 是图鉴里唯一见过的物种 =
ROM 那一页的同一布局）逐帧比：

| 项 | ROM | 端口 |
|---|---|---|
| `white_to_page`（全白末帧 → 页面自己颜色） | 15 | 15 |
| `fade_in`（淡入可见步） | 14 | 14 |
| `cursor`（光标可见帧） | 17 | 17 |
| `page_to_zoom`（页面 → 第一档缩放） | 33 | 33 |
| `zoom`（缩放帧） | 5 | 5 |
| `white_run`（全白帧数，**只报不算**） | 21 | 22 |
| 缩放左缘（格） | 11, 9, 7, 5, 3, 1 | 11, 9, 7, 5, 3, 1 |
| 页面帧 t 52..90 逐像素（5 位量化） | — | **39 帧全 0 px** |

`page_to_zoom` 与 `zoom` 两个计数都比"表里的 32 / 6"少一，是因为分类器按
"分界线那一行有没有非场地色"判缩放：scale 0 的框正好等于名牌的 8×5 格、落在
扫描列之外，于是它算进"页面"，两边同样算进 ✓（两边一致才有意义）。

## 测试

- `battle::tests569errata::dex_registration_runs_the_roms_beats`（新）：整个钟
  的白系数曲线（0, 1..16, 21 帧 16, 14..1, 0）、光标的 17 帧与脉冲档位
  `[3,0,0,0,0,1,1,1,1,2,2,2,2,3,3,3,3,3]`、六档缩放、`ready()` 的边界。
- `battle::tests569errata::the_registration_zoom_grows_out_of_the_name_plate`
  （新）：一格页面下六帧缩放框的左缘 = 11, 9, 7, 5, 3, 1 格（左缘每帧 2 格）。
- `game::tests::the_registration_page_plays_its_beats_on_the_field`（新）：在
  Route 1 上真抓一只 RATTATA（M818 那条链），然后一帧一帧走完登记页——白闪
  段不是全白、全白段整屏 `(255,255,255)`、页面自己颜色从 t=52 起、页眉居中且
  右上角没有 PAGE 计数、t=82 底栏换上、缩放框左缘单调左移、t=90 条目页 + 叫声
  进 sfx 总线 + 底栏左侧没有 CRY 字样、**t<90 的每一帧都按 A/B/START 而页面
  不动**、最后按一次 A 关掉页面。
- `game::tests::dex_registration_frame_dump`（新，`#[ignore]`）：上面那张表的
  端口帧转储（`/tmp/m846/port_*.rgba`）。
- `game::tests::the_catch_asks_for_a_nickname_in_the_battle`（M818，改）：
  `close_dex_page` 改成"每帧按一次 B"（登记页要 91 帧才认按键，原来的 40 次
  按不完）。

## 电池

| 套件 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1263 passed / 0 failed / 7 ignored**（+3 测试、+1 ignored） |
| `cargo test -p firered-data --lib` | **310 passed** |
| `python3 scripts/boot_compare.py --output /tmp/boot-cmp-m846` | 54 帧全 0，`verdict: pass` |
| `python3 scripts/content_regression.py` | **35/35** |
| `python3 scripts/level_up_compare.py --output /tmp/level-up-cmp-m846` | flash 29 px / 83736（M845 的旧账，全在 L+22）、box 0/0，`verdict: pass` |
| `python3 scripts/dex_registration_compare.py --output /tmp/m846` | 五项拍子全等、缩放左缘全等、页面 39 帧 **0 px**，`verdict: pass` |
| `python3 scripts/playthrough_frlg.py` | **13/13**（504.9 s，467 场战斗 / 6 次全灭重来；M845 是 507.2 s，登记页每只新物种多 ~91 帧） |
| `python3 scripts/verify_script_coverage.py` | 0 problems |
| `python3 scripts/verify_story_text.py` | 191 行 0 diff |

## 取舍与已知差异

- **场景底色不同**：原作的白闪底下是**战斗**（`displaydexinfo` 在战斗脚本里），
  端口是捕获结束后交还的**野外**——M818 起就是这样（登记页由场地层的菜单画）。
  所以闪白/淡入那几帧没法逐像素比，比的是帧数、对齐点与页面自己的画面（t 52
  之后两边都由页面盖满，逐像素 0）。
- **全白段差一帧**：ROM 的全白段第一帧还带着 6952 个"图鉴屏已经在写窗口"的
  非白像素（见上），端口的整帧混合没有这个中间态，所以读 22 帧而不是 21。这一
  项只报不算。
- **`case 5` 的 30 帧被淡入吃掉 13 帧**：ROM 的 `CB2_PokedexScreen` 在
  `!gPaletteFade.active || IsDma3ManagerBusyWithBgCopy()` 时都跑任务，图鉴屏
  自己的 DMA 拷贝正好把光标那 30 帧的头一截放进了淡入里；端口按**看得见的**
  17 帧建模（脉冲档位也照实测：回来那一刻已在 pair 3）。
- **`case 8` 到 `case 10` 之间的 13 帧**：实测 `{A}NEXT` 在光标外框取下的 13
  帧之后才上屏（条目页自己的窗口拷贝/DMA 落地的先后），端口按实测把
  `MON_PAGE_AT` 定成 82、`ZOOM_AT` 84，而不是按"state 接着 state"排出来的
  1 帧。
- **关闭那一段**：ROM 按 A/B 后 `DoClosePokedex` 先闪黑再回战斗（抓取里
  39910..39920 是那 14 帧黑），端口的关闭交给自己那套战斗→场地的淡入（M818
  的既有取舍），本轮没动。
- **START**：原作的 `case 11` 不读 START（普通条目页的 START 是重放叫声），
  端口在登记页同样不接。

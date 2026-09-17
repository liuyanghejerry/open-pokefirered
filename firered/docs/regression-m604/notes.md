# M604 — 皮卡丘页的 sprite 动画引擎与三个渲染根因

本轮把「sprite 动画」做成可复用的底层机制（不再是一帧一帧手摆），并在真机像素上
把皮卡丘页对齐到 0 px（sprite 区域）。

## 一、`AnimCmd` 引擎（新机制）

| 文件 | 内容 |
|---|---|
| `crates/firered-data/src/sprite_anims.rs` | ROM 的 `union AnimCmd` 命令表：`Frame{image,duration}` / `Jump{target}` / `End`，外加三条皮卡丘表（`sPikachuIntro_PikachuBody_Anim` 等，oak_speech.c:479-523 原样抄录） |
| `crates/firered-app/src/sprite_anim.rs` | 状态机 `SpriteAnim`：`BeginAnim`（sprite.c:905）/`ContinueAnim`（:939）的忠实移植 —— 进表时 `delay = duration - 1`，每帧先扣 `delay`，扣到 0 才 `cmd_index++` 并按类型执行；`JUMP` 在同一拍里改指针并**立刻**套用目标帧（sprite.c:996），`END` 退回上一帧并置 `animEnded` |

语义要点（都写进了单测）：

- 一帧显示**恰好 `duration` 拍**（首拍 `BeginAnim`，之后 `duration-1` 拍递减，再下一拍才推进）。
- 耳朵周期 612 拍（6×60 静 → 8/0/8 各 12 → 3×60 静 → 8/0/8 各 12），眼睛 528 拍（5×60 → 8/0/8 → 3×60 → 8/0/8），身体 60 拍（0/16 各 30）。
- 第 15/14 条是 `JUMP`：它不占显示拍，等价于「下一周期从第 0 条起」。

`IntroScene` 里三个 `SpriteAnim` + 一个 `pika_frames` 计数器（皮卡丘区第一页进入时起
算，与 ROM 的 `CreatePikachuOrPlatformSprites` 同拍），调试协议 `intro` 段现在带
`pika_frames` / `pika_body` / `pika_ears` / `pika_eyes`，供探针与 oracle 相位停靠。

**`SpriteCB_Pikachu`（oak_speech.c:1899）**：耳朵/眼睛的 `y2` 每帧抄身体的
`animCmdIndex`，而 `y2` 在 OAM 里是**整像素**（sprite.c:346）——所以身体一动，耳朵和
眼睛跟着下沉 1 px。身体第二帧本身就是第一帧下移 1 px 的图（实测 941/992 像素吻合）。

## 二、三个根因（都是真机像素比出来的）

1. **颜色展开**（`convert.py`）：`oak_speech` 的 PNG 调色板是 `v*255/31` 截断写的，
   而 GBA 存 5 bit、模拟器按 `(v5<<3)|(v5>>2)` 展开 —— 例如皮卡丘的灰 205 在真机上是
   **206**，深灰 106 是 **107**。`extract_intro` / `extract_intro_more` 现在都过一遍
   `gba8()`（与 `extract_ball_frames`/`extract_summary` 同一做法）。这笔差异 oracle
   看不见（比较前会量化到 5 bit），只有 8 bit 逐像素比才暴露。
2. **帧起点按瓦片网格算**：sheet 是 `gbagfx` 的行优先栅格，帧原点 =
   `(tile*8) % sheet_w` 与 `(tile*8) / sheet_w * 8` —— **两处都容易错**：
   行偏移漏乘 8（读成第 4 行而不是第 32 行），以及把**帧宽**当成行距（眼睛 sheet 是
   32 宽、帧是 16 宽，两帧并排，用 16 当 stride 会把下半帧读成别的像素）。
3. **画序与透明**：
   - 顶部条在 BG0（priority 0），皮卡丘是 OBJ priority 0 —— 平手时 GBA 让 OBJ 压在上面，
     所以**先画条、后画 sprite**（原来后画条，把耳朵盖住了）。
   - 文本框 `FillWindowPixelBuffer(…, PIXEL_FILL(0))` 填的是**调色板 0 号**，BG 层的
     0 号是透明 —— 框内看到的是 BG1 的画（`pika_bg` 自己就带边框和那层淡纹），
     不是一块平白。原来的 (247,255,255) 实心填充就是照稳态帧抄的颜色。
   - 第 1 页的顶条只有 `gText_ABUTTONNext`（"ⒶNEXT"），2/3 页才是 "ⒶNEXT ⒷBACK"。

## 三、验证

真机侧：`/tmp/fd/probe_pages.txt`（setup 同款 drive，每轮一次 `shot`，i=7/8/9 落在皮卡丘
三页）抓到 `i07.png`（第 1 页，稳态，相位 body=16/ears=0/eyes=0）。

端口侧：`/tmp/fd/port_pika3.py` 驱动到 `intro.page == 7`，按一次 A 跳完打字机，随后每帧
`capture_frame`，元数据带相位。

| 区域 | 修前 | 修后 |
|---|---|---|
| sprite 区 (0,0)-(32,32) | 502 px（换帧起点后 387 px） | **0 px** |
| 顶条 (40,0)-(240,16) | 360 px | 102 px（小字号字形细节） |
| 框内 (8,32)-(232,152) | 9453 px | 7017 px（打字机分页模型，见下） |

单测：`crates/firered-app/src/sprite_anim.rs`（6 条，含三条皮卡丘表的时间轴）、
`the_pikachu_pieces_land_on_their_tables_frames`（按 sheet 逐像素回读整块 sprite，
帧原点或 ride 写错就红）、`the_pikachu_box_shows_the_page_art_through_it`（框内必须是
BG1 的画）。

## 四、还没做的（下一轮）

- **打字机分页模型**：ROM 在每处 `\p` 停车等 A（`TextPrinterWaitWithDownArrow`），端口
  现在的 `revealed` 是**整页**字符数、会自己往下印 —— 所以 A 一按就跳到最后一个子页
  （框内 7017 px 主要来自这里：真机停在第 1 子页）。修法：`revealed` 改成**子页内**计数，
  A 只在「印完当前子页且还有下一子页」时推进一格。
- **皮卡丘页的闪烁箭头**：`CreateTextCursorSprite(0, 226, 145, 0, 0)`
  （oak_speech.c:968）—— 精灵版下箭头（与野外框同一张 `down_arrows`，4 相位每 8 帧），
  端口还没画（真机约 25 px 红箭头）。
- **页面淡入淡出**：进第 1 页 `BeginNormalPaletteFade(PALETTES_ALL, 2, 16, 0, 0)`；
  翻页是 BLDCNT `TGT1_BG0|alpha|TGT2_BG1` 的交叉淡化（`tBlendTarget` 每帧 ±2，进出各 8 帧）。
- oracle 场景 `intro_pikachu`（依赖上面两项：需要端口能停在「第 1 子页印完」这个状态）。

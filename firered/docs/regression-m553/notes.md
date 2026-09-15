# M553：控制码清零 —— `{FONT}`/`{RESET_FONT}`、BGM 暂停/续播、`{PALETTE}` 归位

M552 的表里还剩 5 条"解析并携带"：`FONT`/`RESET_FONT`、`PAUSE_MUSIC`/
`RESUME_MUSIC`、`PALETTE`。这一轮全清：三档计数 **Done 21 / Partial 0 /
Noop 1 / Na 2**。

## 1. `{FONT id}` / `{RESET_FONT}` —— 文本真的能切字体

- **原作**：`case EXT_CTRL_CODE_FONT: subStruct->glyphId = 参数`（src/text.c:702-705）
  —— 换的是**打印机当前的字体**，之后的字形、宽度、行高都按那套字体取；
  `{RESET_FONT}`（:706-707）回到窗口自己的字体。字体 id 见 charmap：
  `FONT_SMALL = FC 06 00`、`FONT_NORMAL_COPY_1 = FC 06 01`、`FONT_NORMAL = FC 06 02`、
  `FONT_NORMAL_COPY_2 = FC 06 03`、`FONT_MALE = FC 06 04`、`FONT_FEMALE = FC 06 05`。
- **端口**：对话盒的打印路径现在带一个字体状态。`{FONT_SMALL}`（id 0）之后：
  - 字形取 `SmallFont`（8×16 格，`SMALL_GLYPH_W/H`）；
  - 笔位按 `SmallFont::width` 推进、**间距 0**（原作的
    `gFonts[FONT_SMALL].letterSpacing = 0`，new_menu_helpers.c:63-71）；
  - 换回大字体用 `{RESET_FONT}` 或 `{FONT 2}` 一类：`LatinFont`（10px 格、
    letterSpacing 1，`new_menu_helpers.c:82-88`）。
  - 同族的 `FONT_NORMAL_COPY_1/2`、`FONT_MALE/FEMALE`（id 1..5）**仍是同一套
    拉丁美术**（M551 验过 `latin_normal/male/female.png` 逐字节同 SHA、
    宽度表全等），所以切了看不见——这不是偷懒，是原作英文版的事实。
- **行高**：端口对话盒的行距是它自己的 16px 字形格（M550 记过；原作的 14/13 是
  它自己字模的 `maxLetterHeight`），切字体只改**字形与笔位推进**。
- **真实屏上无可见变化**：端口对话文本里没有 `{FONT_*}` 用法（`{FONT_SMALL}`
  的 4 处在游戏城那几屏与商店的 "IN BAG:" 条，都是各自渲染器直接调
  `draw_text_small`），所以这条的验收靠单测与下表。

## 2. `{PAUSE_MUSIC}` / `{RESUME_MUSIC}` —— BGM 停在原地、从原地续

- **原作**：`case EXT_CTRL_CODE_PAUSE_MUSIC: m4aMPlayStop(&gMPlayInfo_BGM)`
  （src/text.c:751-753）、`RESUME_MUSIC: m4aMPlayContinue(&gMPlayInfo_BGM)`
  （:754-756）——播放器停下、**歌曲还在**，续播从那句接着放。
- **端口**：`SfxBus::pause_bgm()` / `resume_bgm()`：
  - 暂停记一条 `bgm-pause`（事件名 = **被停的那首歌**），恢复记 `bgm-resume`；
  - `music_paused()` 查询；重复调用各自空操作（`m4aMPlayStop` 对已停的播放器
    没有额外效果）；
  - 新的 `PlayBGM` 清掉暂停（`MPlayStart` 在同一播放器上换歌）。
  - `--features audio` 关掉时同样可测：事件进总线即可，不必真出声。
- **端到端**：徽章台词那一页里 `{PAUSE_MUSIC}` 真把 BGM 停了（日志里
  `bgm-pause`），而它后面的 `{RESUME_MUSIC}` **在原作里就是空操作**——
  `{PLAY_BGM}{MUS_OBTAIN_BADGE}` 已经把徽章曲放在同一个播放器上，`m4aMPlayContinue`
  没有"停着的歌"可续。端口照做，测试里把这一点写明。

## 3. `{PALETTE}` 归位为 `Status::Noop`

原作 `case EXT_CTRL_CODE_PALETTE: textPrinter->printerTemplate.currentChar++;
return RENDER_REPEAT;`（src/text.c:699-701）——**读了参数就扔**，这是它的全部
行为（RSE 时代用它选窗口调色板，FRLG 里没有实现）。端口一模一样：解析、携带、
不作用。表里为此新增 `Status::Noop` 一档（"原作自己就是空操作"），
想改文字底色要用 `{HIGHLIGHT}`（M552 已生效）。

## 4. 三档（现在是四档）计数

| | 条数 | 是哪几条 |
|---|---|---|
| ✅ `Done` | **21** | COLOR / HIGHLIGHT / SHADOW / COLOR_HIGHLIGHT_SHADOW / FONT / RESET_FONT / PAUSE / PAUSE_UNTIL_PRESS / WAIT_SE / PLAY_BGM / ESCAPE / SHIFT_RIGHT / SHIFT_DOWN / FILL_WINDOW / PLAY_SE / CLEAR / SKIP / CLEAR_TO / MIN_LETTER_SPACING / PAUSE_MUSIC / RESUME_MUSIC |
| ⏳ `Partial` | **0** | ——（M551 表里那 15 条到这一轮清零） |
| ⚪ `Noop` | 1 | PALETTE（原作自己丢参数，:699-701） |
| ❌ `Na` | 2 | JPN / ENG（端口只有一套字宽） |

`the_control_code_table_covers_the_decomp` 把这四个计数钉死。

## 5. 测试

- `pausing_the_bgm_stops_the_song_in_place`（sfx）：暂停→`music_paused()`→续播→
  重复调用为空→新 `PlayBGM` 清暂停；日志里两条事件分别带 `bgm-pause`/`bgm-resume`
  与歌名。**撤销即红**：把 `pause_bgm` 改成不动状态、或让 `bgm()` 不清暂停，即 FAILED。
- `the_badge_text_fires_its_fanfare`（app，端到端）：徽章台词那一页按一次 A，
  日志里出现 `bgm-pause`，且之后播放器不再处于暂停（fanfare 接管）——
  顺便把"原作里 `{RESUME_MUSIC}` 是空操作"写成断言。
- `the_font_code_switches_the_glyph_set`（app）：`WELCOME` 与
  `{FONT_SMALL}WELCOME` 的最后一列墨迹相差 8px 以上、`{RESET_FONT}` 又拉回来。
  **撤销即红**：把 `small_font` 的分支去掉（永远走 `LatinFont`）即 FAILED。
- data：全表四档计数（21/0/1/2）。

## 6. 证据帧（`docs/regression-m553/`）

`shots.py` 两个真实对话屏（Pallet 的 sign lady、自家门牌），`before/` 是 M552 末
（`3650955`）的二进制跑同一脚本——**两帧应当逐像素相同**：

| 帧 | 修前 | 修后 |
|---|---|---|
| `1-lady` | 红字对话 | 同（本轮不碰 NPC 颜色） |
| `2-sign` | 深灰招牌 | 同 |

`compare.py` 打印 0 差值即为验收：本轮的改动（字体切换、BGM 暂停、PALETTE 归位）
在端口的真实屏上都没有可见表现——对话文本里没有 `{FONT_*}`、BGM 是音频、
`{PALETTE}` 原作就没作用。可见表现由单测覆盖（见上）。

## 7. 仍未做

- `gSpecialVar_TextColor`（脚本 `textcolor N` 命令，src/scrcmd.c:1258-1263 写它、
  `field_specials.c:1551-1554` 读它）：端口的脚本管线（converter → 地图脚本 JSON）
  没有这条命令的通道，且**端口数据里没有任何脚本用它**（data/**/*.inc 里
  `textcolor` 0 处），所以留着；要接得先给转换器加一条脚本命令。
- 命名键盘仍没有键位美术（端口是字符网格，列位已按 `sPageColumnXPos`）。
- 其余既有缺口照旧：`AI_CheckViability` 余下的 52 个入口、双打敌方用道具、
  `hpNumbersNoBars`。

## 8. 回归

- `cargo test -p firered-data` **239**、`-p firered-app` **877**
  （M552 末 875 + 2 条本轮）、`--features audio` 见 PROGRESS；
- visual oracle 十九场景 / 校准、内容回归 13/13、playthrough m01–m05
  （结果见 `../PROGRESS.md` 的 M553 条目）。

# M549：缺失的撇号 `'` 字形——根因在 charmap 读取器

跨屏问题：游戏里大量英文文本带 ASCII 撇号（`It's`、`STARYU's`…），端口一直
画不出来（多个里程碑的 notes 都记过"新页的撇号仍不显示"）。这一轮从
`charmap.txt` 一路查到底，结论是**抽取器的 charmap 解析**吃掉了两个条目，
字形、宽度、字模都没有问题。

## 1. 根因链（charmap → 抽取 → 生成的 Rust 表 → 渲染）

原作 `charmap.txt` 里撇号是**转义形式**的一个条目：

```
'\''        = B4      @ 第 87 行
'’'         = B4      @ 第 82 行（同一个码：ASCII 撇号就是弯引号字形）
```

`convert.py` 的 `extract_font()` 读 charmap 时先按 `=` 切行、再剥引号：

```python
ch, code = (s.strip() for s in line.split("=", 1))
if len(ch) >= 3 and ch[0] == "'" and ch[-1] == "'":
    ch = ch[1:-1]
if len(ch) == 1:            # ← 这一关过不去
    charmap[ch] = int(code, 16)
```

- `'\''` 剥完引号是 `\'`（2 个字符）⇒ `len(ch) == 1` 不成立 ⇒ **整条丢掉**；
- 同一段代码还有第二个受害者：`'='        = 35`（第 47 行）的键本身就是
  分隔符，`split("=", 1)` 在引号**内部**切开，键变成 `'`、值变成
  `'         = 35` ⇒ 同样丢掉。

于是 `charmap.json` 里没有 `'`，生成的 `font_gen.rs` 里就是：

```rust
b'\'' => None,      // 未映射 ⇒ 渲染时 pen_x += 8，画一个空白格
b'='  => None,
```

字形本身一直都在：`latin_normal.bin` 的 0xB4 格有真笔画（顶部 0..4 行的一撇，
shade 1/2），`latin_widths.bin[0xB4] = 3`；小字体 `latin_small.bin` 同一码也
有笔画、`small_widths.bin[0xB4] = 5`。**不是字模缺、不是宽度表缺、是映射缺。**

## 2. 修法

`convert.py` 改成先把引号键从行首整个取下（含转义），再读码——与原作自己的
扫描器一致；只还原能拼出键的三种转义（`\'`、`\"`、`\\`），`\n`/`\p`/`\l`
这类控制转义仍保持两字符、照旧被单字符判定丢掉：

```python
m = re.match(r"^'((?:\\.|[^'\\])*)'\s*=\s*([0-9A-Fa-f]+)", line) or re.match(...)
ch = re.sub(r"\\([\\'\"])", r"\1", m.group(1))
```

重新抽取（只跑 `extract_font` + `write_font_gen`，其余资产逐字节未动）：

| 文件 | 变化 |
|---|---|
| `assets/font/charmap.json` | `+ "'": 180`、`+ "=": 53` |
| `crates/firered-data/src/font_gen.rs` | `b'\'' => Some(180)`、`b'=' => Some(53)`，`CHAR_TO_CODE` 同步两条 |

`charmap.json` 少了这两个键时，**所有**字体路径都取不到字形：战斗中走
`SmallFont::code_char`、野外走 `LatinFont`，两条路都会 `None`。

## 3. 顺带查清：ASCII 标点里还有哪些是真缺

把 ASCII 标点逐个过一遍（`ascii_to_code` 修好之后）：

- **有字形**：`! $ % & ' ( ) + , - . / : ; < = > ?`（16 个）
- **原作 charmap 里根本没有对应条目**：`" # * @ [ \ ] ^ _ \` { | } ~`（14 个）

后者不是端口漏抽——`charmap.txt` 里确实没有这些行：原作**双引号写的是弯引号
`“`/`”`**（B1/B2），其余字符游戏里从不打印（`_`、`{`、`}` 只出现在
`{STR_VAR_1}` 这类占位符里，端口在 `GameText::new` 里就剥掉了）。所以正确
做法是把"未映射集合"钉成集合，而不是给它们编字形。

## 4. 顺带修掉的同类：对话盒把 char 截成 u8

查撇号时把对话盒的字形查找也看了一遍：野生对话盒四处写的是
`LatinFont::code(ch as u8)`——`char` 截断成 `u8`（其余所有路径都走 `code_char`）。
撇号是 ASCII，截断不影响它（它缺的是第 1、2 节那条映射）；**charmap 里的非 ASCII
字形**则全被切坏：

| 字符 | `as u8` | 修前后果 | 语料里的数量 |
|---|---|---|---|
| `é` (U+00E9) | 0xE9 | 未映射 ⇒ 空白格（`POKéMON` → `POK MON`）| 517 |
| `…` (U+2026) | 0x26 = `&` | **画出和号**（`…Okay!` → `&Okay!`）| 335 |
| `“ ”` (U+201C/1D) | 0x1C/1D | 未映射 ⇒ 空白格 | 18 |

四处都改成 `code_char`：`clip_to_window_line`（宽度累加）、`line_px`（对话行像素
宽）、`draw_dialogue`（对话盒正文）、`draw_latin_text`（对话盒与 YES/NO 行共用的
一行打印）。`é` 一项就压着 **360 个文本**（对话里写 `POKéMON` 的那些），`…` 更
糟——不是空白而是**另一个字**。

## 5. 证据帧（前 / 后）

`shots.py` 一趟驱动三个屏，`--out before/` 用**修前**的二进制（`git checkout`
回 `font_gen.rs` + `game.rs` 再 build）跑同一条流程，前后可直接叠着看：

| 屏 | 修前 | 修后 |
|---|---|---|
| `1-battle`：`STARYU's SUPER POTION / restored health!`（小字体） | `before/1-battle.png` 里 `STARYU s`（撇号位是空格） | 撇号画出（`1-battle.png`） |
| `2-nes`：卧室 NES 第二页 `…Okay! / It's time to go!`（正体） | `before/2-nes.png`：`&Okay!` / `It s time to go!` | `…Okay!` / `It's time to go!` |
| `3-lab`：大木研究所招牌 `OAK POKéMON RESEARCH LAB`（正体，`é`） | `before/3-lab.png`：`OAK POK MON RESEARCH LAB` | `OAK POKéMON RESEARCH LAB` |

同名文件在 `before/` 下是修前、在本目录是修后（同一脚本、同一帧）。
`compare.py` 生成并排对照图 `side-by-side.png` 并打印三屏文字区的差值像素数。

## 6. 验证

- `cargo test -p firered-data`：**233**（229 + 4 条新单测）、
  `cargo test -p firered-app`：**861**（`--features audio` 时 869）；
- 新单测：
  - `apostrophe_and_equals_map_to_the_charmap_codes` —— `'`→0xB4、`=`→0x35，
    两套字体、`code`/`code_char` 两条路都钉；
  - `apostrophe_has_ink_and_the_games_widths` —— 字形非空（只数 shade 1/2 的
    笔画，shade 3 是美术的白底）+ 宽度与原作宽度表一致（正体 3 / 小字体 5 /
    `=` 8），并钉住"撇号在字格顶部、逗号在基线"的区别；
  - `unmapped_ascii_is_exactly_the_charmaps_own_gap` —— 未映射 ASCII 集合
    恰好是原作 charmap 没有的那 14 个；
  - `every_dialogue_character_has_a_glyph` —— **整条对话语料**（全部地图的
    NPC/告示 text + `story_text` 分支行，>1000 条）每个可见字符都要有字形。
    把 `font_gen.rs` 回退到 M548 时它报 `no glyph for {'\'': 790}`——这张网
    咬得住这次修的正是那 790 处。
- visual oracle（`--output /tmp/m549-vo`）：**十九场景全部 pass**——十八个 **0px** +
  `summary_flip` **26px = 0.0677%**（与其排除带），校准 **3/3**
  （`rom_self_zero` / `ours_self_zero` / `injection_detected` 全 true）；
  与本轮之前**逐场景完全一致**：这十九屏没有开着的对话盒，所以字形修复不动它们
  （也说明对话盒那几屏此前本来就与真机不同，只是没有场景钉住）。
- 内容回归（`--output /tmp/m549-content`）：**13/13 pass**；
  playthrough（`--output /tmp/m549-play`）：**m01–m05 全过**
  （`{"status": "pass", "reached": [m01…m05]}`）。

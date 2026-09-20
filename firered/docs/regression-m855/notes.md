# M855 — 标题屏余烬场：先把"抓帧漂移"和"端口真错"分开

## 缺口

`title_compare.py` 的 settled 档一直是**只报不门控**：boot 2200 单帧 2903 px、九帧中位数
2188 px；M854 还记了一条 —— 端口那套余烬到 boot 4160 一带，同索引差已经到
**2200-3600 px**（M843 在 2290 时只有 2-137 px）。两条互相纠缠的嫌疑：ROM 的抓帧漂移
（M839-M843 记的"每 ~19 帧吞一帧"）与端口自己的余烬错。**这一轮把两者分开**。

## 一、判定漂移：内存探针（`tools/mgba/ember_probe.lua`）

`visual.lua` 那条"只看画面不读内存"是 oracle 的规矩，探针不受它约束（`trace.lua` /
`field_move_probe.lua` 的先例）。新探针做三件事：

1. **找 `gMain`**：`include/main.h` 的 `struct Main` 在 IWRAM，键位状态在 +0x28..+0x36、
   `vblankCounter2` 在 +0x24。按住 A 三帧再看 IWRAM 哪几个字动了 —— +0x28/+0x2C 双双
   跳到 0x0001、+0x32（`keyRepeatCounter`）在倒数、+0x24 每帧 +1 ⇒ **gMain = 0x030030F0**。
2. **找 `gSprites`**：`struct Sprite` 每条 0x44 字节（include/sprite.h）。焰苗的签名很硬
   —— `data[0..3]` 是 `sPosX/sSpeedX/sPosY/sSpeedY`、`sprite->x == sPosX >> 4`、
   `data[5] == (xspeed * yspeed) % 16`、`data[6] ∈ {0,1}`（C 的截断取模）—— 拿它在 EWRAM
   里按 0x44 网格扫，命中 48 条的那片就是数组（数组基址 0x02020284；**焰苗占 16..63**，
   14/15 是空精灵与斩击）。
3. **逐帧 dump**：每条焰苗的 `x/y/vx/vy/空焰/动画帧/可见/data[7]` + `vblankCounter2`。

## 二、漂移是什么：不是抓帧抖动，是 ROM 自己慢了半拍

| 量 | 结果 |
|---|---|
| `vblankCounter2` vs 模拟器帧号 | 恒差 **13**（开局那段丢的），此后 1:1 —— 它是 VBlank 中断里的计数，**看不出**主循环有没有干活 |
| 焰苗位置/动画帧**完全不动**的帧 | dump 的 740 帧里有 **33** 帧，间隔 **19**（偶有 37）、即每 ~22 帧一次 |
| 同索引 vs 内容对齐 | 同索引：rom 1750 ↔ 端口 1750 = **2903 px** 量级；对齐之后 = **0** |

所以"漂移"不是 mGBA 少抓了帧，而是**ROM 每隔 ~19 个扫描帧会空掉一帧**：那一帧里精灵
回调（`AnimateSprites`）没有推进（位置、动画帧都不动），而任务（spawner）照走 —— 于是
扫描索引比"内容时间线"跑得快，累计的重复数就是 M843 量的那个 drift。**M843 的结论
对，机理不一样**：不是抓帧，是 ROM 的帧节奏。

**对齐办法**（同时也成了门控装置）：两端各自把"与上一帧完全相同"的帧去掉，剩下的
**内容帧**逐帧比。窗口挑在**余烬期之内**（1740..1860）：那里每一帧都在动，所以"完全
相同"只可能是 ROM 那一帧（开机段的静态 dwell 也会完全相同，但它们照样在工作，混进
来会把两端的内容序号错开）。实测：窗口里 ROM 掉 5 帧、端口 0 帧，锚点（两端各自由
内容定的 X）落在 ±0 —— 端口帧 = ROM 标签 + 0。

## 三、端口的真错：两颗

### 1. 空焰没生成（M843 判"成片等价"，其实差在槽位上）

`CreateFlameSprite` 在 `(rand % 16) < 8` 时用的是 `sSpriteTemplate_BlankFlame`
（`blank_flames.4bpp` 全零）—— 它**真的创建一颗精灵**：占 `gSprites[]` 一个格子、跟着
跑回调、跟着动，只是永远不落像素（`data[7]` 在 FireRed 分支里没人写，所以那个"延迟显形"
的分支永不触发）。端口原来是"干脆不生成"，M843 认为成片等价 —— 但**槽位是共享的**：
`CreateSprite` 取最低空位、`DestroySprite` 还回去，空焰占格会改变后续焰苗落在哪一格，
而格子决定 Z 序（见下）。端口现在照创建（打 `blank` 标记、不画）。

### 2. **绘制顺序**（真正吃像素的那个）

焰苗的 OAM 优先级都是 3、subpriority 都是 0（`sOamData_FlameOrLeaf`、
`CreateFlameSprite` 的 `CreateSprite(…, 0)`），所以谁盖谁由 `BuildOamBuffer` 决定：

* `BuildSpritePriorities`（src/sprite.c:357）把 `subpriority | (oam.priority << 8)` 当键；
* `SortSprites`（:368-415）是**按 `oam.y` 的插入排序**：`sprite1Y < sprite2Y` 时才交换
  ⇒ 排完是 **y 降序**；
* GBA 上同一优先级里 **OAM 靠前的那一颗画在上面** ⇒ **y 大的在上面**，同 y 时保持
  `gSpriteOrder` 的升序（= 槽位升序）。

端口原来是"按创建顺序铺"，于是**每处两颗焰苗叠在一起就画反**。修法：画家算法按
**y 升序、同 y 槽位降序**铺（后画的在上面）。这一条吃掉的正是 settled 档的大部分残差：

| 对齐后的每帧差 | 修前 | 修后 |
|---|---|---|
| 中位数 | 31 px | **0 px** |
| 最坏 | 334 px | 259 px → 见下 |

## 四、settled 档现在门控什么

`title_compare.py` 新增 **`settled_frames` 档（门控）**：

* ROM 一发连拍（1740..1860）、端口一帧一次 CLI；
* 两端各自去掉"与上一帧完全相同"的帧（ROM 那 5 帧就是它空掉的那几帧）；
* 锚点：在 `SETTLED_ANCHOR`（-2，M851 那条整链的老账）**±3 内由内容定 X** —— 找到
  0 像素那一帧才算对（找不到就报错，这一层不吞相位错）；
* 比较 116 个内容帧，**门控整段总差 ≤ 12 px/帧**（`SETTLED_MAX_PER_FRAME`）。

**定标**（为什么是 12）：修好之后每帧平均 **9.3 px**（整段 1074/116）；而画错顺序是
**28 px/帧**、错一帧（拿标签直接比）是 **4100 px/帧** —— 这个界把"对"和"错"分开一到
两个数量级。单帧残差一条不藏，全列在 report 的 `non_zero` 里。

**残差是什么**（不门控的部分，逐条查过）：

* 每次 ROM 空帧之后的 2-3 帧（21/20/152/227 px 那几组）：ROM 那一帧**任务走了、精灵
  没走**，端口只有一个时钟 —— 它的精灵永远比那一拍快一格，要等那批焰苗死掉才重新对齐。
  这是 ROM 自己的帧节奏，端口复现不了也不该硬凑（真实差异 ≤ 两颗焰苗的换帧边界）。
* 闪烁/斩击那一带的单帧事件（1785、1823、1842 的 152-227 px）：它们是**背景相位**，
  不是余烬（M843 的斩击窗口与 M854 记的闪烁相位那一层），本切片没动。
* `settled` 档（九帧中位数 2188 px）照旧只是**报表**：那一档量的是"整屏"，含上面这些
  非余烬的相位；余烬本身现在由 `settled_frames` 逐帧门控。

## 五、落地

`crates/firered-app/src/title.rs`

* `TitleEmber` 多 `slot` / `blank`；`free_ember_slot()` 按 `CreateSprite` 的**最低空位**
  （跳过 `BLANK_SPRITE_SLOT = 14` / `SLASH_SPRITE_SLOT = 15` 这两个常驻占位 —— 从 ROM 的
  `gSprites` 里读出来的）；`spawn_ember()` 在没空位时不生成（`MAX_SPRITES` 那一支）；
  `spawn_ember_burst()` 改成"领队也走 `spawn_ember`"（空焰照创建）。
* `ember_layer()` 的绘制顺序按上面的 `SortSprites` 结论：`(y, Reverse(slot))` 升序铺。
* 单测 `the_embers_take_slots_and_paint_by_y`：一发 16 颗、槽位落地顺序（0..13、16、17）、
  领队是空焰、满场不再生成、以及"同 y 槽位小的在上面 / y 大的在上面"两条绘制规则。

`tools/mgba/ember_probe.lua`（新）：M855 的内存探针，`M855_MODE=keys|find|score|slots|check|dump`，
notes 里这一节就是用它跑出来的；不参与任何门控。

`scripts/title_compare.py`：新增 `settled_frames` 档（上面第四节），加
`--skip-settled-frames`。

## 六、电池

| 套件 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1282 passed / 0 failed / 8 ignored**（+1：槽位与绘制顺序） |
| `cargo test -p firered-data --lib` | **311 passed** |
| `python3 scripts/boot_compare.py --output /tmp/m855b-boot` | verdict: **pass**（54 帧全 0） |
| `python3 scripts/title_compare.py --output /tmp/m855b-title` | verdict: **pass**（startup 54 帧 0；restart 最坏 0、replay 全 0；**settled_frames 116 帧总差 1074 px ≤ 12/帧**，最坏单帧 227；settled 中位数 2189 / 单帧 2906 —— 只报） |
| `python3 scripts/main_menu_compare.py --output /tmp/m855b-menu --rom-sav /private/tmp/m851b/rom.sav` | verdict: **pass** |
| `python3 scripts/content_regression.py` | **37/37 pass** |
| `python3 scripts/playthrough_frlg.py --output /tmp/m855b-playthrough` | **pass**（13/13 里程碑、467 场战斗、6 次白屏、480 s） |

## 七、还欠的 / 不确定

* **空帧之后的 1 帧相位**：端口复现不了"任务走、精灵不走"（只有一个时钟），所以每次
  ROM 空帧之后的两三帧会有一点残差（≤ 230 px）。要吃掉它得让端口也模型 ROM 的帧节奏
  —— 那是 ROM 的运行环境问题，不是游戏逻辑，建议不动。
* **闪烁相位**：M843 记的"端口 1786 变黑、ROM 扫描 1787"在内容对齐之后仍差一帧
  （`non_zero` 里 1785 那一条 205 px）。闪烁是槽 15 的调色板写入，属于 M843 那一层。
* **斩击窗口**：1785/1823/1842 的单帧背景相位差没查（M843 的 OBJ window）。
* `settled` 档的九帧中位数仍是报表：它量整屏，余烬之外的东西（闪烁、斩击、背景相位）
  都在里面。

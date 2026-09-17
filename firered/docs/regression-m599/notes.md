# M599 — Oak 讲话页整屏 0 px：文本对齐 + 等待箭头 + 两处根因

接着 M596–M598 的开场工作，这一轮把 Oak 讲话那一页**整屏**对到 0 px，
路上修掉两个真根因。

## 一、这一轮修了什么

1. **开场文本换成 ROM 的原串**（`data/text/new_game_intro.inc` 的 `gOakSpeech_Text_*`）：
   - `...` → `…`（省略号字符）；
   - 每段末尾补回 `\p`（`"…\p$"`）——这是"打印机停在页断点"的来源；
   - 拆开原先并成一条的 `This world…` 与 `…is inhabited far and wide…`；
   - 补上 ROM 有而端口没有的 `"…Right.\nSo your name is {PLAYER}."` 页；
   - 动态页（孙子/对手/Let's go）同样按 ROM 的原串改。
2. **`Page.ends_with_prompt`**（`firered-data::font`）：页面是被 `\p` 关闭的还是被字符串末尾
   关闭的。于是 `printer_waits_with_arrow()` 的规则变准确：**任何 `\p` 都停住打印机
   （包括最后那一个 `"…\p$"`）**，而**普通结尾（`"…$"`，比如招牌）不停**。
   这同时解释了 M594 的招牌（无箭头）与 Oak 讲话（有箭头）两种观测。
3. **丢掉 `\p$` 留下的空尾页**：否则绘制会选中那个空页，整页变空白（本轮实测踩到）。
4. **等待箭头的相位钟**：`IntroScene.arrow_frames`（停住时累加，`CURSOR_DELAY` = 8 帧一步），
   箭头画在最后一行的笔位之后（与野外框同一套 `draw_down_arrow`）。
5. **根因：开场的显示计数器按*字节*算**（`page_len` 用 `l.len()`）——那几页有 `é`/`…`
   （多字节），于是 `revealed` 比"字符数"多 3，永远越过文本末尾，
   `intro_parked` 因此永远为假、箭头不画。改成 `chars().count()` 后状态从 137 变 135，
   与真机一致。

## 二、验证

- **整屏 0 px**：端口 Oak 页 vs ROM 同页（`parked_200`，240x160 = **38400 px 全等**）——
  背景 + 立绘 + 台座 + 框体 + 文本 + 等待箭头。
- 单测：`the_intro_parks_on_every_page_break`（`\p` 停、行中不停、招牌不停、
  `Dialogue` 同规则）、`the_intro_draws_the_cursor_on_a_parked_page`（整条渲染链
  必须画出红箭头）。
- 三电池：oracle 全电池 **21/24 零差异**（余下 `summary_flip` 26 px 判 pass 与既有两条
  招式动画 223/371 px），校准 3/3；app **1092** / data **271**。

## 三、下一轮

- `intro_oak` oracle 场景：ROM 侧在 setup 的 A 推进序列里存档（本轮探针已验证
  `wait 200` 后就是那个停住页），端口侧按 `intro.page` 停同页 → 整屏比较；
- 开场剩下的屏：皮卡丘 3 页（(1,4) 28x15、笔位 (3,5) + 皮卡丘美术）、操作说明 6 屏
  （按键图 + 各自窗口模板）、命名屏；
- 之后：YES/NO 框换用户框型、地图名横幅像素覆盖。


---

# M600 — `intro_oak` 进 oracle：开场那一页从此有回归网

把 M596–M599 的开场工作钉进 oracle：新场景 **`intro_oak`（第 25 个）**，比的就是
Oak 讲话最后那一段停住的整屏。

## 一、场景怎么搭

- **ROM 侧**：setup 的 A 推进序列（146 次）里、第 30 次按键**那一趟结束**时
  `save states/intro_oak.ss1` —— 那一下按键会把打字机跳到页尾，所以存下来正好是
  "整段打完、停在末尾 `\p` 上、等待箭头亮着"。场景本身只做 `load + wait + shot`。
- **端口侧**：新档驱动到同一页（`intro.page == 10` 且 `shown >= 135`），抓 32 帧
  （箭头的 4 个相位，`ANIMATED_SCENES` 里对齐相位）。

**踩到的坑（值得记）**：第一版是在循环里 `wait 200` + `shot` + `save` —— 那会让
**后面所有 savestate 整体后移 200+ 帧**，而战斗那几场是"帧数敏感"的（对手的初始怪
在战斗开始那帧掷出），结果 `battle_oaks_lab_sendout` 等场景从 0 变 48 px、
`summary_info` 从 0 变 561 px。改成**只 `save`（`saveStateFile` 不消耗模拟帧）**
并且把存点挪到"按键那一趟结束"之后，全部回到 0。

## 二、结果

| 场景 | 差异 |
|---|---|
| `intro_oak` | **0 px** |
| 其余 24 个场景 | 21 个 0 px（含 `field_sign`/`field_furniture`/`field_dialogue`）、`summary_flip` 26 px 判 pass、既有两条招式动画 223/371 px |
| 校准 | 3/3 |

app **1092** / data **271**。

## 三、下一轮

皮卡丘 3 页（(1,4) 28x15、笔位 (3,5) + 皮卡丘美术）、操作说明 6 屏（按键图 + 各自窗口
模板）、命名屏；之后是 YES/NO 框换用户框型与地图名横幅的像素覆盖。

# M724 — 脚本列表菜单（`ListMenu`）+ 华蓝徽章讲解员，顺带补上 `src/strings.c` 文本表

三张被拒的脚本卡在 `special ListMenu` 上（华蓝 1 号的徽章讲解员、Silph 楼层、
Trainer Tower 楼层、果粉商人）。这一轮实现通用列表菜单并接上徽章讲解员；
它的行标签来自 `src/strings.c`（`gText_BoulderBadge` 一族），那些字符串一直
不在端口的文本表里，所以顺手把抽取面扩到那个文件。

## 一、原作是什么

`src/field_specials.c`：

```
ListMenu()                      @ :1164-1255
    task->data[0] = 每屏行数     LISTMENU_BADGES: 4
    task->data[1] = 总行数        9（八枚徽章 + EXIT）
    task->data[2..3] = 窗口 (1, 1)  task->data[5] = 7 行高（tile）
    条目文本 = sListMenuLabels[gSpecialVar_0x8004][i]   @ :1257-1269
    item_X = 8, cursor_X = 0, font NORMAL（行距 = FONTATTR_MAX_LETTER_HEIGHT = 12）

Task_ListMenuHandleInput        @ :1385-1440
    ↑↓ 移光标（列表跟着滚），A 回答该行，B 回答 0x7F；
    选到"真行"（不是 EXIT）时任务**挂起**而不是销毁，脚本讲完再回来

ReturnToListMenu()              @ :1469-1478
    把挂起的列表原样叫回来（光标原地）
```

`Task_CreateScriptListMenu`（:1329-1370）把窗口宽度算成
`(最宽行像素 + 9) / 8 + 1`（tile）。

徽章讲解员（`data/maps/CeruleanCity_House1/scripts.inc:1-40`）：

```
lock / faceplayer / msgbox 开场 / message "Which of the eight BADGES…"
setvar VAR_0x8004, LISTMENU_BADGES / special ListMenu / waitstate
switch VAR_RESULT
  case 0..7 → 对应的讲解页 → goto …_DescribeAnotherBadge
  case 8 / 127 → …_StopDescribingBadges（"Come visit anytime"）
…_DescribeAnotherBadge:: message 同一句 / special ReturnToListMenu / waitstate / …
```

## 二、这一轮做了什么

1. **文本表扩面**（`scripts/extract_texts.py`）：除了 `data/maps/*/text.inc`、
   `data/text/*.inc`、`data/scripts/*.inc`、`data/event_scripts.s`，现在也扫
   `src/strings.c` 的 `const u8 gText_*[] = _("…");`（含跨行拼接）。
   文本条目 4445 → **5565**（`gText_BoulderBadge`/`gOtherText_Exit`/`gText_1F`
   一族，都是 C 代码与脚本都会 `msgbox` 的真标签）。
2. **新数据模块 `firered_data::list_menu`**：`LISTMENU_BADGES`、九行标签
   （`BADGE_ROWS`，照 `sListMenuLabels`）、每屏 4 行、`ANSWER_CANCEL = 0x7F`，
   以及 `rows(id)`（未知 id 就像原作的 `default:` 一样不开列表）。
3. **端口**：`ScriptOverlay::ListMenu { cursor, top }` +
   `special ListMenu` / `special ReturnToListMenu`；输入照
   `Task_ListMenuHandleInput`（↑↓ 环形移动、A 回答该行、B/Start 回答 `0x7F`、
   光标出屏就滚一屏）；回答时把 `(cursor, top)` 存进 `list_menu_saved`，让
   `ReturnToListMenu` 原样恢复（对应原作"挂起而非销毁"）。绘制照
   `Task_CreateScriptListMenu` 的几何：tile (1,1)、宽 = (最宽行 + 9)/8 + 1、
   高 7 tile、行距 12 px（端口字体自身的 `MAX_LETTER_HEIGHT`），滚动箭头只在
   还有更多行时出现。
4. **抽取器**：`SPECIALS` 加 `ListMenu` / `ReturnToListMenu` → 对象脚本
   1221 → **1222 runnable**（触发器 469 → 470），华蓝徽章讲解员整段走语料。

## 三、测试

- data：`the_badge_list_carries_nine_rows`（九行 + 四行一屏 + EXIT 行 + 未知 id）；
- app：`badge_guy_walks_the_list_menu`：翻掉开场 → 列表起来 → 两下 ↓ 选第三行
  （回答 2）→ 讲完该页 `ReturnToListMenu` 把列表叫回来且**光标原地**（再 A 仍
  是 2）→ 回到列表按 B（回答 `0x7F`）→ 场景收场；
- special 审计表补两个名字。

## 四、电池

- `cargo test -p firered-app --lib`：**1173 通过**、0 失败、5 ignored。
- `cargo test -p firered-data --lib`：**291 通过**。
- content regression：**23/23**。
- playthrough：**11/11 pass**，469 战、8 次白屏
  （`/tmp/pt-m724/first-clear-progress.json`）。
- `extract_texts.py --check` / `extract_object_scripts.py --check` 一致。

## 五、还没做的（下一轮候选）

- `ListMenu` 其余 id（Silph/Trainer Tower 楼层、果粉商人）—— 机制已在，缺的是
  各自的标签表与调用方；
- 训练家战开场过渡（表已选段，本体还没画）；
- 双打的 `trainerslidein` 训练家立绘。

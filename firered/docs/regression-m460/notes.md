# M460 — 队伍页的等级也用 {LV_2} 连字：field_party 114→57px、菜单 89→32px

M458/M459 把两条差分电池修绿之后，本轮回到队伍页的两个零头（M453 记的
`field_party` 114px、`field_party_menu` 89px）。

## 发现：等级文本又是连字

`party_menu.c:2335` 印等级用的是 **`gText_Lv`**（`{LV_2}` = `F9 05`）——和摘要页
M453 修的是同一件事：ROM 印的是一个字形，我们印的是字母 "Lv"。队伍页用的是
**FONT_SMALL**，所以要用小字库的 0x105 字形（`SmallFont::shade(0x105)`，体宽 8）。

改法：`party_menu.rs` 新增 `glyph_small_clipped`（按 code 画一个小字形、照旧裁剪到
槽位矩形），等级改成"**0x105 字形 + 数字**"（数字从 `rects[1].0 + 8` 起）——
`crate::battle::CHAR_LV_2` 是战斗血条框里早就用过的同一个常量。

结果：

| 场景 | 前 | 后 |
|---|---|---|
| `field_party` | 114px | **57px** |
| `field_party_menu` | 89px | **32px** |

## 剩下的零头（下一轮）

- `field_party` 57px：集中在两处——(a) 槽位框右下角的**缺口/斜角**（x233..239、y138..146），
  ROM 是深色框而我们画成紫色；(b) 底部一条横带（y147..151、x184..239），ROM 是页面
  底色而我们多画了窗框——看着像**窗口几何**（`sSinglePartyMenuWindowTemplate` 的
  (12,1)/(12,4) 18x3 那几块）差几像素；
- `field_party_menu` 32px：同类的窗口边框零头（y97..102、y153..158 等）。

`cargo test` 725 全绿；十五场景全部 pass（field_party / field_party_menu 数值下降）、
校准 3/3、内容回归 11/11、playthrough m01–m05。

# M821 — 没有图的对象也应当在场上（《宝可梦 Journal》那四只）

## 缺口

宝可梦中心里那四只《宝可梦 Journal》（华蓝、枯叶各两只）在 ROM 里是**普通的对象
事件**：`graphicsId` 是 0、`MOVEMENT_TYPE_INVISIBLE`、带自己的 `FLAG_HIDE_*`
（`FLAG_HIDE_FAME_CHECKER_LT_SURGE_JOURNAL` 等），脚本是
`..._EventScript_PokemonJournalLtSurge` 那一类（`famechecker FAMECHECKER_*, 5` +
一条正文）。它们没有图，但**能对话、占着那一格、旗标说了算**。

端口此前在生成 NPC 时：sprite sheet 找不到就 `continue`（整只丢掉），于是这张图上
既看不见也点不到它。

## 落地

- `SpriteSheet::blank()`（`crates/firered-data/src/maps.rs`）：16x32、一帧、
  全透明。
- 生成 NPC 时不再跳过：`SpriteSheet::npc(name).unwrap_or_else(SpriteSheet::blank)`
  —— 对象照常在场（可对话、占格、旗标生效），只是画出来什么都看不见，正是 ROM 的
  `graphicsId` 0 的样子。此前那条"找不到 sheet 就藏起来"的分支里真正会走到的主要
  就是这些（Trainer Tower 的 VAR_* 精灵在上面已经被换成 youngster 替身）。

## 测试

- `game.rs::objects_without_a_picture_still_exist`（新）：枯叶中心那本 Journal——
  旗标立着时不在图上；`clearflag` 后出现在 (2,1)；走上去按 A 跑的是它自己的脚本
  （正文里含 "POKéMON JOURNAL"），`famechecker FAMECHECKER_LTSURGE, 5` 也记下了
  (`fame_LTSURGE_5`)。

## 电池

| 套件 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1233 passed / 0 failed / 5 ignored**（+1） |
| `cargo test -p firered-data --lib` | **307 passed** |
| `scripts/content_regression.py` | **35/35** |
| `scripts/playthrough_frlg.py` | **13/13**（484.4 s，439 场战斗 / 12 次全灭重来） |
| `scripts/verify_script_coverage.py` | 0 problems |

## 说明

- 华蓝中心那两本的旗标是 `FLAG_HIDE_POSTGAME_GOSSIPERS`（二周目那批"闲聊者"场景
  清掉的），所以它们要等到通关后才会出现——数据如此，端口照数据走。

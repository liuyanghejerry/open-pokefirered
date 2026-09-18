# M741 — 对象脚本也按"被谁引用"审，并因此找到一条前期缺口

M740 把前期判定从"看标签前缀"改成"看谁点名"（对地图钩子），这一轮把同一条规则推到
对象脚本：抽取器现在记录 **每张地图引用了哪些标签**，审计据此判断前期范围。

## 一、这一轮做了什么

- `scripts/extract_object_scripts.py`：新增
  `assets/scripts/map_references.json` —— 366 张地图、1741 个被引用的标签
  （`map.json` 的 object_events + coord/bg events + `map_script` 行），
  一并进 `--check`。
- `scripts/verify_script_coverage.py`：前期范围的第三条来源 —— **前期地图指向的
  每一个标签**（共享的 `Common_EventScript_*` / `EventScript_*` 这样才看得见）。
  另外把"被指向但语料里根本没有"也算缺口。
- 由此抓到一条真缺口：

```
early-game script known-gap: PewterCity_PokemonCenter_1F -> MysteryEventClub_EventScript_Woman:
  special ShowEasyChatScreen — 等待：常磐中心那位"资料卡"女士
```

  她（`data/scripts/mystery_event_club.inc:3`）是**前期 NPC**：问玩家要不要留一份
  资料（六段 Easy Chat 词），存进训练家卡并置
  `FLAG_SYS_SET_TRAINER_CARD_PROFILE`。端口有 Easy Chat 的**写信**界面，但没有
  "资料卡资料"这套字段与卡片展示，所以她的脚本跑不起来 —— 属于"一轮的量"，
  记进审计的 `EARLY_KNOWN_GAPS`（每次运行都会打印，审计仍算通过；这是**决定**，
  不是静默跳过）。

## 二、测试与电池

- `extract_object_scripts.py --check`：通过（新表进闸门）。
- `verify_script_coverage.py`：通过；`--calibrate` **4/4**；报告新增
  `early-game script known-gap: …` 一行。
- Rust 侧未动，app 1197 / data 305 / content 23/23 / playthrough 11/11 沿用上一轮。

## 三、下一步（按顺序）

1. **训练家卡资料（`ShowEasyChatScreen` + 六段词 + 卡片展示）** —— 把上面那条
   known-gap 收掉；顺带让训练家卡页面显示资料，和原作一致。
2. 音频 ADPCM（2–4 kHz 的 8 首提到 8 kHz+）。
3. Elite Four / Champion 的 mugshot。

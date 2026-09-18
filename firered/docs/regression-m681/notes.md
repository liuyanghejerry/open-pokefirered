# M681 — 严格验收成为默认

M677-M680 之后全量 oracle 41 个场景**全部 pass**（`strict_ok = true`），于是把
"严格"固化成默认行为：`needs_review` 现在就是失败。

## 一、改动（`scripts/visual_oracle.py`）

- `--strict` 保留为兼容参数（文档里几十处 `--strict` 命令继续可用），行为无变化；
- 新增 `--lax`：恢复 M681 之前的行为（`needs_review` 也退出 0），供正在开发中
  的场景横扫使用；
- **默认退出码**：`calibration_ok` 且没有任何 `needs_review` 才算成功 —— 这条
  来自 9 月 16 日的 review 反馈（当时工具在 `needs_review` 下仍返回 0）。

`report.json` 里 `strict` 字段现在记录的是「本次是否严格」（默认 true），
`strict_ok` 仍是「是否所有场景 pass」。

## 二、当前的门槛状态

| 指标 | 值 |
|---|---|
| 场景数 | 41 |
| pass | 41 |
| needs_review | 0 |
| 最差场景 | `battle_move_anim` 191 px（0.497%）、`map_banner` 101、`summary_flip` 26、`starter_yesno` 20、`naming_screen` 19、`battle_move_anim_growl` 9 |

## 三、下轮候选（按 px 排序）

1. **`battle_move_anim` 191 px** —— 已确认不是混合权重（M679 修完仍剩这些），
   逐行比对是爪痕贴图**上中段约 1px 的错位**（行 39-51），下半段对齐。怀疑是
   该帧（`sScratchAnimCmds` 的第三帧，tile 32..47）的图块提取，或者是
   `AnimSpriteOnMonPos` 在 `args[3] = 0` 时的 `BATTLER_COORD_X_2` 取值。
2. **`map_banner` 101 px** —— 地图名横幅（前期进出门就会看到）。
3. `summary_flip` 26 px（翻页序列的某一帧）。

## 四、验证

- `visual_oracle.py` 默认严格：单场景试跑 `bedroom,save_prompt` 退出码 0；
- `firered-app --lib` 1145 通过。

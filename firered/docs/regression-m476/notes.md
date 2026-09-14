# M476 — 调试端口能造蛋（`give_pokemon … "egg": true`），蛋页自测截图

M475 做完蛋的摘要页后没法自测：harness 里没有任何"造一只蛋"的手段（蛋只能靠寄养系统慢慢孵出来）。
这一轮给调试命令加了蛋的两个字段，顺手把蛋页的截图收进证据。

## 命令

```json
{"cmd":"give_pokemon","species":"TOGEPI","level":5,"egg":true,"egg_cycles_left":3}
```

- `egg`（默认 false）：造一只 `MON_DATA_IS_EGG` 的蛋；
- `egg_cycles_left`（可选）：剩余孵化周期，缺省用该物种的 `eggCycles`；
- `MonMeta` 相应增加 `egg` / `egg_cycles_left` 两个字段（引擎自己的造怪路径不受影响）。

## 自测截图

`ours-egg-summary.png`（debug server 驱动：造一只剩 3 周期的 TOGEPI 蛋 → START → POKéMON →
行动窗 → 摘要）：

- 板子仍是 `POKéMON INFO`，操作条只有 `⊗CANCEL`（没有左右翻页）；
- 等级行 `No data`；立绘是**通用蛋图**；
- 右栏 (167,61) 起三行 `It's making sounds. / It's almost ready / to hatch!`（剩 3 周期 → ≤5 档）；
- 底部 `An odd POKéMON EGG found by the / DAY-CARE couple.`；
- 按 RIGHT 40 帧后画面不变（`ours-egg-summary-after-right.png`）。

## 电池

- `cargo test` **736 全绿**（app 572 + data 164，4 ignored；新增 wire-JSON 用例覆盖蛋字段）；
  调试相关测试要 `--features debug-server` 才编进去（`cargo test -p firered-app
  --features debug-server wire_json`）。
- visual oracle **十六场景全部 pass**（15×0px + flip 0.068%）、校准 3/3。

## 已知缺口（下一刀）

- [ ] 蛋页的 ROM 侧 oracle 帧：现在本端口能造蛋了，但 ROM 侧仍要在存档里走到"有蛋"的状态；
- [ ] 孵化演出（蛋壳裂开/碎片/孵出消息）；`sEggOriginTexts` 其余六档来源；
- [ ] 前进第 9 帧 26px；EXP 条右半晚一帧；MOVES_INFO 翻页分支；item 差分 ROM 侧逐帧参考。

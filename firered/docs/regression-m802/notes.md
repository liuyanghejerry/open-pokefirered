# M802 — 华蓝的交换 NPC 在端口里「按 A 没反应」（真实缺口，用例未落地）

本想给内容回归补一条**前期**功能用例：华蓝市那间屋里 Dontae 的交换
（POLIWHIRL → JYNX，昵称 ZYNX、OT "DONTAE"、携带 FAB_MAIL，见
`assets/ingame_trades.json` 的 `INGAME_TRADE_JYNX`）。写用例的过程中发现端口里
**跟他对话什么都不发生**——这不是 harness 的问题，是可复现的端口缺口。

## 复现（调试协议，全部真按键）

```
warp CeruleanCity_House3 (2,3)      # 正下方
face up ; tap A  → mode 仍是 overworld，无对话框、无旗标
warp (1,2) face right ; tap A       → 同样没反应
warp (3,2) face left  ; tap A       → 同样没反应
```

`get_npcs` 显示他在 (2,2)、sprite `old_man_1`、script
`CeruleanCity_House3_EventScript_Dontae` ✓（在场、可见）。

## 已经排除的

| 检查 | 结果 |
|---|---|
| 脚本是否可跑 | `assets/scripts/objects.json` 里 `CeruleanCity_House3_EventScript_Dontae` **runnable**（含 `EventScript_ChooseMonForInGameTrade`／`EventScript_DoInGameTrade`／`EventScript_GetInGameTradeSpecies[Info]` 四个块） |
| 交换机器是否实现 | 端口有整套（`CreateInGameTradePokemon` / `DoInGameTradeScene` / `CB2_InGameTrade`），无头测试 `ingame_trades_work_once` 覆盖**另外两位**交易人（Route2_House 的 Reyley、地下通道的 Saige）并且通过 |
| 端口是否知道这位 | `game.rs:23318` 有 `("CeruleanCity_House3_EventScript_Dontae", "POLIWHIRL", "JYNX", "NONE")` 这一行（手写交换表） |

也就是说：**脚本可跑、机器齐备、表里也有他，唯独「按 A → 起脚本」这一步在这张图上
没有发生**。嫌疑集中在交互派发的分支顺序（这条手写分支是否被前面的 `return` 挡住）
或这张图的物件登记。

## 更正（M804）：不是「没反应」，是**瞬间静默成交**

拿调试协议逐帧打印状态后看清了：对着 Dontae 按一次 A，**交换立刻发生**——队伍里的
POLIWHIRL 直接变成 JYNX L20（等级随原主），没有任何对话框、没有 YES/NO、没有队伍页、
没有交换过场。也就是说 M802 的「按 A 没反应」描述错了：反应有，只是**把原作的整段
流程全省掉了**。

根因：交互派发里那条手写交换分支（`game.rs` 的 `Self::TRADES` 查表 + 立刻交换）
**排在脚本执行器之前**，对 Dontae 这种"脚本本身可跑"的交易人抢先命中。同项目其它
里程碑的既有写法是反过来的（先 `start_object_script`，跑不动才回退手写）。

修法（下一轮落地）：把那条分支改成「先试 `start_object_script`，失败才走手写」。
实测这样改之后原作的流程整条会跑：问句 "Would you agree to a trade for my JYNX?" →
YES/NO → 队伍页 → `EventScript_DoInGameTrade` 的过场（约两三百帧）→ JYNX L20 到手；
代价是**既有单测 `ingame_trades_work_once` 要跟着改**（它现在只按一次 A 就断言交换，
那正好是旧行为的形状），需要按「A ×14 + 每步 40 帧」的驱动重写（本轮试了一版还没
调通，所以**代码先不落地**，避免红电池）。

## 处置

用例撤掉（内容回归保持 **32/32**，不留红）。真正的下一步：把那条手写分支改成
「脚本优先」并同步改 `ingame_trades_work_once`（驱动改成多按几次 A、每次隔 40 帧），
然后把内容回归用例按 M801 那套（`talk_until_menu` + YES/NO + 队伍页）补回来——
用例内容已经写好并在这轮**验证过能跑通**（通过时会落在 "traded POLIWHIRL L20 for
JYNX L20"），只是还没随代码一起提交。

## 电池

本轮无代码改动（`scripts/content_regression.py` 已回退），沿用上一轮全绿：
app 1224 / data 307 / 内容回归 32/32 / 通流程 13/13 / 审计 146 命令 · 183 map scripts。

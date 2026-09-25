# M942 — 开题报告那批技术结论的复核：**全部已过期**

日期：2026-09-25。那份体检报告是某个时间点的快照，写完之后端口一直在动。本片把它点名的
每条技术结论对着**当前代码**复核一遍（证据都在下面的路径与行号里），好让后面的活按真前提取排。
**本片不改实现代码，只留笔记。**

## 1. 逐条复核

| 报告里的说法 | 现状 | 证据 |
|---|---|---|
| 脚本执行器**每帧最多执行 4 条** | 早就是"跑到脚本自己要等为止"（原作 `ScriptContext_RunScript` 的循环），256 只是保险丝 | `game.rs:19719-19726`（`tick_script_run` 与其文档注释）、`SCRIPT_SANITY_CMDS = 256`（`game.rs:74614`） |
| 声音等待**固定 24 帧** | 按声音自身长度等待，且有测试钉住 | 测试 `sound_waits_last_the_sounds_own_length`（`game.rs:43756`） |
| 抽取器**假阳性**：`EventScript_OutOfCenterPartyHeal` 没收进表；漏读 `data/event_scripts.s`；只认 `::` 标签 | 表里 `out_of_table_calls` 为空；该标签的语句体被**内联**进调用者的 `stmts`（Mom / SSAnne / SilphCo 9F 疗伤女士都解析得到）；已编译对象脚本 1250、被拒 17 | `assets/scripts/objects.json` 的 `out_of_table_calls` / `scripts[...].stmts`；`extract_object_scripts.py:678-680`（共享片段来源） |
| `goto_if_questlog` 按"FireRed 没有 Quest Log"永久禁用 | 现在按原作语义实现（`special GetQuestLogState` + `compare VAR_RESULT, 2`），注释也说明"只在回放中才跳"，与普通游玩一致 | `game.rs:20013-20021` |
| 视觉工具**即使 `needs_review` 也返回成功退出码** | strict 已是默认；`needs_review` 非空就 `return 1` | `scripts/visual_oracle.py:6256-6267` |
| 差异应**分记**原始 / 排除区域 / 相位调整 | 报告里 `diff_pixels` 与 `diff_pixels_no_exclude` 并列 | `report.json` 的每个 `comparisons[...]` |
| 双打回合末先扣中毒再回剩饭 / 觉醒力量固定 60 / 双打剩饭不判零血 | 前两条 M569 起就不成立；第三条原作本来就不判 `hp > 0` | `docs/regression-m938/notes.md` §1、`docs/regression-m939/notes.md` |
| 脚本层"标为 runnable 却缺调用目标" | 现在 `runnable` 是**闭包**判定（整条调用闭包里每条命令都要能落地才置位） | `extract_object_scripts.py:13-21`、`:730-767` |

一句话：报告里那七条技术结论，逐条都已过期 —— 有的是被修掉，有的是当时的读法就不对。

## 2. 报告里**仍然成立**的部分（下一批靶子）

* **音频**：单曲 1 MB 的编码上限把长曲压到低采样率 —— `mus_viridian_forest` 6000 Hz、
  `mus_route1` 8000 Hz、`mus_pallet` 13379 Hz 且 `rate_capped: true`
  （`blocking_dependencies.md` 的音频段；上限在 `assets/bgm/index.json`，`mus_credits`
  有 8 MB 的单独覆盖，说明机制已经具备）。这是报告 §4 那条"压缩存储 + 前奏／循环段"的活。
* **送出场景的像素尾巴**：`battle_throw` 161 帧整段 **53848 px**，其中 `f000..f078` 14396、
  `f079..f093` 14224（`docs/regression-m932/notes.md` §3）。M937 量过四种混合模型全输给现状，
  所以剩下的路是 M935/M936 那条"台词由脚本自己接上 + 驱动时钟重标"。
* **换人尾巴**：补位路径的 `tryfaintmon_spikes` 级联、`AutoSwitchBackup` 处理器拿不到
  `pokedex`（所以"踩到撒菱就闭嘴"那条没在那里生效）、`ItemBattleEffects(ITEMEFFECT_ON_SWITCH_IN)`
  没有建模 —— 见 `docs/regression-m941/notes.md` §3。
* **两条小文案**：每回合场地天气续报（"…continues to fall"）、ENCORE 的 PP 归零解锁
  （"ENCORE ended!"）两套引擎都还没有。
* **脚本层剩余的拒绝项**（`blocking_dependencies.md`：对象 17 / 触发器 15 / 地图 26）：
  独挡量最大的是 `ChooseHalfPartyForBattle`(4)、`setmaplayoutindex`(3)、
  `BufferBigGuyOrBigGirlString`(2)、`EnterTradeSeat`(2)、`setescapewarp`(2) —— 按名字看都是
  七之岛／联机／战斗塔那一带的内容，**不在前期剧情**的盘子里。

## 3. 门控

本片只新增一份笔记（没有代码改动），门控沿用 M941 那次：`cargo test -p firered-app --lib`
**1404 passed / 0 failed / 10 ignored**；电池 21 阶段全 PASS（证据 `/tmp/m941/battery/`）。

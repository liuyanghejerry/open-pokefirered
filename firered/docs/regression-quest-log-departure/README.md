# Quest Log：实际离开地点记录

2026-10-11，当前未提交工作树，完整复刻继续进行。

## 本轮接入

原 `src/overworld.c` 的 `LoadMapInStepsLocal` phase 4 在玩家及对象初始化后，
依次调用 `QuestLog_CheckDepartingIndoorsMap`、
`QuestLog_TryRecordDepartedLocation`。当前本地地图加载也按这个顺序维护
`VAR_QL_ENTRANCE` / `FLAG_SYS_QL_DEPARTED`，从实际入口及出口写事件 35，
不是对“室内到室外”的通用猜测。连接地图的对象池保留流程不执行此 pass。

`scripts/extract_quest_log_departures.py` 从只读 decomp 的
`sInsideOutsidePairs`、`QL_LOCATION_*` 和地图元数据提取全部 51 对，
保留原编号及首个匹配。数据为 `assets/quest_log_departures.json`。

- 家、研究所、道馆、洞窟等按原表维护入口；中间楼层不清除待记录状态。
- 森林和联盟关卡按实际退出方向区分；岩山隧道、双子岛按原玩家目的坐标
  判别。`PlayerGetDestCoords` 是包含七格地图边框的对象坐标，不能直接用
  未加边框的地图资产坐标。
- 进入游戏角时保留待记录的火箭队基地入口；离开基地后转为游戏角待记录。
  游戏角仍要求原 `played_slots` 门控，没有为通过测试放宽条件。
- 事件 admission 接收真实 locationId，区分不同地点的连续场景开始请求。
  pending flag 与原作一样在尝试记录后清除，即使 admission 拒绝。
- 离开狩猎区，成功写事件后立即结束当前 scene。
- 禁用地图的 cut 移到内部实际传送入口，覆盖实际 warp，而非仅 public
  `enter_map` / debug 调用。

## 验证范围

新增两项 data 测试覆盖全部表项、共有入口、边框坐标、双出口、未知入口；
三项 app 测试覆盖实际家门步行出图、事件及保存/load，基地／游戏角的
pending 与原门控、狩猎区 scene end，以及实际 warp owner 的禁用地图 cut。
单测 `played_slots` 分支直接设置 policy 状态，只证明 admission；本轮没有
宣称老虎机生产事件已接入。

Linux 使用自然 `m11_rival` 存档的独立副本，准备在各室内出口前，实际按键
离开家、森林北口、基地，再实际从游戏角出门。检查原事件 35/locationId、
start type 2、游戏角无游玩时不追加事件。用真实 START/SAVE 菜单保存，
独立 `--load` 核对完整场景 bank，再检查 START/B 输入响应。

最终命令结果、截图、入口和保护输入哈希在根目录
`assets/recreation-quest-log-departure/acceptance.json` 登记。
最终 app 2439 通过、0 失败、11 忽略（247.39 秒）；data 498 通过、0 失败
（5.50 秒）；Web wasm32 编译通过（22.80 秒）。专项 app 3 通过（0.44 秒），
data 2 通过。Linux 三条链路通过，十张最终截图已目视检查。

首次 app 专项编译失败来自测试误用 `idle` 和带参数的 `save_write`，
改用现有 `idle_frames` / 保存切断及 JSON roundtrip，无生产逻辑放宽。
两次初始 Linux 失败保留在 `initial-runtime` / `second-runtime`：驱动错误
选了游戏角普通地板 `(10,13)`，并非有效出口箭头。诊断 `get_map` 确认箭头
为 `(9,13)`，最终实际行走并沿箭头方向离开。

参考 decomp 此地图 warp x=10/11/12，而当前运行时为 9/10/11；本轮没有改动
地图或 warp 元数据。当前 Linux 只证明现有出口流程的 Quest Log 事件、pending
和门控，原 ROM 的游戏角出口坐标及地图一致性仍须专项核对。

这是准备地点后的实际出口验证，不是自然主线到这些地点、原标题 Continue、
新 ROM CPU trace 或 Web 实机证明。原 callback/task 时序、回放/final Restore、
完整 Quest Log 生产事件、所有主支线活动和全部 dotzuki 平台尚未完成。

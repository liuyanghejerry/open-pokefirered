# M760 — 枯叶道馆（VERMILION GYM）的垃圾桶整条回语料（顺带删掉光束那半手写）

M759 的笔记把这条列为"下一个值得做的整条回语料"：垃圾桶的**交互**一直是手写分支，
它调的又是同一个写砖函数，所以那段镜像（`set_vermilion_beams` / `VERMILION_BEAMS`）
也不能单独删。这一轮两条一起收。

## 一、原作怎么排的

`VermilionCity_Gym_EventScript_TrashCan1-15`（每个桶一条，都只是
`lockall` + `setvar VAR_0x8008, N` + `goto …_TrashCan`）加上共享的
`…_TrashCan`：

* `copyvar VAR_0x8004/5, VAR_TEMP_0/1` —— 这一趟的两个桶位是 OnTransition 的
  `special SetVermilionTrashCans` 掷出来并 `copyvar` 进 `VAR_TEMP_0/1` 的；
* `goto_if_set FLAG_FOUND_BOTH_VERMILION_GYM_SWITCHES, …_LocksAlreadyOpen`；
* `goto_if_set FLAG_TEMP_1, …_TrySwitchTwo`（已经开过第一把锁 → 只认第二把；
  其余情况是 `…_OnlyTrashLocksWereReset`：清 `FLAG_TEMP_1`、
  `special SetVermilionTrashCans` 重掷、`call …_SetBeamsOn`）；
* 否则比 `VAR_0x8004 == VAR_0x8008` → `…_FoundSwitchOne`：
  `msgbox` + `playse SE_PIN` + `waitse` + `call …_SetOneBeamOff` +
  `special DrawWholeMapView` + `setflag FLAG_TEMP_1`；
* 第二把 → `…_FoundSwitchTwo`：`msgbox` + `closemessage` + `call …_SetBeamsOff` +
  `DrawWholeMapView` + `playse SE_UNLOCK` + `waitse` +
  `setflag FLAG_FOUND_BOTH_VERMILION_GYM_SWITCHES`。

三个 `setmetatile` 子例程写的十块砖，与端口原来那张 `VERMILION_BEAMS` 表**逐个对上**
（On/half/off 三态、只给四个角节点 `imp=1`）——原表就是同一件事的转写，所以这次是把
"两份真相"合成一份。

## 二、删掉的东西

* 交互分支（`sign.script.strip_prefix("…_TrashCan")` 那整段）——改成像别处一样的
  "bg 事件的脚本可跑就先跑"；
* `vermilion_first_switch` 字段、`set_vermilion_beams`、`VERMILION_BEAMS`、
  `VERMILION_BEAM_NODES`；
* `enter_map` 里那段"把 `vermilion_switches` 抄进 `VAR_TEMP_0/1` 并画光束"的镜像
  （OnTransition 的 `copyvar` 与 OnLoad 的 `setmetatile` 本来就在做）。

留下的：`vermilion_switches`（`special SetVermilionTrashCans` 自己的记录，也是测试
读的东西）与 `roll_vermilion_switches`。另外 `set_flag` 补了一处镜像同步：
`FLAG_FOUND_BOTH_VERMILION_GYM_SWITCHES` 一置位，端口的
`found_both_vermilion_gym_switches` 跟着真（`vermilion_solved()` 两个拼写都认）。

## 三、测试

`read_trash_can` 改成驱动整段（这几个场景在框之后还有 `playse`/`waitse`/写砖/
`releaseall`），并把看到的框文本返回；`vermilion_trash_puzzle_unlocks_surge` 与
`vermilion_wrong_can_resets_the_locks` 的断言从 `vermilion_first_switch` 换成
`has_flag("FLAG_TEMP_1")`，台词仍旧逐字（原作那四句与端口手写版一模一样，是当年照抄的）。
内容回归里的 `vermilion-gym-trash-can-puzzle` 是真正走一遍的：它从门口 BFS 到 SURGE、
挨个桶按 A、打完训练家、每次按键后重跑可达性——这一轮它一次过。

## 四、电池

- `cargo test -p firered-app --lib`：**1207 passed / 0 failed / 5 ignored**
- `cargo test -p firered-data --lib`：**305 passed**
- 内容回归：**24/24**；通流程回归：**11/11**
- 审计：`extract_object_scripts.py --check` "up to date"；`verify_script_coverage.py`
  尾行不变；`--calibrate` 4/4。

## 五、下一步

1. `Route20` 的碎岩重置：先补 `FLAG_STOPPED_SEAFOAM_B3F/B4F_CURRENT` 的读写同步，
   再决定 `boulder_moves`（端口自己的推动持久化）归谁。
2. 交互分支里剩下的手写体（M750 量出约 110 条）继续按同一判据筛——枯叶垃圾桶这条
   说明"手写分支 + 它调的手写工具函数"可以一次清掉一组。
3. 队列里仍是非前期的音频中间档与 Elite Four / Champion mugshot。

# M759 — `enter_map` 里的手写镜像：能交给地图自己 OnTransition/OnLoad 的都交出去

M758 修招牌小姐时用的是"地图脚本归原作"这个口径。这一轮先把这个面**量出来**：把
`enter_map`（`game.rs:21551-21888`）里出现的地图名字都抽出来，对着
`assets/scripts/map_scripts.json` 查每张图的 `on_transition` / `on_load` / `on_frame`
是否存在、是否 `runnable`。11 张有记录，其中 **7 张的 OnTransition 或 OnLoad 是可跑的**：

| 图 | 脚本 | 端口的手写块 | 处置 |
|---|---|---|---|
| `Route16_NorthEntrance_1F` / `Route18_EastEntrance_1F` | OnTransition ✓ | `got_bike` → `VAR_TEMP_1 = 1` | **这一轮删掉** |
| `CinnabarIsland_Gym` | OnLoad ✓ | `cinnabar_quiz_N` → 自己写门砖 | **这一轮删掉**（并把真旗标补上） |
| `Route20` | OnTransition ✓ | 碎岩 hide 旗标 + 丢掉持久化的推动 | 留（见下） |
| `VermilionCity_Gym` | OnTransition ✓ / OnLoad ✓ | 垃圾桶对与光束的镜像 | 留（见下） |
| `SeafoamIslands_1F` | OnTransition ✓ | —— | —— |
| `ThreeIsland` | OnTransition ✓ | 独行机车手的可见性 | 留（后期，且原作的 OnTransition 管的是另一件事） |
| `SeafoamIslands_B4F` | OnTransition ✗ | `from_map == B3F` → var = 1 | 留（原作那条脚本本身不可跑） |

## 一、删掉的两处

**Route16/18 的闸门房**：原作 OnTransition 是

```
clearflag FLAG_SYS_ON_CYCLING_ROAD
call_if_set FLAG_GOT_BICYCLE, …_DisableNeedBikeTrigger   →  setvar VAR_TEMP_1, 1
```

端口手写的只有前半句的镜像（`got_bike` 字段 → `VAR_TEMP_1 = 1`），而且多了一个"自行车
在不在"的第二份真相。删掉之后 `FLAG_GOT_BICYCLE`（自行车店脚本里 `setflag` 的真旗标）
就是唯一依据，temp 变量照原作由读图清空、由地图脚本重设。

**Cinnabar 道馆的门**：原作 OnLoad 逐门 `call_if_set FLAG_CINNABAR_GYM_QUIZ_N,
…_OpenDoorN`，外加 `goto_if_set FLAG_DEFEATED_BLAINE, …_OnLoadOpenAllDoors`。端口原来
在 `enter_map` 里用**自己的** `cinnabar_quiz_N` 拼写重放一遍，而 `open_cinnabar_door`
只推那个拼写、**从没立过真旗标**——所以原作的 OnLoad 一直读不到。现在
`open_cinnabar_door` 立 `FLAG_CINNABAR_GYM_QUIZ_N`（端口拼写作为镜像跟着走，和 M752 的
`FLAG_GOT_OLD_AMBER` 同一形状），`enter_map` 那段整段删掉，门随地图脚本开合。

## 二、留着没动的三处（各有理由）

* **`Route20`（碎岩重置）**：原作的 OnTransition 确实在做同一件事
  （`call_if_unset FLAG_STOPPED_SEAFOAM_B3F_CURRENT, …_ResetSeafoamBouldersForB3F`
  等），但它读的是**真旗标** `FLAG_STOPPED_SEAFOAM_B3F/B4F_CURRENT`，端口这边是
  story-flag 拼写 `seafoam_b3f_current_stopped`（在排水的场景里写的）；另外端口那段还
  顺手丢掉"这一趟被推过的碎岩位置"（`boulder_moves`，原作没有这份持久化，是端口自己的
  账）。要交出去得先补一处 `set_flag` 同步、再想清楚那份推动记录归谁——不在这轮。
* **`VermilionCity_Gym`（垃圾桶与光束）**：镜头的另一半——垃圾桶的**交互**仍是手写分支
  （`vermilion_switches` / `vermilion_first_switch` / `set_vermilion_beams`），它调的就是
  同一个写砖函数。等那条路也回语料（原作是 `EventScript_TrashCan1-15` + `setmetatile`），
  这段镜像才能一起删。
* **`SeafoamIslands_B4F`（从 B3F 摔下来时 var = 1）**：它的 OnTransition 在资产里
  `runnable=false`，原作那条脚本依赖的 special 还没实现；端口这段是**顶替**，不是镜像。

## 三、测试

`cycling_road_vars_and_both_gate_houses` 的最后一档改成"自行车用真旗标"：
`set_flag("FLAG_GOT_BICYCLE")` + `enter_map` → 断言 `VAR_TEMP_1 == 1`（地图脚本自己
disarm 的）→ 骑过去不被拦。Cinnabar 的三个用例不用改就过——它们读的是端口拼写那份
镜像，真旗标由同一处 `set_flag` 一起立。

## 四、电池

- `cargo test -p firered-app --lib`：**1207 passed / 0 failed / 5 ignored**
- `cargo test -p firered-data --lib`：**305 passed**
- 内容回归：**24/24**；通流程回归：**11/11**
- 审计：`extract_object_scripts.py --check` "up to date"；`verify_script_coverage.py`
  尾行不变（early-game 34 maps / 6 hand-written、applymovement 1977 sites 0 missing、
  story_text 191 行 0 问题）。

## 五、下一步

1. 继续这个口径：`Route20` 那处先补 `FLAG_STOPPED_SEAFOAM_B3F/B4F_CURRENT` 的读写同步，
   再决定 `boulder_moves` 的归属；Vermilion 垃圾桶那条**交互**路是下一个值得做的
   "整条回语料"（它同时解锁 beams 的镜像删除）。
2. 交互分支里剩下的手写体（M750 量出约 110 条）按同一判据继续筛。
3. 队列里仍是非前期的音频中间档与 Elite Four / Champion mugshot。

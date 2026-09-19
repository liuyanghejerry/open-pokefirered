# M757 — 海角小屋那台 PC：摄像机对象 + 传送门动画，最后一段手写场景回语料

M754 把 `Route25_SeaCottage_EventScript_Computer` 拆成"PC 半段仍手写、票归比尔"时，
记下的 gap 是 `special SpawnCameraObject` 与传送门动画。这一轮把这两样补成真机制，
PC 那半段也就回语料了——这张图不再有手写场景。

## 一、摄像机对象（`LOCALID_CAMERA`）

原作的 `SpawnCameraObject`（src/field_specials.c:318-323）在玩家那一格生成一个
**看不见**的对象事件（`OBJ_EVENT_GFX_YOUNGSTER` + `invisible = TRUE`），然后
`CameraObjectSetFollowedObjectId` 让镜头跟着它；`RemoveCameraObject`（:325-330）把镜头
还给玩家并删掉对象。场景里的镜头推移就是 `applymovement LOCALID_CAMERA, …`。

端口原来只有 `camera_locked: bool`（"镜头不跟人"），是给自己的过场用的——所以语料里
`applymovement LOCALID_CAMERA` 根本无处落。现在：

* 新增 `camera_object: Option<(f32, f32)>`（对象事件的像素位置）与
  `spawn_camera_object` / `remove_camera_object`，两个 `special` 接上去；
* `CutsceneStep::CameraLock(on)` 走同一对函数（端口自己的过场因此也拿到了真对象）；
* `script_object_arg` 认 `LOCALID_CAMERA`，`applymovement` 生成一个 **camera** 的
  `MovementTask`；这个任务只吃 `walk_*`（其余指令只花自己的帧——那个对象没有精灵、
  没有朝向、也不挡路），步子照同样的插值走，落点写回 `camera_object`；
* `center_camera` 的取舍：有对象且镜头锁着 → 跟对象；锁着但没对象（端口自己的场景）
  → 原地不动；否则跟玩家。

## 二、传送门动画（两个 special）

原作 `AnimateTeleporterHousing` / `AnimateTeleporterCable`
（src/special_field_anim.c:223-345）是 `CreateTask` 出来的 16 帧状态机，用
`MapGridSetMetatileIdAt` 改机器自己的两块砖：

* `PlayerGetDestCoords` + 偏移选机器：右台 `+6, -5`、左台 `-1, -5`（`VAR_0x8004` 选），
  电缆球的起点是 `+4, -5`；
* 外壳：13 个状态，偶数态写黄灯 + 半亮门（0x2B5 / 0x2B7），奇数态写红灯 + 全亮门
  （0x2B6 / 0x2B8），第 13 态写定格的绿灯与普通门（0x28A / 0x296）后自毁；
* 电缆：球（0x2B9 / 0x2BA）每次往左挪一格、身后留下普通电缆（0x285 / 0x2B4），
  四格之后自毁。

元砖号直接从 `include/constants/metatile_labels.h:176-185` 抄（和 Game Corner 海报那处
同一个做法），并且**对着地图数据核过**：海角小屋现在的 (10,1)/(10,3) 本来就是
0x28A/0x296——正是动画最后写回的那一对，所以"动画结束"与"地图原样"是同一个状态。

## 三、抽取器的白名单 + 场景交回

四个 special 进了 `scripts/extract_object_scripts.py` 的 `SPECIALS`，重新生成资产后
`Route25_SeaCottage_EventScript_Computer` 变成 `runnable=true, gap=None`（触发器表
471 条可跑）。`bill_pc_interact` 按 M754 的形状换成"先让执行器接手、手写留兜底"。

顺带核出一处归属：`FLAG_HIDE_NUGGET_BRIDGE_ROCKET` 是**比尔给票那一行**写的
（`BillGiveSSTicket`，scripts.inc:102-105），不是分离系统那把；手写版当年提前设了它，
测试跟着挪到"拿到票"之后。

`verify_script_coverage.py` 的"前期手写脚本"计数从 **8 掉到 6**——这就是这一轮与 M754
两轮把前期脚本交回语料的结果。

## 四、测试

* 新增 `the_camera_object_pans_the_view`：对象生成在玩家那一格、`applymovement
  LOCALID_CAMERA`（用脚本自己那条 `…_Movement_CameraPanToTeleporters`：上两格右两格）
  把镜头挪走而**玩家不动**、`RemoveCameraObject` 之后镜头又跟玩家。
* 新增 `the_teleporter_task_redraws_its_tiles`：黄灯/半亮门 → 16 帧后红灯/全亮门 →
  13 态后自毁并停在绿灯/普通门；电缆那条把球从机器挪出去、身后留普通电缆。
* `bill_hands_over_the_ss_ticket` 改成驱动 PC 的整段脚本（几百帧的延迟、蜂鸣与动画），
  并断言 `RemoveCameraObject` 与传送门任务都收干净；`bills_pc_opens_the_favorite_mon_list`
  改成先 `FLAG_GOT_SS_TICKET` 再 `enter_map`（`RETURN_AFTER_SS_TICKET` 是
  `FLAG_TEMP_3`，由小屋自己的 OnTransition 设——原作就是这么分层的）。

## 五、电池

- `cargo test -p firered-app --lib`：**1207 passed / 0 failed / 5 ignored**
- `cargo test -p firered-data --lib`：**305 passed**
- 内容回归：**24/24**；通流程回归：**11/11**
- 审计：`extract_object_scripts.py --check` "up to date"；
  `verify_script_coverage.py` 尾行：early-game 34 maps / **6 hand-written**、
  applymovement 1977 sites 0 missing、story_text 191 行 0 问题；`--calibrate` 4/4。

## 六、下一步

1. `PalletTown_EventScript_SignLady`（前期的过场，端口自己有 cutscene 与测试）——核一遍
   是不是也该回语料。
2. 交互分支里剩下的手写体（M750 量出约 110 条）继续按同一判据筛；`local_ids.rs` 那种
   "var 装 localId" 的句柄现在也支持了，之前因此被挡下的脚本可以再扫一遍。
3. 音频中间档与 Elite Four / Champion 的 mugshot（非前期，仍排队）。

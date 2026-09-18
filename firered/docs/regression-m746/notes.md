# M746 — `applymovement` 的"没这条序列"不再无声

原本要把 M745 的下一步（捡球后球体当场消失）核一遍，先去看
`ScrCmd_removeobject`：原作 `RemoveObjectEventByLocalIdAndMap`
（src/event_object_movement.c:1520-1526）第一件事就是
`FlagSet(GetObjectEventFlagIdByObjectEventId(...))` —— 撤对象和置它自己的隐藏旗标
是同一句话，而端口的 `remove_object` 早就同时做了这两件事，所以那条**不是缺口**。

顺着"无声的缺口"这个线索查了下一类：`applymovement`。语料里 1362 处
`applymovement`，而 `assets/movements.json` 只抽了 30 条共享 + 10 张地图
（`extract_movements.py` 的 `MAPS` 是一份手工清单：**"端口今天真的会播这些场景"**）
—— 清单外的地图上，序列查不到，执行器就什么都不做：场景照跑，动作没有。

## 一、这一轮做了什么

- `extract_movements.py`：`MAPS` 补上**前期**用得到动作的 4 张地图 ——
  `CeruleanCity`（对手离场）、`MtMoon_B2F`（米格尔去化石）、`Route24`（火箭队员
  走近/退回）、`Route25_SeaCottage`（比尔传送机与镜头横移）—— 一共多抽 19 条序列。
  资产里原来的 11 张地图一个不动。
- `applymovement` 缺失不再无声（M742 文本缺口的同一条思路）：执行器把它记进
  `FireRedGame::script_gaps`（原 `script_text_gaps`，现在文本与动作两条路共用），
  debug 构建下打印 `script gap: `X` is not in the corpus`。
- 审计新增一条**会跑的检查**：`verify_script_coverage.py` 读 `movements.json`，
  对前期 34 张地图里每个可运行脚本的每一处 `applymovement`，要求标签落在
  **该图自己的序列**或**共享集**里。现在报：

  ```
  early-game applymovement labels: 361 sites, 5 kept to the port's own path, 0 missing
  ```

  那 5 条都是同一个标签：`Movement_CutTreeDown`（`cut_tree` + `step_end`，
  data/scripts/movement.inc）。它进的是新的 `EARLY_HAND_MOVEMENTS` 记录表 ——
  树的倒下是端口自己跑的特效（`FLDEFF_CUT_TREE`），**这是决定不是缺口**，
  和脚本侧 `EARLY_HAND_WRITTEN` / `EARLY_OUT_OF_SCOPE` 同一套做法。

## 二、测试

- 新增 `a_movement_label_the_asset_lacks_is_recorded`：真的前期序列
  （`CeruleanCity_Movement_RivalExit`）会进 `movements` 队列且没有缺口记录；
  换一个资产里没有的标签则什么也不播、缺口被具名。
- 审计行与 `--calibrate`（4/4）、`extract_movements.py --check` 都进闸门。

## 三、电池

app **1204** / data **305** / content 23/23 / playthrough 11/11。

## 四、下一步（按顺序）

1. 同一条"清单驱动"的线索再看一遍：`extract_movements.py` 的 `SHARED_FILES`
   （`data/scripts/*.inc` 里带动作标签的还有几个，比如
   `data/scripts/itemfinder.inc` 的"发现道具"挥手）与后期地图的清单。
2. 音频 ADPCM（2–4 kHz 的 8 首提到 8 kHz+）。
3. Elite Four / Champion 的 mugshot。

# M766 — 钓鱼对齐：从"一帧掷点"到原作的任务状态机

前期给旧钓竿的市民（枯叶市 1 号民居）之后，钓鱼这条线上端口只有两处手写体：背包里用竿
直接掷一次表 + 面水按 A 也掷一次。两者都**不是原作**：FRLG 的竿子只能从背包用
（`FieldUseFunc_Rod`），而且咬钩之后还有一整套"甩竿→等一秒→点阵→咬钩→上钩→按 A→
遭遇"的任务。这一轮把它照 `Task_Fishing` 重写成状态机。

## 一、原作执行层（照抄用）

- `FieldUseFunc_Rod` / `CanFish`（src/item_use.c:286-320）：面向可钓的水才成立（瀑布不行、
  水下不行），否则 `PrintNotTheTimeToUseThat`（"OAK: {PLAYER}! This isn't the time to use
  that!"，src/strings.c:188）。
- `StartFishing(ItemId_GetSecondaryId(itemId))`（src/field_player_avatar.c:1679）：竿号
  0 旧 / 1 好 / 2 超（src/data/items.h:4010-4040 的 `secondaryId`）。
- `Task_Fishing` + `sFishingStateFuncs`（:1643-1960）：16 个状态，`while (…(task));`
  ——**返回 TRUE 的状态同帧继续跑**，这是"一帧里连过好几个状态"的来源。
- `FishingWildEncounter` / `GenerateFishingEncounter`（src/wild_encounter.c:294-302、
  :519-524）：上钩之后**没有遭遇率检验**，槽位与等级各掷一次，钓上来的怪是保证的。
- `DoesCurrentMapHaveFishingMons`（:509-517）与 `Random() & 1`（:1785）：咬钩的掷点是
  一次**硬币**（地图没有钓鱼表时连这次掷点都不花——短路）。

## 二、端口改了什么

| 位置 | 之前 | 现在 |
|---|---|---|
| 背包用竿（`use_bag_item_on_mon`） | 面向水就一帧掷表，中则直接排队遭遇 | `can_fish()` → `start_fishing()`；朝向不对回 `NOT_THE_TIME_MESSAGE` |
| 面水按 A | "自动挑最好的竿"再掷一次（原作没有这条捷径） | 删掉：A 对水面什么也不做 |
| 遭遇掷点 `roll_fishing` | 先做一次遭遇率检验（会多花一次随机数、可能空手） | 改名 `fishing_encounter`，去掉率检验，顺序=槽位一次+等级一次；`rng.next(101)` → `next(100)`（原作是 `% max(…)= %100`） |
| 新增 `Fishing` 状态机 | 无 | 16 个状态逐条对应 `Fishing1..Fishing16`，含 60 帧等待、20 帧一个点、`reelTimeouts`、再来一轮的概率表、三句原串 |
| 窗口 | 无（只有 notice 横幅） | `LoadMessageBoxAndFrameGfx(0, TRUE)` 的标准场地框：点阵按 `x = tNumDots * 12, y = 1` 一个 12 像素地排，三句原串按玩家文字速度打印、`{PAUSE_UNTIL_PRESS}` 等一次按键 |
| 锁场 | 无 | `Fishing1` 的 `LockPlayerFieldControls` + `preventStep` → 端口的 `script_lock`，`Fishing11/Fishing16` 各自解锁 |
| 统计 | 无 | `IncrementGameStat(GAME_STAT_FISHING_CAPTURES)`（:523） |
| 背包页 | 用竿后背包还开着 | 用竿时关掉（原作把场地回调从背包换走，`SetUpItemUseOnFieldCallback`） |

`Random()` 与端口的 `EncounterRng` 是同一支 LCG（`state * 1103515245 + 24691`，取高 16 位，
src/random.c:11-15），所以"第几次掷点"是可以逐次对齐的——单元测试就是按这个挑种子。

## 三、原作里的两个"死状态"（这条值得记）

FRLG 的 `Fishing7`（状态 6，`FISHING_GOT_BITE`）只做 `task->tStep += 3` 就跳到
`FISHING_ON_HOOK`（9）——也就是说：

- `Fishing8`（`FISHING_WAIT_FOR_A`，状态 7，`reelTimeouts[3] = {36, 33, 30}` 的收线窗）
- `Fishing9`（`FISHING_CHECK_MORE_DOTS`，状态 8，再来一轮的点阵）

**在 FRLG 的正常流程里到不了**：状态 7/8 只能从 6 或 7 进入，而 6 直接跳 9。对照
pokeemerald 同一处（Emerald 的 `Fishing_GotBite` 打 `gText_OhABite` 然后 `tStep++` 进
`Fishing_WaitForA`）可以看出这是红绿删掉咬钩窗口后留下的遗留代码：pokefirered 的
`src/strings.c` 里**根本没有** `gText_OhABite`，FRLG 的咬钩没有文字、也没有按键窗口。

端口的处理：状态 7/8 照样按原样镜像（结构一一对应），但注释里写明"FRLG 自己的流程到不了
这里"，文档里也记一笔。将来若要从 ROM 里实测确认，这条是第一个要验的。

## 四、留着的差距（都没在本轮硬做）

1. **没有钓鱼动画**：`StartPlayerAvatarFishAnim`、`GetFishingBiteDirectionAnimNum`、
   `GetFishingNoCatchDirectionAnimNum`、`AlignFishingAnimationFrames` 都要玩家精灵的钓鱼
   帧，端口的玩家精灵没这套图。状态机的"动画结束"判定（`Fishing15` 的 `animEnded`）因此
   按"总是结束"处理。
2. **`CanFish` 的冲浪臂**：端口没有 `PLAYER_AVATAR_FLAG_SURFING` 状态（会冲浪的队伍直接走
   到水面上），所以两臂合成同一条水面判定。
3. **水面判定用的是遭遇类型**：原作 `IsPlayerFacingSurfableFishableWater` 读
   `METATILE_ATTRIBUTE_TERRAIN` 的水位，导入器还没带这个属性，端口用
   `encounter_type_at(…) == 2`（既有的做法）。
4. **拒绝用竿的消息走 notice 横幅**：原作是场地消息框（`DisplayItemMessageInCurrentContext`），
   端口背包类消息一律走横幅（既有约定），本轮没动。
5. 上一节的两个死状态、以及"咬钩文字"（FRLG 没有）都按现状记录。

下一步（留给后面的轮次）：

- **视觉 oracle 还没有钓鱼场景**：要拿 ROM 的同一帧比像素，ROM 那侧需要一个"带竿、面
  水、正处在点阵阶段"的存档（`visual_oracle.py` 的 ROM 侧走 mGBA + 存档），这轮没做。
- **钓上来的怪没有槽位信息**：`GenerateWildMon(species, level, slot)` 的 `slot` 只有 UNOWN
  一处用到（`sUnownLetterSlots[chamber][slot]` 决定字母，src/wild_encounter.c:226-240），
  端口的遭遇对 `(species, level)` 不带槽位——要做七岛遗迹的字母 Unown 时得先把它接上。
  另外这次调用里还有第三支随机数（`Random() % NUM_NATURES` 的性情）在造怪环节，
  端口造怪的随机数次序是不是逐支对齐，属于 M738 那条线，本轮没验。

## 五、电池

- `cargo test -p firered-app --lib`：**1215 passed / 0 failed / 5 ignored**（+4 条钓鱼单测）
- `cargo test -p firered-data --lib`：**305 passed**
- 内容回归：**28/28**（新增 `fishing-old-rod-cast-and-hook`：真输入从背包用竿 → 点阵 →
  硬币 → 上钩按 A → 遭遇 MAGIKARP Lv5，或"Not even a nibble"按 A 收场）
- 通流程回归：**11/11**
- 审计三件套：本轮没动语料/资产/抽取器，`extract_object_scripts --check` 仍 up to date。

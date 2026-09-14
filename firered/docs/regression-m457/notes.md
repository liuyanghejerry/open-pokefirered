# M457 — 引擎自身流程补上 mon 的"出身"（OT / 遇见地 / 遇见等级）

M453–M456 把摘要页四个页面做完，但页面要显示的 `ot_name` / `met_place` / `met_level`
一直是**只有调试通道能填**——引擎自己的赠予/购买/收服流程都不写（notes 里连记了三轮
"记档"）。本轮把这条数据链补上。

## 依据

`CreateBoxMon`（`src/pokemon.c:1770`）给**每一只游戏造出来的宝可梦**写：

- `MON_DATA_OT_ID`：OT_ID_PLAYER_ID 时取 `gSaveBlock2Ptr->playerTrainerId`；
- `MON_DATA_OT_NAME`：`gSaveBlock2Ptr->playerName`；
- `MON_DATA_MET_LOCATION`：**`GetCurrentRegionMapSectionId()`**——即"造它的那张地图"对应的
  region map 区（摘要页备忘行印的正是这个区的名字，如 "PALLET TOWN"）；
- `MON_DATA_MET_LEVEL`：造它时的等级。

## 实现

- `Game::stamp_mon_origin(&self, mon)`：用 `player_name` / `trainer_id` /
  `region_map::section_of_map(self.map.name())` / `mon.level` 填那四个字段；
- 挂到引擎自己的造怪点：
  - **赠予/购买**（宝可梦中心柜台、游戏城兑币）走 `roll_gift_personality` —— ROM 里
    personality 与 OT/遇见数据本来就是同一处写的；
  - **收服**：`Battle::finish` 把收服的野生怪推进队伍之后（野生怪本身没有这些字段，
    和 ROM 一样，是"进队"时按 CreateBoxMon 的规则补齐）；
  - **`give_pokemon` 调试通道**：先按引擎规则填，再让显式参数覆盖——于是 test/oracle
    仍能把 ROM 存档那只的值钉住；
  - **Shedinja**：克隆出来时同样按当前地图/等级补齐。
- 蛋（`is_egg`）不填：ROM 给蛋写的是 METLOC_SPECIAL_EGG，等蛋孵化时才写"孵化地"，
  本移植的蛋页还没做，记档。

## 测试

`game::tests::mons_made_by_the_engine_carry_their_origin`：
玩家名/训练家 ID/首页地图 → 赠予路径得到 `RED` / `0x12345678` / "PALLET TOWN" / Lv5；
瞬移到常磐市后造的怪得到 "VIRIDIAN CITY"；调试通道的显式值覆盖引擎默认值。

**`cargo test` 724 全绿**（app 560 + data 164，另 4 ignored）。

## 电池

十五个 oracle 场景（含摘要页四页）**全部 pass**、校准 3/3、内容回归 11/11、
playthrough m01–m05 均未受影响——调试通道的注入值优先，所以对照帧逐像素不变。

## 未做

- 蛋的遇见数据（METLOC_SPECIAL_EGG / 孵化地）；
- 摘要页的翻页动画（BG hofs 平移）与选招/遗忘模式（M455/M456 记档的余量）；
- 断点：`met_place` 里存的是**区的显示名**（如 "PALLET TOWN"），与 ROM 存的区 id
  不同——显示上等价，若以后要按区 id 做逻辑（如 3 岛的地图事件）要再补表。

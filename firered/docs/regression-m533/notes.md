# M533 — 个体体型与记录系统（`src/pokemon_size_record.c`）

M532 的 notes §6 把 Route 12 的巨鲤记录牌挂在"需要体型系统"上。这轮把体型按
decomp 实现出来，两处记录员（Route 12 的巨鲤、六岛的赫拉克罗斯）连同墙上的
记录牌一起接上；台词表 **144 → 158 行**（`scripts/verify_story_text.py`
逐字节校验 **0 diff**、注错校准 **3/3**）。

## 一、尺寸算法（`src/pokemon_size_record.c`，逐条标行号）

**结论先说**：体型**不是**从 IV 直接算长度，而是

```
hash  = f(性格字, 6 项个体值)          # 16 位，只有 65,536 种
size  = 图鉴身高(dm) × 表值(hash) / 10  # 毫米
显示  = size × 100 / 254 → "NN.N" 英寸  # UNITS_IMPERIAL
```

1. **哈希**（`GetMonSizeHash`，**:47-60**）：`personality` 读进 u16（只取低 16 位），
   六项个体值各 `& 0xF`（个体值 0-31，只有低半字节参与）：
   ```
   hibyte = (atkIV ^ defIV) * hpIV    ^ (personality & 0xFF)
   lobyte = (spAtkIV ^ spDefIV) * speIV ^ (personality >> 8)
   hash   = hibyte << 8 | lobyte
   ```
   两个半字节都在 0..255 内（乘积 ≤ 225），所以哈希就是一个 u16。
2. **档位**（`TranslateBigMonSizeTableIndex`，**:62-72**）：从第 1 行起找第一个
   `hash < unk4` 的行，取**前一行**；都比不过就取第 15 行（表长 16）。
3. **尺寸表**（`sBigMonSizeTable`，**:18-36**）——`(unk0, unk2, unk4)` 十六档：
   `(290,1,0) (300,1,10) (400,2,110) (500,4,310) (600,20,710) (700,50,2710)
   (800,100,7710) (900,150,17710) (1000,150,32710) (1100,100,47710)
   (1200,50,57710) (1300,20,62710) (1400,5,64710) (1500,2,65210) (1600,1,65410)
   (1700,1,65510)`。`unk4` 是这一档的哈希下界，`unk2` 是"每多一个大档位加多少
   hash"，`unk0` 是这一档的长度系数。
4. **尺寸**（`GetMonSize`，**:74-89**）：
   `size_mm = dex_height_dm × (unk0 + (hash - unk4) / unk2) / 10`
   （整除；`dex_height_dm` 来自 `GetPokedexHeightWeight(…, 0)`，**src/pokedex.c:11-22**、
   `struct PokedexEntry.height` 注释写明"in decimeters"，**include/pokedex.h:105**）。
5. **显示**（`FormatMonSizeRecord`，**:91-102**，`UNITS_IMPERIAL` 下）：
   `size = size × 100 / 254`（毫米 → 十分之一英寸），再打印
   `size/10` + `gText_DecimalPoint` + `size%10` —— 所以牌子上是**英寸，一位小数**。
6. **比对**（`CompareMonSize`，**:104-144**）：返回
   `0` 队伍序号越界（脚本里 `goto_if_ge VAR_RESULT, PARTY_SIZE` 自己处理）、
   `1` 是蛋或不是这个物种、`2` 比纪录小、`3` **新纪录（把 hash 写回记录变量，
   :139！记录里存的是哈希不是尺寸）**、`4` 与纪录完全相同。
7. **记录初值**（`DEFAULT_MAX_SIZE`，**:9**）：**0** —— 也就是说"还没有纪录"时
   纪录值 = 0，对应表 0 档（哈希 0）的最小尺寸（MAGIKARP = 261 mm = 10.2 英寸）。
8. **两个记录变量**（`InitMagikarpSizeRecord` / `InitHeracrossSizeRecord`，
   **:155-190**）：`VAR_MAGIKARP_SIZE_RECORD`、`VAR_HERACROSS_SIZE_RECORD`；
   读出来打印的入口是 `GetMonSizeRecordInfo`（**:147-153**，同时把物种名放进
   `gStringVar1`、尺寸放进 `gStringVar3`）。

**"体型还影响别处吗"**：`include/pokemon_size_record.h` 里还声明了 Seedot/Lotad
两组（RSE 遗留，FRLG 的 .c 里没有实现），`GiveGiftRibbonToParty`（**:193**）是
神秘礼物脚本用的缎带、不是体型。**FRLG 里用体型的只有两处**：
`Route12_FishingHouse/scripts.inc:30-100`（巨鲤）与
`SixIsland_WaterPath_House1/scripts.inc:3-76`（赫拉克罗斯）——两处都是
`DoesPlayerPartyContainSpecies` → `special ChoosePartyMon` → `special
CompareMagikarpSize`/`CompareHeracrossSize` 的四态分支 + 墙上记录牌。

## 二、端口实现

### 数据层（新 `crates/firered-data/src/size_record.rs`）

`SIZE_TABLE`（16 档原值）、`size_hash`、`table_index`、`mon_size_mm`、
`format_size`、`compare`（四态 + 新纪录写回 hash）、`record_size_text`，
以及 `RecordKeeper`（物种 / 图鉴身高 / 记录变量 / 奖励道具）：
MAGIKARP 9 dm + `VAR_MAGIKARP_SIZE_RECORD` + NET BALL、
HERACROSS 15 dm + `VAR_HERACROSS_SIZE_RECORD` + NEST BALL。

### 端口接线（`crates/firered-app/src/game.rs`）

- 新 `PartyPick::SizeRecord(bool)`（`false` 巨鲤 / `true` 赫拉克罗斯）：原型是
  脚本里的 `special ChoosePartyMon`，两处记录员共用 `size_record_talk`。
- `size_record_talk` 跑 1→4 的四态（含脚本自己那条"还没写过纪录时，比不过也算
  新纪录"的直落：`…_NotRecordMagikarp` / `…_ShownSmallHeracross` 里的
  `goto_if_unset FLAG_GOT_RECORD_SETTING_*`），新纪录时写记录变量 + 置旗标 +
  发 NET BALL / NEST BALL，并把记录里那条"继续给我看更大的"接在同一段对话后。
- **判定码进 `VAR_TEMP_1`**（0 = 队伍里没这个物种，1-4 与 `CompareMonSize` 的
  返回值同号），这样台词表每一行的条件就是脚本里那句
  `goto_if_eq VAR_RESULT, N`。
- 两处记录员 NPC（`Route12_FishingHouse_EventScript_FishingGuruBrother` 在拿到
  SUPER ROD 之后走测量流程、`SixIsland_WaterPath_House1_EventScript_Beauty`）与
  两块牌子（`…_MagikarpRecordSign` / `…_SizeRecord`：旗标未置 → "空白图表"，
  置了 → 打印纪录）。
- `{STR_VAR_2}`（刚量的这只）与 `{STR_VAR_3}`（纪录）由 `size_record_talk` /
  牌子处理器填进台词表那一行。

### 台词（14 行，全部逐字节校验）

| 脚本 | 条件 | 文本 |
|---|---|---|
| `Route12_FishingHouse_EventScript_NoMagikarpInParty` | `VarEq("VAR_TEMP_1", 0)` | `TryFishingBringMeMagikarp` |
| `…_NotMagikarp` | `VarEq("VAR_TEMP_1", 1)` | `DoesntLookLikeMagikarp` |
| `…_NotRecordMagikarp` | `VarEq("VAR_TEMP_1", 2)` | `HmmXInchesDoesntMeasureUp`（`{STR_VAR_2}`/`{STR_VAR_3}`） |
| `…_NewRecordMagikarp` | `VarEq("VAR_TEMP_1", 3)` | `WhoaXInchesTakeThis` |
| `…_TieRecordMagikarp` | `VarEq("VAR_TEMP_1", 4)` | `HuhXInchesSameSizeAsLast` |
| `…_MagikarpRecordSign` | `FlagUnset("got_record_setting_magikarp")` | `BlankChartOfSomeSort` |
| `…_MagikarpRecordSignRecordSet` | `FlagSet("got_record_setting_magikarp")` | `MostGiganticMagikarpXInches`（`{STR_VAR_3}`） |
| `SixIsland_WaterPath_House1_EventScript_NoHeracrossInParty` | `VarEq("VAR_TEMP_1", 0)` | `LoveItNeedItHeracross` |
| `…_ShownNonHeracross` | `VarEq("VAR_TEMP_1", 1)` | `ThisWontDo` |
| `…_ShownSmallHeracross` | `VarEq("VAR_TEMP_1", 2)` | `ItsXInchesYInchesWasBiggest` |
| `…_ShownBigHeracross` | `VarEq("VAR_TEMP_1", 3)` | `ItsXInchesDeserveReward` |
| `…_ShownTiedHeracross` | `VarEq("VAR_TEMP_1", 4)` | `ItsXInchesSameAsBefore` |
| `…_SizeRecord` | `FlagUnset("got_nest_ball_from_water_path_house_1")` | `BlankChartOfSomeSort` |
| `…_SizeRecordNonEmpty` | `FlagSet("got_nest_ball_from_water_path_house_1")` | `BiggestHeracrossIsXInches`（`{STR_VAR_3}`） |

## 三、测试（app 814、data 223）

| 测试 | 断言 |
|---|---|
| `size_record::tests::the_size_hash_masks_ivs_and_both_personality_bytes`（data） | 全 15 个体值 → 哈希就是性格字两字节（低字节进高半）；个体值按 `& 0xF` 掩码；手算例 `size_hash(0x0034, [15;6]) == 0x3400`、`size_hash(0, [15,1,0,0,0,0]) == 0x0F00` |
| `the_table_index_follows_the_unk4_boundaries`（data） | 边界 0/9/10/110/17710/65535 → 档 0/0/1/2/7/15 |
| `magikarp_sizes_run_from_the_floor_to_the_ceiling`（data） | 哈希 0 → 261 mm = "10.2"；13,330 → 770 mm = "30.3"；65,535 → 1552 mm = "61.1"；同哈希下 HERACROSS（15 dm）= 2587 mm |
| `comparing_a_mon_answers_the_four_verdicts`（data） | 新纪录写回哈希、更小不写、相同为平局、异种与蛋都判 1 |
| `the_chart_prints_the_record`（data） | 牌子文本走同一公式（巨鲤 10.2 / 30.3、赫拉 50.5） |
| `magikarp_size_record_flow`（app） | 空图表 → 队伍无巨鲤那句 → 大巨鲤（性格 0x1234 + 满个体）→ **30.3 英寸 + NET BALL + 记录变量 = 13330** → 同一只 → "same size as the one I saw before" → 小巨鲤（哈希 0）→ "10.2 … doesn't measure up to the 30.3-inch one" → 选到非巨鲤 → "doesn't look much like" → 牌子变成 "The most gigantic MAGIKARP … 30.3 inches!" |
| `heracross_size_record_flow`（app） | 无赫拉 → 那首小诗；有赫拉（同哈希）→ "50.5 inches" + NEST BALL + 记录 + 牌子 |

## 四、证据

```text
cargo test -p firered-data -p firered-app
  → app 814 passed（M532 812 + 2）/ data 223 passed（M532 218 + 5）
cargo test -p firered-app --features audio → app 822 passed（814 + 8）
python3 scripts/verify_story_text.py              → 158 行 0 diff
python3 scripts/verify_story_text.py --calibrate  → 3/3 injected faults detected
python3 scripts/content_regression.py --output /tmp/m533-content → 13/13
python3 scripts/playthrough_frlg.py --output /tmp/m533-play      → m01–m05 pass
python3 scripts/visual_oracle.py --output /tmp/m533-vo           → 18 场景 pass、校准 3/3
```

## 五、没能验证的部分（如实说明）

- **"真正的随机性"**：体型完全由性格字与个体值决定（哈希 16 位），同种子同结果
  ——端口用的是存档里的 `personality`/`ivs`，与原作同源；但**没有真机 A/B**
  比对过某只具体怪物的英寸数。
- **记录变量的语义**：原作记录里存的是**哈希**（`CompareMonSize` 写回
  `sizeParams`），端口照做；牌子显示时再走一遍公式，所以"同一只再来"判平局
  是按哈希比的，不是按显示出来的英寸数（两个不同哈希可能显示成同一个英寸数，
  那会被判"更小/更大"而不是平局——这是原作的行为，端口保留）。
- **`ChoosePartyMon` 的界面**：端口复用的是自己的队伍选单（`PartyPick`），
  原作的 `special ChoosePartyMon` 界面细节（光标样式、B 键取消的返回值）没有
  逐帧比对；取消（B）在端口里是"什么都不说"，与脚本的 `…_CancelShowMon` 一致。
- **背包满**：`…_NoRoomForNetBall` / `…_NoRoomForNestBall` 走不到（端口无容量
  模型），与 M532 记录的口径相同。

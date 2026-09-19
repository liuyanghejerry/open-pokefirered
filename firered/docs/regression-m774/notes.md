# M774 — 两只尺寸记录 NPC 回语料：`CompareMonSize` 那套

Route 12 钓鱼屋的师父弟弟（量 MAGIKARP）和六岛水路屋里的 HERACROSS 爱好者，原本是端口手写的
分支：查队伍、报文本、给球。原作是**一张共用表** `src/pokemon_size_record.c` 加两段脚本，两边
共用同一份比较逻辑（`CompareMonSize`），差别只在物种、记录变量、奖励和文本。这一轮把那四个
入口（读记录信息 ×2、比较 ×2）补上，两条脚本一起接进执行器。

## 一、原作执行层（照抄用）

- `CompareMonSize`（src/pokemon_size_record.c:104-153）：入参物种 + 记录变量指针，
  **被比较的槽位取 `gSpecialVar_Result`**（脚本先 `specialvar VAR_RESULT, DoesPlayerPartyContainSpecies`
  再 `special ChoosePartyMon` 写 `VAR_0x8004`，然后 `copyvar VAR_RESULT, VAR_0x8004`）：
  - 槽位 ≥ `PARTY_SIZE` → 0（脚本判 `DontShowMon`，一句不说就收场）
  - 蛋或物种不符 → 1
  - 相等 → 4；更小 → 2；更大 → 写入记录并返回 3
  - **两条 `FormatMonSizeRecord` 的顺序是坑**：`gStringVar3 = 旧记录`、`gStringVar2 = 本次测量`。
    所以 `…_ItsXInchesDeserveReward` 里的 `{STR_VAR_2}` 是**这次**的量法，而
    `…_ItsXInchesYInchesWasBiggest` 里的 `{STR_VAR_2}` 是这次、`{STR_VAR_3}` 是旧纪录。
- `GetMonSizeRecordInfo`（:160-191）：`gStringVar1 = 物种名`、`gStringVar3 = 记录尺寸`。
- 记录变量存的是 **`GetMonSizeHash` 的 16 位哈希**（`personality ^ (ivs 拼出的 6 位…)`），
  不是英寸；英寸是 `GetMonSize` 从哈希算出来的（`size * 100 / 254` 那段，换算成
  "整数.小数" 两位字符串）。
- 两个奖励分支都**只看旗标**：`…_ShownSmallHeracross` / `…_ShownTiedHeracross` 在
  `FLAG_GOT_*` 未设时**都跳去 `…_ShownBigHeracross`**（照给一个球）。空记录是
  `DEFAULT_MAX_SIZE = 0`（:9，即最小尺寸），所以第一次量几乎总走 `结果 3` 那条；能走到这个
  回退的是"哈希也是 0、和空记录打平"的边角（`结果 4`，此时记录不会被改写，仍是 0）。
- 奖励：`setflag FLAG_GOT_NEST_BALL_FROM_WATER_PATH_HOUSE_1` → `msgbox` →
  `giveitem ITEM_NEST_BALL` → FALSE 再补一句 `YourBagIsFull`。MAGIKARP 那边是
  `FLAG_GOT_RECORD_SETTING_MAGIKARP` + `ITEM_NET_BALL`，脚本形状一致。

## 二、端口改了什么

| 位置 | 之前 | 现在 |
|---|---|---|
| `special CompareMagikarpSize` / `CompareHeracrossSize` | 无 | 落地：写 `gSpecialVar_Result`（0/1/2/3/4），新纪录时写回记录变量，**并且**照原作把 `script_strings[1]`（STR_VAR_2）= 本次、`script_strings[2]`（STR_VAR_3）= 旧纪录 |
| `special GetMagikarpSizeRecordInfo` / `GetHeracrossSizeRecordInfo` | 无 | 落地：`script_strings[0] = 物种名`（STR_VAR_1）、`script_strings[2] = 记录尺寸`（STR_VAR_3） |
| A 键分支（两处） | 手写：查种、报文本、给球 | 先 `start_object_script`（语料），不成就回手写 |
| `FLAG_GOT_SUPER_ROD` / `FLAG_GOT_RECORD_SETTING_MAGIKARP` / `FLAG_GOT_NEST_BALL_FROM_WATER_PATH_HOUSE_1` | 没同步到端口的小写拼法 | `set_flag` 里各加一条同步（墙上图表与手写兜底读的是小写拼法） |
| 抽取器 | — | `SPECIALS` +4，重生成：两条脚本从 `runnable: false` 变 true（object scripts 1231 → **1233**，gap 列表 19 → **17** 条；trigger scripts 474 → 476） |

用到的数据侧已有件：`firered_data::size_record::{MAGIKARP_KEEPER,HERACROSS_KEEPER}`、
`MAGIKARP_RECORD_VAR` / `HERACROSS_RECORD_VAR`、`record_size_text`、`compare()`——本轮只是把它们
接上执行层。

## 三、留着的差距

1. **`GetMonSize` 的换算**照 M773 之前就有的口径（`size * 100 / 254`，两位小数），没有按
   世代分支（Hoenn 的浮点版）。
2. 手写分支保留为兜底（与 M768-M773 同一政策）。
3. 同一族里还没回语料的：无（这两个是 `size_record.c` 的四个入口全部）。

## 四、电池

- `cargo test -p firered-app --lib`：**1219 passed / 0 failed / 5 ignored**（两条既有用例重写成
  真按键跑语料：`magikarp_size_record_flow`、`heracross_size_record_flow`，新加了"更小的一只"
  与墙上图表两段断言）
- `cargo test -p firered-data --lib`：**306 passed**
- 内容回归：**29/29**
- 通流程回归：**11/11**
- 审计三件套：`extract_object_scripts --check` up to date、object scripts **1233 runnable**、
  gap 列表 19 → **17** 条、校准 4/4

## 五、测试里踩到的两条事实

- HERACROSS 的哈希 0 量出来是 **17.1 英寸**（MAGIKARP 同样是哈希 0 只有 10.2），所以"更小的一只"
  不能照抄 MAGIKARP 那条的数字。
- 语料版把请求那句话当 **msgbox** 显示（手写版是队伍页上方的一句 message），测试驱动得按翻页走。
- 同一个人先把 SUPER ROD 送出去（`goto_if_set FLAG_GOT_SUPER_ROD` 之前那段），所以
  `fishing_rods_and_bite` 里"跟他说话拿竿"这一步现在要先答 `MSGBOX_YESNO`；答完还差**一帧**
  才把竿进包（框关掉那一帧脚本还没恢复），测试里补了 `idle_frames(1)`。

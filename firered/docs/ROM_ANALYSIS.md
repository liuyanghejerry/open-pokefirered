# ROM 拆解笔记（方向 A：缺口定位）

> 环境搭建与工作流速查（Ghidra/mGBA/工具链/坑清单）：`docs/GHIDRA_WORKFLOW.md`

对照 ROM（BPRE，FireRed US）与参考反编译库 `/Users/liuyanghe02/develop/pokefirered`
（只读）做缺口定位。每个条目给出：ROM 地址/源码行、验证方式、我方现状。
工具：`tools/compare/{extract_rom_moves,diff_moves,locate_rom_tables}.py`，
MCP 端点（GhidraMCP 127.0.0.1:8089，GUI 打开本项目后可用）。

## 已验证的锚点

| 符号 | 地址 | 验证方式 |
|---|---|---|
| `gSaveBlock1Ptr` | `0x0300500C`（IWRAM，指向 EWRAM `0x02024588`） | mGBA bridge 运行时探测（结构合法性自检），M281 |
| `gBattleMoves[]` | `0x08250C04`，**stride 12**（9 字段 + 3 pad，agbcc 对齐） | locate_rom_tables.py 全表 355 条逐字节吻合 |
| `gBaseStats[]` | `0x08254784`，**stride 0x1C**（SpeciesInfo 28 字节） | extract_base_stats.py：槽 1..251 全国序逐字节校验 + 丰缘段 277..411 签名唯一匹配（252..276 为 25 个填充槽），386 物种全对 |

注意：参考库 `sym_*.txt` 是 `.include` 列表而非符号表，**没有字面地址**——
RAM 符号靠运行时探测，ROM 符号靠已知数据表模式搜索或 Ghidra 交叉引用。

gBaseStats 槽位排布（M286 实测，对齐数据管线时注意）：
`0`=NONE 全零；`1..251`=全国序（Kanto+Johto）；`252..276`=25 个同一
填充槽（50/150/50/150/150/150, FIRE, catch 3）；`277..411`=丰缘段
（**非全国序**——签名唯一匹配解决；Chimecho 居表尾 411，Deoxys 410）。
纯属性物种第二属性槽编码不统一：Johto 段 `0`、丰缘段重复第一属性。

## 数据缺口（对照参考源码逐字段核实）

- **招式表**：355/355 招在我方持有的全部字段上**零分歧**
  （extract_rom_moves.py → diff_moves.py，exit 0）。旧账
  "makesContact 参考数据缺失"闭环（我方 `makes_contact` 与 ROM
  FLAG_MAKES_CONTACT 完全一致）。
- **4 个 flag 位**（ROM `flags` 字段 bit2..5，M286 已落地）：
  `magic_coat`(41)/`snatch`(44)/`mirror_move`(269)/`kings_rock`(131)
  已进 `MoveData`（pokedex.json 由 rom_truth/moves.json 回填）。
  消费方：SNATCH/MAGIC_COAT 触发改 flag 驱动、MIRROR_MOVE 复制校验
  mirror_move 位；kings_rock 数据先行（持物畏缩未立项）。
- **物种体重/基础好感度**（M286 已落地）：gBaseStats 0x08254784 全表
  提取 → `rom_truth/base_stats.json` → pokedex.json
  `base_friendship`。friendship 分布 {70:326, 35:43, 0:7, 140:5,
  100:3, 90:2}；抽点 Chansey 140/Mew 100/Mewtwo 0/三鸟 35/Latias 90
  全中。eggCycles 一并提取待孵蛋系统使用。

## 行为缺口（源码已定位，M286 全部接线）

- **RETURN / FRUSTRATION**（已接线）：
  `Cmd_friendshiptodamagecalculation`（`src/battle_script_commands.c:8228`）：
  `power = 10 * friendship / 25`（Return）、`10 * (255 - friendship) / 25`
  （Frustration），**整数除法、无下限钳制**（friendship 0 → 动态威力 0；
  通用 min-damage=1 规则另行生效）。实现 = `MoveEffect::FriendshipPower`
  + `friendship_damage_power`（firered-data/battle.rs）。配套好感度系统：
  `Mon.friendship`（捕捉/交换=物种基值，升级 +5/+3/+2，濒死 -1）。
- **物种体重**（已接线）：FRLG 消费方实测仅两处——图鉴体重显示
  （M75 已做）与 LOW_KICK（M286 接线：sWeightToDamageTable，
  `<100→20/<250→40/<500→60/<1000→80/<2000→100/≥2000→120` hg）。
  旧账更正：**Heavy Ball 不在 FRLG 道具表**（Gen2 引入、Gen4 重返），
  ROM_ANALYSIS 早先的推测作废。

## Ghidra 分析状态

- 项目：`~/develop/tools/ghidra-projects/FireRed`，GBA Loader 导入，
  ARM:LE:32:v4t。首次 headless 分析因残留 GUI 锁 **未保存**（0 函数）；
  已改在 GUI 进程内 `POST /reanalyze` 重跑（`analysis_status` 轮询）。
- 分析完成后的下一步：`/get_xrefs_from?address=0x08250C04` 找消费
  gBattleMoves 的战斗函数群 → 按 effect 分支定位缺口招式族
  （BATON_PASS/BEAT_UP/MIRROR_MOVE 等）的 ROM 实现。

## 战斗指令层（M283，已命名）

| 符号 | 地址 | 验证 |
|---|---|---|
| `gBattleScriptingCommandsTable[]` | `0x0825011C`，248 项 | 长度恰配源码表 + 指针密度 + entry 命名 |
| `Cmd_damagecalc`（cmd 0x5） | `0x0801E59C` | 表提取 |
| `CalculateBaseDamage`（核心） | `0x0803ECEC` | 反编译：读 power@+1/chance@+6、能力等级表 0x0825DEAD、÷50、+2；`0x0803F174` 为被切碎的同体片段 |
| `Cmd_friendshiptodamagecalculation`（cmd 0xB6） | `0x0802AE24` | **Thumb 逐指令验证公式**（下） |
| `Cmd_presentdamagecalculation`（cmd 0xB7） | `0x0802AEA8` | 表提取 + 反汇编入口 |

**RETURN/FRUSTRATION ROM 字节级公式**（thumb_disasm.py 逐指令核实）：

- RETURN 分支：`friendship`；FRUSTRATION 分支：`0xFF - friendship`
- 核心：`(x*4 + x) << 1` = **x*10**，`movs r1,#0x19`，`bl 0x081E4018`
  （SWI 除法助手）→ `gDynamicBasePower = x*10/25`，**无下限钳制**
  （f=0 → 动态威力 0；通用 min-damage=1 规则另行生效）
- 结构知识（反哺后续工作）：`BattleMon` stride **0x58**，
  `friendship` 偏移 **0x2B**；`gBattlerAttacker` @ `0x02023F50`

工具链：`extract_battle_cmds.py`（源码注释名 × ROM 指针表 → 全 248
指令命名地图 `rom_truth/battle_cmds.json`）、`thumb_disasm.py`
（capstone，`tools/.venv`，不入库）。
RETURN/FRUSTRATION 公式的消费端已于 M286 落地（见上"行为缺口"）；
其余缺口招式族（BATON_PASS/BEAT_UP/MIRROR_MOVE 等）已在
M180-M243 轮次以框架实现（对照 PROGRESS.md 头部累积完成面）。

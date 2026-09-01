# ROM 拆解笔记（方向 A：缺口定位）

对照 ROM（BPRE，FireRed US）与参考反编译库 `/Users/liuyanghe02/develop/pokefirered`
（只读）做缺口定位。每个条目给出：ROM 地址/源码行、验证方式、我方现状。
工具：`tools/compare/{extract_rom_moves,diff_moves,locate_rom_tables}.py`，
MCP 端点（GhidraMCP 127.0.0.1:8089，GUI 打开本项目后可用）。

## 已验证的锚点

| 符号 | 地址 | 验证方式 |
|---|---|---|
| `gSaveBlock1Ptr` | `0x0300500C`（IWRAM，指向 EWRAM `0x02024588`） | mGBA bridge 运行时探测（结构合法性自检），M281 |
| `gBattleMoves[]` | `0x08250C04`，**stride 12**（9 字段 + 3 pad，agbcc 对齐） | locate_rom_tables.py 全表 355 条逐字节吻合 |

注意：参考库 `sym_*.txt` 是 `.include` 列表而非符号表，**没有字面地址**——
RAM 符号靠运行时探测，ROM 符号靠已知数据表模式搜索或 Ghidra 交叉引用。

## 数据缺口（对照参考源码逐字段核实）

- **招式表**：355/355 招在我方持有的全部字段上**零分歧**
  （extract_rom_moves.py → diff_moves.py，exit 0）。旧账
  "makesContact 参考数据缺失"闭环（我方 `makes_contact` 与 ROM
  FLAG_MAKES_CONTACT 完全一致）。
- **缺失的 4 个 flag 位**（ROM `flags` 字段 bit2..5，我方数据模型未存）：
  - `magic_coat`（FLAG_MAGIC_COAT_AFFECTED）: 41 招
  - `snatch`（FLAG_SNATCH_AFFECTED）: 44 招
  - `mirror_move`（FLAG_MIRROR_MOVE_AFFECTED）: 269 招
  - `kings_rock`（FLAG_KINGS_ROCK_AFFECTED）: 131 招
  修复路径：pokedex.json + firered-data Move 结构加 4 bool（数据先行），
  接线依赖 MIRROR_MOVE/MAGIC COAT/SNATCH effect 与王者之证道具（另行立项）。

## 行为缺口（源码已定位，待对齐实现）

- **RETURN / FRUSTRATION**：`Cmd_friendshiptodamagecalculation`
  （`src/battle_script_commands.c:8228`）：
  `power = 10 * friendship / 25`（Return）、`10 * (255 - friendship) / 25`
  （Frustration），**整数除法、无下限钳制**（friendship 0 → 动态威力 0）。
  我方 battle.rs 完全未接这两个 effect（招式表里 power=1 占位）。
- **物种体重**：参考库 `src/data/pokemon/pokedex_entries.h` `.weight`
  （hectograms，struct 字段见 `include/pokedex.h:106` `u16 weight`）。
  我方零处实现——图鉴体重显示与 Heavy Ball/低踢类判定都依赖它（Gen3
  具体消费方待 Ghidra xref 确认）。

## Ghidra 分析状态

- 项目：`~/develop/tools/ghidra-projects/FireRed`，GBA Loader 导入，
  ARM:LE:32:v4t。首次 headless 分析因残留 GUI 锁 **未保存**（0 函数）；
  已改在 GUI 进程内 `POST /reanalyze` 重跑（`analysis_status` 轮询）。
- 分析完成后的下一步：`/get_xrefs_from?address=0x08250C04` 找消费
  gBattleMoves 的战斗函数群 → 按 effect 分支定位缺口招式族
  （BATON_PASS/BEAT_UP/MIRROR_MOVE 等）的 ROM 实现。

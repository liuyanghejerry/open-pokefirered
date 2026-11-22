# 美版火红 ROM 表与战斗指令

参考版本为 BPRE v1.0。招式表的位置、步长和字段来自原 ROM；符号名与固定版本的反编译源码对照。[Ghidra 工作流](GHIDRA_WORKFLOW.md) · [原作源码](https://github.com/pret/pokefirered/tree/037335f4c725d7c9aecdac87066f2002b4bd7e14)

在仓库根目录用下列命令复验。第二条的 `--reference` 指向该版本的源码检出。两步分别检查复刻数据与参考表、参考表与零售 ROM 的字节。

```bash
python3 -B firered/tools/compare/diff_moves.py
python3 -B firered/tools/compare/locate_rom_tables.py --rom 'assets/Pokemon - Fire Red.GBA' --reference tmp/story-branches/reference
```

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

## 数据与消费端

零售招式表含编号 0 的保留槽和 354 个有效招式。接触、守住、魔法反射、抢夺、鹦鹉学舌和王者之证六个标志，以及原始目标掩码均已逐项核对。物种表同时提供基础好感度和孵化周期。[战斗模块](battle-modules.md)

报恩的动态威力为 `10 * friendship / 25`，迁怒为 `10 * (255 - friendship) / 25`，两者均为整数除法。踢倒以百克为单位分六档，在 100、250、500、1000、2000 处切换，威力依次为 20、40、60、80、100、120。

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

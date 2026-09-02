# Ghidra 工作流速查（方向 A 基建）

目的：未来会话零摸索上手 ROM 逆向。环境/坑/流程三段；已验证锚点在
`docs/ROM_ANALYSIS.md`。

## 1. 环境清单（本机已装）

| 件 | 位置/版本 |
|---|---|
| Ghidra | brew `ghidra` 12.1.3；**安装根 = `/opt/homebrew/opt/ghidra/libexec`**（application.properties 在 `Ghidra/` 子目录；gradle min 8.5 / java 21） |
| 项目 | `~/develop/tools/ghidra-projects/FireRed`（FireRed.gpr；ROM 经 GBA Loader 导入，ARM:LE:32:v4t，地址基 0x08000000） |
| ghidra-mcp | v7.0.0，`~/develop/tools/ghidra-mcp`；maven 构建；`.env` 已配 GHIDRA_PATH/GHIDRA_PROJECT_PATH；MCP HTTP 服务 **127.0.0.1:8089**（随 GUI 自启） |
| gba-ghidra-loader | `~/develop/tools/gba-ghidra-loader`（源码构建；本地补丁：删 GBACartrHeader.java 无用的 Jython import——Ghidra 12.1 移除 Jython）；已部署到 `~/Library/ghidra/ghidra_12.1.3_PUBLIC/Extensions/` |
| 工具链 | gradle 9.5.1、maven 3.9.16、openjdk@21（构建时 `JAVA_HOME=/opt/homebrew/opt/openjdk@21/libexec/openjdk.jdk/Contents/Home`）、uv（**务必 `UV_HTTP_TIMEOUT=60`**，否则 PyPI CDN stall 会无限挂） |
| Thumb 反汇编 | `tools/compare/thumb_disasm.py`（capstone 6.x 在 `tools/.venv`，用法 `tools/.venv/bin/python3 tools/compare/thumb_disasm.py 0x0802AE24 96`） |

## 2. 启动与连接（每次会话）

```bash
# 起 GUI（按 .env 自动带 FireRed 项目）+ MCP 插件自启
cd ~/develop/tools/ghidra-mcp && python3 -m tools.setup start-ghidra
sleep 30
curl -s http://127.0.0.1:8089/mcp/health            # 健康检查
# 打开程序（路径需 URL 编码；auto_analyze=false——分析已做过）
curl -s "http://127.0.0.1:8089/open_program?path=/1636%20-%20Pokemon%20Fire%20Red%20(U)(Squirrels).gba&auto_analyze=false"
```

- kimi-code 侧：项目 `.kimi-code/mcp.json` 有 `ghidra` 条目（enabled:
  false）。**两种用法**：a) 改 enabled:true + 新会话得 `mcp__ghidra__*`
  工具；b) 直接 `curl` HTTP 端点（本会话实测走 b，零注册成本）。
- 端点全集：`~/develop/tools/ghidra-mcp/tests/endpoints.json`（253 个，
  含 method/params）。

## 3. 高频端点速查

| 用途 | 调用 |
|---|---|
| 分析/程序状态 | `GET /analysis_status`、`GET /get_function_count`、`GET /list_open_programs` |
| 打开程序 | `GET /open_program?path=/…&auto_analyze=false` |
| 函数列表 | `GET /list_functions?offset=&limit=`（**按地址升序**，但见坑④） |
| 交叉引用 | `GET /get_xrefs_to?address=0x…`、`/get_xrefs_from`、`/get_function_callers`、`/get_function_callees` |
| 反编译 | `GET /decompile_function?address=0x…`（返回 JSON `.decompiled` 字段） |
| 建函数 | `POST /create_function` **JSON body** `{"address":"0x…","disassemble_first":true}`（POST 不吃 query 参数） |
| 进程内全量分析 | `POST /reanalyze`（结果自动保存——**推荐**，见坑①） |
| 命名 | `POST /rename_function`（JSON body） |

## 4. 坑清单（每条都真实踩过）

1. **headless 分析静默丢结果**：GUI 开着时项目被锁，headless
   `analyzeHeadless` 会跑完几十分钟分析后报
   "Can't checkpoint with locked buffers"，退出码仍是 0，但 **0 函数**。
   → 全量分析一律用 GUI 内 `POST /reanalyze`；headless 只做
   `-process -noanalysis -postScript` 类只读操作。
2. **自动分析在 GBA 上爆炸**：产生 ~166 万垃圾函数（大量 EWRAM
   0x02000000 区）。`list_functions` 分页在该区不可靠（按 offset 二分
   会失效）→ 定位代码改走"数据表 xref + 已知地址邻域"，别依赖全表。
3. **ROM 区函数覆盖不全**：`decompile_function` 常报
   "No function found" → 先 `POST /create_function`（JSON body），
   仍失败（body 截断/bad instruction）就退回 capstone 直读字节。
4. **`disassemble_bytes` 默认按 ARM 解码**，GBA 是 Thumb——输出全是
   假指令。Thumb 一律用 `thumb_disasm.py`（capstone 6.x 构造函数要
   传 `CS_ARCH_ARM`）。
5. **PyGhidra 未启用**：brew 版 headless 跑不了 .py 后脚本
   （"Ghidra was not started with PyGhidra"）。脚本化提取走 MCP 端点。
6. **uv sync 无超时会挂死**：fastly 边缘 ESTABLISHED 但零流量。
   `UV_HTTP_TIMEOUT=60` 后自愈重试。
7. **扩展部署双位置**：用户级 `~/Library/ghidra/ghidra_12.1.3_PUBLIC/
   Extensions/`（解包目录）与安装级 `<install>/Extensions/Ghidra/`
   （zip）。loader 用前者；ghidra-mcp deploy 两边都写。

## 5. 工作流配方（实测有效）

**A. 识别未知函数**（本次主打法）：
1. 拿数据表真值（参考库 `src/data/*.h` 解析）→ 常量折叠成字节 →
   `locate_rom_tables.py` 模式搜索+全表校验（得 ROM 地址与 stride——
   结构 stride 可能是对齐值非 sizeof，9 字段实测 12，搜索时 9..16 全试）。
2. `GET /get_xrefs_to?address=表基址` → 引用函数清单。
3. 逐个 `decompile_function` → 对照参考 C 源码特征
   （如 `FUN_081e4018(x*10, 25)` ↔ `10*friendship/25`）。
4. `POST /rename_function` 固化命名。

**B. 顺藤摸瓜**：拿到一个已命名函数后，用
`get_function_callers/callees` + **参考源码同文件静态函数按链接序
相邻**的规律推邻区（例：`Cmd_damagecalc` cmd 0x5 @0x0801E59C →
`gBattleScriptingCommandsTable @0x0825011C` 整表提取 +
`extract_battle_cmds.py` 全 248 命令命名）。

**C. 直读代码**：无函数区域用 `thumb_disasm.py` 手读——RETURN 公式
（0x0802AE24 的 `x*4+x<<1 / 0x19`）就是这条路验出来的。

## 6. 已验证锚点速引

`gSaveBlock1Ptr`=0x0300500C（IWRAM→EWRAM 02024588，mGBA bridge 实测）、
`gBattleMoves`=0x08250C04（stride 12）、
`gBaseStats`=0x08254784（stride 0x1C，槽 1..251 全国序/252..276 填充/
277..411 丰缘段非全国序——`extract_base_stats.py` 全表校验，
friendship@0x12/eggCycles@0x11 已提取）、命令表=0x0825011C（248 项已
命名，`rom_truth/battle_cmds.json`）、`CalculateBaseDamage`=0x0803ECEC、
`Cmd_friendshiptodamagecalculation`=0x0802AE24、BattleMon stride=0x58
（friendship@0x2B）、gBattlerAttacker=0x02023F50、能力等级表=0x0825DEAD、
除法助手=0x081E4018。完整语义见 `docs/ROM_ANALYSIS.md`。

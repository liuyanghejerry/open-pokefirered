# Debug 协议 v1（M264）— 脚本回放 / JSONL 轨迹 / 1:1 对比

确定性回放基建：同一脚本两次运行必须产出**字节级一致**的轨迹；
`--diff` 对比两条轨迹并定位**首个分歧**（记录号 + 帧号 + 字段路径）。
三个用途：

1. **回放确定性** — 同版本两次运行 diff，证明场景可复现（无墙钟/RNG 漂移）。
2. **A/B 回归** — 跨 commit 对比轨迹，找出行为（乃至渲染，`--diff-fb`）
   改变的准确帧与字段。
3. **1:1 对比** — mGBA Lua 适配器（M265）从参考 ROM 按同一 `st` 形状
   产出轨迹，`--diff` 定位本引擎与原版的首个行为分歧。

## 命令

```bash
# 运行脚本并打印 JSONL 轨迹（--map 选出生图）
firered-app --script run.txt --map PalletTown

# 写入文件；脚本从 stdin 读
firered-app --script run.txt --trace run.jsonl
echo 'tap START' | firered-app --script -

# 比对（默认只比 st 状态；--diff-fb 追加渲染指纹，同引擎渲染回归用）
firered-app --diff a.jsonl b.jsonl [--diff-fb]
```

## 脚本语言（`#` 注释，空行忽略；按钮 A/B/START/SELECT/UP/DOWN/LEFT/RIGHT）

| 命令 | 语义 |
|---|---|
| `tap BTN` | 按下 1 帧、释放 1 帧，出 1 条记录（终态） |
| `press BTN` / `release BTN` | 开始/停止持续按住（各步进 1 帧以注册按键边沿，不出记录） |
| `hold BTN N` | 按住走 N 帧，每帧 1 条记录 |
| `wait N` | 当前按住状态步进 N 帧，不出记录 |
| `step N` | 步进 N 帧，每帧 1 条记录 |
| `state` | 不步进，出 1 条当前状态记录 |
| `shot PATH` | 当前帧缓冲存 PNG |
| `teleport X,Y` | 放置玩家（调试定位） |
| `seed N` | 重置遇敌 LCG 种子 |
| `newgame` | 进入开场过场（Oak 演讲链） |
| `load PATH` | 换入存档 |
| `note TEXT` | 分节标记（仅 ev，无状态） |

## 轨迹格式（JSON Lines，每行一条记录）

```json
{"i":32,"f":65,"ev":"hold down 32","fb":"33fb42…","st":{…}}
```

- `i` 记录序号、`f` 引擎帧号（update+draw 一次为一帧，与窗口循环一致）、
  `ev` 触发命令原文、`fb` 帧缓冲 FNV-1a 64 指纹。
- `st` 状态快照（`FireRedGame::debug_state`）：
  `map` `x` `y`（瓦片）`px` `py`（像素，0.1 精度）`dir` `moving`
  `mode`（intro|battle|name|pc|elevator|shop|menu|dialog|credits|diploma|overworld）
  `money` `coins` `party[{sp,lv,hp,max}]` `bag["POTIONx3",…]`
  `flags`(排序 story_flags) `trainers` `picked` `dex[seen,caught]`
  `rng`(LCG 裸状态) `npcs[{x,y,d}]`；
  **M317 同步新增（M264 之后落地的持久态）**：
  `tid`(玩家 trainer id) `flash`(FLAG_SYS_FLASH_ACTIVE) `repel` `steps`
  (总步数) `shoes`(跑步鞋) `bike`(自行车) `tspeed`(文字速度) `anim`(战斗动画)
  `safari[active,steps]` `hof`(名人堂记录数) `pc[盒数,当前盒,当前盒内数]`
  `boxed[各盒计数]` `vss`(VS SEEKER 充电步数) `rematches`(再战推进数)；
  条件子对象：`dlg{page,pages,shown}`、`battle{foe,foe_lv,foe_hp,foe_max,hp,max,trainer}`、
  `intro{page,shown,naming}`、`warp{kind,stage,frame}`（door/fade/stairs 三类过场，mode="warp"）、
`menu{age,locked}`（开始菜单渐进绘制期 locked=true）、
`enc{frame}`（遇敌灰闪期 mode="encounter"）、`banner{frame}`（地图名 banner 显示期）、`sight{phase,frame,left}`（视线仪式期 mode="sight"）、
`roamer{sp,map,on}`（三圣兽状态，M296）、`escw[map_id,x,y]`（逃脱点，M304）、
`daycare{sp,steps}`（饲养院寄存，M295）、`lastheal`(最后治疗点 map_id)。

  mGBA 适配器（trace.lua）已按偏移核实的 ROM 侧键同步 M317 扩表：
  `flash`（FLAG_SYS_FLASH_ACTIVE = 0x806 位，flags 基 sb1+0xEE0）、
  `repel`（VAR_REPEL_STEP_COUNT = 0x4020，vars 基 sb1+0x1000 ×2 字节）、
  `vss`（trainerRematchStepCounter sb1+0x638 低字节，cap 100）、
  `roamer{sp,lv,hp,on}`（struct Roamer sb1+0x30D0：species@8/hp@0xA/
  level@0xC/active@0x13）。
  **M351 接线余下键**（tools/mgba/save_layout.lua 共享偏移表，trace 与
  bridge 同步消费）：`tid`（gSaveBlock2 块 = gSaveBlock1 基址 −
  0xF24（SaveBlock2 size，EWRAM 三块同 ASLR 偏移紧邻排布），playerTrainerId
  @0x0A）；`pc/boxed`（PokemonStorage @ sb2+0x4C8C：currentBox@0/
  BoxPokemon[14][30]@4（80 字节/只，boxNames@0x8344 对齐锚定），
  BoxMon 空槽判 personality==0）；`daycare{sp,steps}`（sb1+0x2F80，
  DaycareMon 0x8C/只：steps@0x88，species 走 DecryptBoxMon growth 槽）；
  `lastheal`（sb1+0x1C WarpData mapNum，numeric map id=group*256+num）。
  `cargo test save_layout_table_matches_decomp` 对表做二次转录校验 +
  布局自洽等式。跨引擎比对仍可用 `--diff-fields` 选公共子集。基线重生成：`cargo test -- --ignored
  regenerate_golden_traces`（改 st 模式后跑一次并同批提交两个
  assets/golden/*.jsonl）。

## 比对语义

- 记录按序两两配对，只比 `st`（`ev`/`fb` 忽略：跨引擎必不同）。
  `--diff-fb` 时把 `fb` 一并比较（同引擎渲染回归）。
- 首个不一致记录：打印记录号、帧号、递归字段路径
  （如 `st.party[0].hp`、`st.px`、`st.flags[2] <missing in b>`），封顶 20 条。
- 记录数不同报 `<record count>`；一致退出码 0，分歧退出码 1（可接 CI）。

## 跨引擎 1:1 对比（M265，mGBA 侧适配器）

`tools/mgba/trace.lua` 在 mGBA（≥0.10）里运行**同一份脚本**，从真 ROM 的
SaveBlock1 产出同形 JSONL（字段偏移全部对照反编译源码核实：
`include/global.h` SaveBlock1 / `include/pokemon.h` Pokemon /
`src/pokemon.c` DecryptBoxMon+GetSubstruct；地图数字 id 生成自参考库
`data/maps/map_groups.json` 的组序）。

```bash
# ROM 侧（mGBA → Tools → Scripting → 加载 trace.lua，改 CONFIG 后重载）
#   产出 rom_trace.jsonl；gSaveBlock1Ptr 优先从 pokefirered.sym 填
#   CONFIG.save1_ptr，否则探测候选并做合法性自检（失败会报错）

# 比对：只比双方都能报告的公共字段
firered-app --diff ours.jsonl rom.jsonl --diff-fields mid,x,y,money,coins,party
```

ROM 侧能报：`mid`（MAP_* 名，与我方 `st.mid` 同键）、`x/y/px/py`（存档
像素坐标）、`party`（解密后的物种 id+名/等级/HP）、`money/coins`、
`flags/vars`（FNV 摘要，仅 ROM 间可比）、`dex`（两段位图计数）。
不能报：`mode/dir/moving/rng` 等引擎内部态——跨引擎比对请用
`--diff-fields` 选公共子集。

生成表：`python3 tools/mgba/gen_rom_tables.py /path/to/pokefirered`
（425 图 + 387 物种；地图表同时喂 Rust `rom_maps.rs` 与 Lua 侧）。

**注意**：`teleport/seed/newgame` 为引擎专属命令，ROM 侧会显式报错。

### 真机连通验证（已闭环，M355 轮）

mGBA 0.10 的脚本入口只有 GUI Scripting 视图（CLI 无 `--script`），GUI
自动化又需辅助功能/录屏授权；改为用 Homebrew libmgba 的**内嵌脚本引擎**
无头驱动——`tools/mgba/headless.c` 以 GUI 同款的 `struct mScriptContext`
装 core + 加载 trace.lua 并 run（LoadFile 只编译，须再调 engine context 的
run）。trace.lua 顺带修了两处可移植性：`console` 缺失时回退 `print`（无头
环境无文本缓冲）、可选 `trace_script.txt` sidecar 换脚本路径。

```bash
brew install mgba   # lib/libmgba.dylib 内嵌 lua（USE_LUA）
clang tools/mgba/headless.c -o /tmp/mgba-headless \
  -I/opt/homebrew/include -L/opt/homebrew/lib -lmgba
cp <rom>.gba /tmp/firered.gba
cd tools/mgba && /tmp/mgba-headless /tmp/firered.gba trace.lua
# trace_script.txt 指向 ../examples/walk_smoke_rom.txt（ROM 侧变体：
# 先 wait 900 让 BIOS/标题启动落定，gSaveBlock1Ptr 才有效；记录数不变）

firered-app --diff /tmp/ours_walk.jsonl tools/mgba/rom_trace.jsonl \
  --diff-fields mid,x,y,px,py,money,coins,party,dex,tid,pc,boxed
```

实测（walk_smoke 双端各 38 记录）：运行期探测 `gSaveBlock1Ptr @ 0300500C
-> 02024588`（与 M281 bridge 预验证一致）；diff 在 record 1 报
coins/mid/money/party/px/py/tid/x/y 分歧——真机是**全新档**的默认态对
引擎 Pallet Town 演示开局，属预期状态差；同时 `boxed/pc/dex` 三键两侧
全等（ROM 侧 14 盒初始化与引擎同构），证明 **schema 与管线全通**。

### 自动游玩 + 真实存档（M355 轮闭环）

用 headless 管线把 ROM 从全新档自动玩到真白镇并游戏内 SAVE：
`tools/examples/intro_playthrough_rom.txt`（标题 START→控制说明页×4→
Oak 演讲 A 连打→命名屏配方【A 连打填满 7 字符后 decomp
naming_screen.c 的 textFull 机制自动把光标移到 OK，再按 A 确认——
对手命名同配方自适应】→卧室→右上楼梯垫→下楼→左下门垫→真白镇）。
存档流程 START→DOWN×4/UP×2 到 SAVE→YES。要点：

- 命名屏按键间隔 ≥35 帧（否则被按键去抖吞掉）；对话页 22 帧即可。
- headless 需 `mCoreAutoloadSave(core)`（headless.c 已含）否则 .sav
  无处落盘；存档动画后再 `wait 600` 让 mGBA 周期性落盘触发。
- 产出 `assets/*.sav`（131072 字节，44% 非空）——CONTINUE 载回验证：
  玩家回到存档点真白镇家门前。
- 载入态 gSaveBlock1Ptr 改由 **03005008** 槽验证（0300500C 载入后
  失效），已入 trace.lua 候选表；载入态 state 输出 mid=MAP_PALLET_TOWN、
  lastheal=768(真白镇) 等真实值。已知瑕疵：partyCount=0 时 party 字段
  解出噪声条目（解密边界），diff 时避开 party 字段即可。

## 金轨迹回归（M274）

`assets/golden/*.jsonl` 是提交进库的**行为基线**：代表性脚本
（`tools/examples/golden_*.txt`）的完整轨迹，测试
`golden_traces_hold` 每次跑测试都重放脚本并**按状态**（不含 fb
渲染指纹）与基线 diff——任何行为改动（哪怕一帧）都会翻红并指出
首个分歧记录与字段；渲染重构不受影响。

改动游戏行为后**有意**更新基线：

```bash
firered-app --script tools/examples/golden_smoke.txt --map PalletTown --trace assets/golden/smoke.jsonl
firered-app --script tools/examples/golden_sight.txt  --map Route3 --party --trace assets/golden/sight.jsonl
```

新增场景基线照此三步：写脚本 → 生成轨迹 → 在
`golden_traces_hold` 的 `cases` 表加一行。

## 像素级截图对比（M280 基建就绪，对比未启动）

金轨迹比的是**行为**，本节比的是**画面**。闭环三件：

- **ROM 资产隔离**：ROM 放仓库根 `/assets/`（已 gitignore）；
  ROM 侧截图产物同样不入库（`tools/compare/out/` 已 ignore）。
- **我方**：`--script` 内 `shot PATH` 存 240×160 PNG（无头渲染，帧确定）。
- **ROM 侧**：同一脚本经 trace.lua，`shot` → `emu:screenshot()`（mGBA ≥0.10；
  路径按 mGBA **进程 CWD** 解析，与脚本目录无关，建议绝对路径）。
  `teleport/seed/newgame` ROM 侧不可用——场景起点用 `load`（即时存档）锚定。

**场景约定**：`tools/compare/scenes/<名>/{ours.txt,rom.txt}`（序曲可不同，
输入主体保持一致）；产物 `tools/compare/out/<名>/{ours_NNN,rom_NNN}.png`。
示例 `pallet_smoke`：我方已验证出图，rom.txt 为待校准骨架。

```bash
# 我方出图（cwd = firered/，先 mkdir -p tools/compare/out/<名>）
./target/release/firered-app --script tools/compare/scenes/<名>/ours.txt --map <图>

# diff：单对 / 单场景 / 全部
python3 tools/compare/visual_diff.py ours.png rom.png [--tol N]
python3 tools/compare/visual_diff.py --scene <名> | --all
```

逐像素通道容差 + 16×16 最差块统计 + 并排图/热力图工件（超容差才生成）；
全过退出 0，超容差 1，缺对/IO 错误 2（可接 CI）。

**噪声预期**（选帧与容差的依据）：RNG 粒子（天气/战斗动画）、淡入滑入等
过渡帧、文本速度档位（双端须一致）。差异三分类：bug（修）/ 已记档近似
（PROGRESS 留档项显形）/ 噪声（掩码或换帧）。

**注意**：mGBA 本体尚未安装，trace.lua 真机首跑仍属未测代码（见上节）。

## 注意

- **按键边沿**：执行器每帧顺序为 `begin_frame → press/release → update`，
  与窗口循环一致——`tap/press` 的 `is_just_pressed` 上升沿真实可见
  （曾有一版在 begin_frame 前 press，边沿被吞、对话/菜单打不开）。
- 相机 `smooth_factor = 0`（瞬移锁定），帧级确定性成立；任何引入
  实时时（墙钟）的改动都会破坏 `replay_is_deterministic` 测试。
- `wait` 不出记录：纯时序推进；要逐帧证据用 `step`/`hold`。
- 一切快照字段增删都要同步 M265 的 mGBA 适配器字段表。

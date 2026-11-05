# 进化石：原生选人、PSA 与进化返回

日期：2026-10-24。此批接通普通 START 背包的六种进化石流程，
完整游戏复刻仍在进行中。

## 行为与所有权

- `FieldUseFunc_EvoItem` 进入原生 Party；`party_medicine::stone`
  独立持有检查结果和动画后回调，没有向 `game.rs` 添加实现。
- 队伍适用显示使用原作 `EVO_MODE_ITEM_CHECK`：兼容者保留正常 HP，
  其余显示原始 `No use.`。蛋不可选；不变石不影响显示，但会阻止使用。
  不适用提示、取消和 A+B 同按均不应用效果或消耗。
- 正常使用先播放普通 PSA。动画期间不改宝可梦、不扣道具；按住 A/B
  跳过表现仍执行用药回调。动画结束后的 `CB2_UseEvolutionStone` 顺序为
  开始进化、记录旧种族的 UsedItem、扣除一颗石头，不重新显示 Party。
- 石头进化不可按 B 取消，后续种族替换不能二次扣费。成功替换后更新图鉴
  和进化计数，保留昵称、等级、经验和友好度，最终回到原生背包。
- 尚未开启全国图鉴的跨世代目标使用 `Task_EvoStone_CantEvolve`：
  道具动画和缩放可同时进行，打印 `Huh?`；只有 B 可提前跳过。
  文字结束后等待新的 A/B。两条退出路径都保留石头和宝可梦，不记 UsedItem。

`medicine_animation_tasks` 保存失败动画父回调；`medicine_animation`
复用普通道具子运动和打印器，新增失败文字及独立的取消规则。
道具初始缩放取目标 closeness，避免失败父任务提前启动道具时误用当前缩放。

## 原作依据与可重现对照

固定 pret/pokefirered 提交：
`037335f4c725d7c9aecdac87066f2002b4bd7e14`。生成器逐文件验证工作副本与
该提交的字节相同，保留源文件 SHA-256、原始函数和 C 服务外壳。

| 对照 | 原作来源 | 数量与范围 |
| --- | --- | --- |
| 目标、图鉴门禁、队伍描述 | `pokemon.c::GetEvolutionTargetSpecies`；`party_menu.c::MonCanEvolve`／`DisplayPartyPokemonDataForMoveTutorOrEvolutionItem` | 18,528 组；386 个原生种族、六种石头、无携带物／不变石、蛋显示、两种图鉴状态 |
| 失败 PSA 父回调 | `pokemon_special_anim.c::Task_EvoStone_CantEvolve`／`Task_CleanUp` | 10,752 组；父状态、新按键／按住键、四档 closeness、打印器／子任务／淡入淡出门禁和副作用顺序 |
| 两段原始文字 | `strings.c` 与 `charmap.txt` | `NoUse.bin`、`Huh.bin`，含原始 EOS |
| 成功事务顺序 | `party_menu.c:5310` 的 `CB2_UseEvolutionStone` | 源码核对，加 Game 集成断言；不包含在上述 C 案例数中 |

运行：

```sh
python3 firered/tools/compare/extract_evolution_stone_text.py --decomp /tmp/open-pokefirered-audit-reference
python3 firered/tools/compare/reproduce_evolution_stone_original.py --decomp /tmp/open-pokefirered-audit-reference
```

C 对照的 14 个文件独立重生成一致；O0／O2 输出及 ASan／UBSan 检查通过。
两份文字及其独立 manifest 也可重复生成。C 对照显式提供资源就绪和携带
效果等服务输入，不是 GBA 硬件或完整渲染的模拟证明。

## 验证

8 项进化石筛选测试和 62 项已有相关回归，共 70 项唯一测试通过。
包含六种石头、濒死／异常状态、不变石、蛋、取消、A+B、完整动画／跳过、
跨世代拒绝、进化计数和返回背包；共享药品、PP、神奇糖果、TM 与树果袋
回归保持通过。使用隔离目录、单线程和 32 MiB 测试栈，未跑全量。
此前中心／复活／城都／Studio 的七项失败，本批未重新验证或修复。

图鉴夹具显式设置 magic、`VAR_NATIONAL_DEX` 和 `FLAG_SYS_NATIONAL_DEX`；
Quest Log 准入另设 `FLAG_SYS_CAN_LINK_WITH_RS`，两者不能互相替代。

Linux 与 Web 构建通过。实际输入从神奇糖果批次的正常游玩存档出发，经过
被盗民居、5 号道路、金黄市和玉虹市，在百货 4F 正常花费 2,100 购买叶之石，
随后普通 SAVE。没有注入背包、队员、位置或剧情旗标。

Linux 正常／跳过、Web 正常及跳过重跑均验证：取消、不适用目标、选中后排臭臭花、
PSA 前后数据、进化期间 B 无法取消、返回背包、普通 SAVE 4→5，冷加载再
SAVE 5→6。结果为霸王花，等级 21、昵称 `ODDISHAAAA`、友好度 252 保持；
石头 1→0，其余队员和电脑内容保持。12 类关键存档字段在四个完成的运行中
一致，包含注册道具均未设置这一状态。已完成的网页运行中，实际请求的 WASM
与构建散列一致，未记录 JS／console 错误，队伍／文字／进化及冷加载截图已检查。
浏览器使用 SwiftShader 和 debug 构建，本批没有进行发布性能验收。

Web 跳过分支第一次运行在进化、保存和冷加载进入场地后，按 START 时报告
`Page crashed`，尚未完成第二次保存。这次失败保留在 `web-skip/`，不能计为
通过。随后开启浏览器日志的完整重跑 `web-skip-retry1/` 通过两次保存，
但崩溃原因仍未定位，也未据此宣称已修复。没有 JS 错误记录，当前环境未安装
`coredumpctl`；现有日志不足以把崩溃归因于游戏、浏览器或运行环境。

全部过程与日志：
`/home/jerry/develop/firered-recreation-validation-20261019/evolution-stone-native-20261024/`。
构建、测试、四条完成路径、初次崩溃及未验收范围汇总于
[acceptance.json](acceptance.json)。

## 尚未验收的范围

复用的进化场景仍需继续对照完整入场、资源初始化、音画及原 ROM 像素／时序。
原作可变 Enigma Berry 携带效果尚未建模；本批携带效果对照限于无携带物和
不变石。失败 PSA 的完整分配失败、任务／精灵资源池和视频资源生命周期
也未由上述父回调对照证明。跨世代失败用受控 Game 夹具验证，实际存档走的是
关都臭臭花→霸王花分支。这些范围不能据本批测试计数宣称完成。

用户存档、ROM 保持不变，点击移动关闭；未提交或远端发布。

# 场地 PP 道具原版流程审计

2026-10-24。普通 START 背包的 ETHER、MAX_ETHER、ELIXIR、MAX_ELIXIR、
PP_UP、PP_MAX 已接入原生 Party → PSA → Party → Bag 流程。
`game.rs` 保持 475 行；`party_medicine` 复用队伍装载、动画和返回，
`party_pp_item` 独立持有 PP 检查、效果、招式选择及窗口发布。

## 行为

- 单招式恢复和提升道具先显示四行招式窗口，包括空槽的 `-`；全部满 PP
  也先选招式，再显示无效提示。光标只在实际招式数内循环。
- 招式菜单使用 NEW 按键，A 优先于 B，然后 UP／DOWN；B 返回同一个
  队员，不重建队伍。再次 B 取消使用，返回原生背包。
- 全体恢复直接检查各招式。濒死队员可以恢复 PP，蛋不能选择。
- 使用前检查不修改队伍、友好度、道具数量或 Quest Log。PP MAX 在此
  拒绝 Sketch；原作实际效果函数对 PP MAX 没有这个限制，两者分开保留。
- 正常 PSA 完成或按住 A/B 跳过后，返回队伍才应用效果、记录 Quest Log、
  播放用药音效、扣除一件道具、显示原生文字并返回背包。
- 恢复量以各槽 PP Up 后的上限计算。PP UP／PP MAX 保留已经消耗的 PP，
  只增加容量差；成功后按原作 5／3／2 友好度档位处理 Soothe Bell、
  Luxury Ball、相遇地区和 255 上限。普通 HP 药品的先记账顺序保持原样。
- 招式内容窗口为 `(144, 88, 88, 64)`，提示为 `(8, 136, 120, 16)`。
  使用原生 FONT_NORMAL、11 像素标签偏移、16 像素行距，选择边框和提示
  边框分别绘制。CPU 窗口排队后在 VBlank 发布。

## 原作对照

参考 pret/pokefirered 提交 `037335f4c725d7c9aecdac87066f2002b4bd7e14`：

- `src/party_menu.c`：ShowMoveSelectWindow、ItemUseCB_TryRestorePP、
  ItemUseCB_PPUp、Task_HandleRestoreWhichMoveInput、TryUsePPItemOutsideBattle、
  ItemUseCB_RestorePP、ReturnToUseOnWhichMon。
- `src/pokemon.c`：PokemonItemUseNoEffect、PokemonUseItemEffects 的 PP 分支、
  UPDATE_FRIENDSHIP_FROM_ITEM、CalculatePPWithBonus。
- `src/menu.c`：Menu_ProcessInput、Menu_MoveCursor。
- `src/data/pokemon/item_effects.h`、`src/data/battle_moves.h` 及原作常量。

`tools/compare/reproduce_pp_items_original.py` 从固定提交读取实际源码，逐文件
与 `git show` 核对。数值分支、友好度宏、道具表、PP 公式和菜单输入函数
原样提取，由明确的场地服务替身调用；没有用 Rust 实现生成期望值。

最终 69,376 个数值／友好度案例涵盖原作所有基础 PP 档位（含 MOVE_NONE
的 0）、四个槽、四档 bonus、空／差一／满／高于上限的 PP，以及完整
0–255 友好度和八种铃铛／球／地区组合。另有 10,240 个菜单输入案例。
执行效果与使用前检查分别比较，因此也覆盖 PP MAX 的 Sketch 差异。
O0、O2、ASan／UBSan 结果一致，独立重生成的八个文件逐字节一致。
数据和可复现 C 位于 `assets/pp_items_native/`。

这是 PP 数值分支与菜单输入的对照，不是整个 PokemonUseItemEffects、
Party 父任务、PSA 视频或原 ROM 全帧像素的等价证明。

## 测试和实际游玩

50 项相关回归通过，含 7 项新测试以及普通药品、教学机、原生背包的既有
回归。随后将数值矩阵补齐到原作全部基础 PP 档位，重新构建并通过两项
C 对照测试；生产代码不变。测试使用 32 MiB 线程栈，未运行全量测试。
第一次新测试误把 TAIL WHIP 当作 40 PP；按原作表的 30 PP 修正期望值，
修正后的矩阵通过。

Linux debug-server 和 Web debug 构建通过。验证存档来自既有正常游玩检查点：
从 Saffron 中心步行到 Route 7，通过野战消耗 Scratch 的 1 PP，再到 Celadon
正常拾取隐藏 PP UP 和道具球 ETHER，使用游戏 SAVE 得到共同输入。
未注入道具、队员、进度或位置。该旧检查点本身来自一次 Silph 测试败北；
这次验证不把旧测试的失败改记为通过。

两端通过实际方向键和 A/B 验证：

- 两招式队员显示两行 `-`，UP 循环到末招；B 返回原队员，再取消回背包。
- 满 PP 招式拒绝 Ether，数量不变；正常动画结束前队伍和数量不变，
  确认后 Scratch 34→35、Ether 1→0。
- 所有招式满 PP 时 Elixir 拒绝；从同一输入另开验证分支，跳过动画后
  Elixir 1→0、Scratch 34→35，其他队伍字段不变。
- PP UP 选择后排 Oddish，跳过动画仍应用：Absorb 20→24、bonus 0→1、
  友好度 107→110、PP UP 1→0。
- 普通 SAVE 1→2，冷加载后 SAVE 2→3。两端队伍、PC、背包、金钱、
  位置、旗标、变量、统计等关键字段一致。网页两次实际加载的 WASM
  散列与构建产物一致，无页面错误。

已查看 Linux／网页的招式窗口、空行、结果文字、PSA、返回和冷加载截图。
Linux 完整 Ether 动画记录 296 个活动场景回调。网页使用无头 SwiftShader，
本次是功能验证，不作稳定 60 FPS 或原 ROM 音画一致性声明。

拾取准备保留了两次失败：第一次把 Route 7 树墙误作出口；第二次隐藏道具
已到账，但旧拾取通知不属于 `frlg.interact` 识别的对话，因此等待超时。
修正验证驱动后通过实际按键和物品数量观察完成拾取；本批没有声称隐藏
道具的旧通知已经迁移为原作剧情回调。

证据目录：
`/home/jerry/develop/firered-recreation-validation-20261019/pp-items-native-20261024/`。
见同目录的 `acceptance.json`、`cross-platform.json`、`selected-tests.log`、
`final-numeric-tests.log`、`native-live/`、`native-elixir/`、`web/`、`web-elixir/`。

树果袋 USE、神奇糖果、进化石和圣灰的后续回调各有实际验证。[树果袋](../regression-berry-pouch-use-native/README.md) · [神奇糖果](../regression-rare-candy-native/README.md) · [进化石](../regression-evolution-stone-native/README.md) · [圣灰](../regression-sacred-ash-native/README.md)

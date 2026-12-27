# 游戏模块设计

这是模块职责、依赖和状态归属的统一入口。目标是用 dotzuki 完整复刻火红的
本篇与活动剧情，当前优先 Web 和 Linux；版本差异与联机暂缓。
结构调整服务于复刻，不以文件数量、抽象层数或回归产物数量衡量进度。

本文区分**当前结构**与**后续约束**。现有拆分保留了公共路径和大量共享字段，
并不代表已经完成封装；以下规则用于新增代码和逐步收敛既有实现。
具体导航见 [场地与流程模块](GAME_MODULES.md) 和 [战斗模块](battle-modules.md)。
导航描述当前源码中的拆分布局；兼容入口继续保留既有公共路径。

## 1. crate 边界

箭头表示允许的工作区依赖。第三方 dotzuki 提供宿主、输入、基础渲染等能力。

```mermaid
flowchart TD
    Linux[Linux 入口：firered-app/main.rs] --> App[firered-app：共享游戏]
    Web[firered-web：浏览器宿主] --> App
    Mobile[firered-mobile：移动端 C ABI] --> App
    GBA[firered-gba：GBA 裸机卡带宿主] --> App
    App --> Data[firered-data：模型、规则、资源]
    Web --> Data
    GBA --> Data
    Probe[map_probe：开发工具] --> Data
```

| 单元 | 拥有的职责 | 不应承担的职责 |
| --- | --- | --- |
| `firered-data` | `Mon`、`SaveState` 等模型，地图/剧情/物品资源，确定性规则及原作数据解释器（含 `platform` 裸机原语与 `m4a` 音序器） | 应用场景调度、窗口/浏览器宿主、设备 I/O；不得反向依赖 app |
| `firered-app` 库 | 所有平台共用的场地、剧情、战斗、菜单、动画、存档映射 | 在不同平台复制一套玩法 |
| `firered-app/src/main.rs` | Linux/CLI 启动、dotzuki 窗口接线、无窗口调试入口 | 新增剧情、伤害、移动或菜单规则 |
| `firered-web` | Canvas 宿主、浏览器输入/音频输出、启动参数与调试桥 | 修补只在网页生效的游戏规则 |
| `firered-mobile`、`mobile/` | C ABI、平台生命周期、工作线程、像素/输入传递 | 另建战斗、存档或游戏循环规则 |
| `firered-gba` | `thumbv4t-none-eabi` 裸机入口、硬件 PPU/DMA 显示提交、DirectSound/PSG 混音驱动、128 KiB Flash 存档驱动 | 复制战斗/场地/剧情规则 |
| `tools/map_probe`、`tools/{studio,checks,tests}`、`scripts/` | 提取、编辑、验证、调试驱动（`tools/` 顶层仅保留核心 CLI/CI/服务入口） | 成为正式运行时依赖、另一套权威游戏实现 |

`firered-data` 当前依赖 dotzuki 的资源、颜色、绘图类型，也含原作 UI 的基础
状态机，因此它不是纯静态表集合。规则计算与资源绘制应在 crate 内分开；
暂不为了层次名称增加新 crate。`firered-data` 与 `firered-app` 均严禁引入
`web-sys`、`wasm-bindgen`、`js-sys`、`winit` 等浏览器或窗口壳依赖：浏览器
`localStorage` 与 `web_audio` 位于 `firered-web`，通过 `storage::HostStringSaveBackend`
和 `sfx::ExternalPreviewAudioBackend` 窄回调注册；宿主 JSON 调试协议（`debug_proto`）
与 `game/debug_state` 大型快照方法仅在宿主特性下编译，不进入裸机 `firered-gba`。

### dotzuki 与游戏的边界

dotzuki 依赖在工作区统一固定到同一完整 Git 提交。通用能力缺失时，在引擎分支
补充窄接口和测试，再更新游戏依赖；不把整份引擎 crate 复制到 `third_party/`，
也不在游戏中继续维护窗口循环、输入缓冲或通用寻路的第二份实现。

| 能力 | 当前所有者与接线 |
| --- | --- |
| 原生窗口、事件等待、按键短按缓冲、十键掩码与独立按下通道 | dotzuki `renderer::{window,input}`；Linux 入口通过 `dotzuki_app::run` 驱动共享游戏 |
| 浏览器固定逻辑帧、有限补帧、后台恢复、渲染 FPS、Escape 行为 | dotzuki `web::game_shell`；`firered-web` 只接启动参数、场景、音频和调试接口 |
| 像素缓冲、图块绘制、PNG 资源缓存 | dotzuki engine／renderer；火红拥有原作调色板、窗口／DMA 发布阶段和资源解释 |
| 通用 BFS、节点上限、确定的邻居顺序 | dotzuki `overworld::navigation::find_route_matching`；游戏 `navigation` 是薄适配，`game_navigation` 提供原作碰撞、门、NPC、剧情锁与交互意图。每次落脚重新规划，点击移动仍默认关闭 |
| 原作脚本、任务、VBlank／RNG、战斗与存档映射 | 火红；相同名称不代表可以替换成引擎通用 JRPG 规则 |

宿主更新一次才推进一次游戏；绘制或设备刷新不得补写游戏状态。引擎只收到
输入快照、绘图目标或只读移动提供方，不持有 `FireRedGame`、宝可梦数据或剧情旗标。

仍需收敛的边界已明确：`audio::AudioOut` 的设备格式选择与通道转换可进入
dotzuki 音频输出层，但当前引擎 `CpalOutput` 固定 44.1 kHz 双声道，不能直接替换
游戏的设备协商；原作混音／音序仍留在游戏。移动端当前 C ABI 使用专用大栈线程，
dotzuki `MobileRuntime` 则由宿主串行调用并拥有 PCM／存档导入导出接口，尚不能等价
替换。后续分别补齐输出适配与线程接线后验证，不将 Title／Boot 业务交接搬进引擎。
桌面与移动端的关都主循环由 `boot::Root` 处理片尾软复位、标题重播和启动交接。
游戏实例持有 `storage::SaveSlot`。正式游戏使用平台存档，Studio 每次创建剧情预览都使用独立的内存槽。
名人堂记录的保留、普通 SAVE 提交与旧档迁移规则属于游戏。

## 2. app 内部按游戏职责划分

下表是逻辑边界，路径列是现有位置，并非声称已有 `world`、`ui` 等目录。

| 职责域 | 当前入口/位置（相对 `crates/firered-app/src/`） | 负责的事情 |
| --- | --- | --- |
| 会话与调度 | `boot`、`title`、`game/{initialization,frame_callback,scene_dispatch,frame_update}` | 启动/继续、活动模态 CB2/VBlank 显式分发、帧阶段和输入交接 |
| 场地 | `game/{player_movement,field_movement_frame,collision,warps,map_entry,field_objects}` | 人物/NPC、碰撞、出入口、场地任务、相机 |
| 剧情 | `game/script_*`、`game/native_script*_game`、`game/{coord_events,field_interaction,signpost}` | 脚本准入、执行、等待与恢复，flags/vars 和交互分发；告示牌取消在场地输入阶段替换脚本，菜单交接由共享任务池推进 |
| 战斗 | `battle/`、`double_battle/`；场地桥在 `game/{battle_*,double_battle_frame}` | 规则/回合/结算与战斗表现；桥负责入场、状态同步和返回剧情 |
| 菜单与服务 | `ui/`、`game/party_bag_game`、`party_menu`、`storage_*`、`naming_screen`、`game/pc_*`、`game/shop_*`、`summary` 等 | 开始菜单、设置、图鉴页面、摘要、训练家卡、背包、队伍、电脑、命名、商店等各自的进入、输入、退出事务 |
| 演出与公共表现 | `move_anim`、`sprite_anim`、`battle_text`、`native_*_text`、`native_palette`、`fade`、`sfx`、`gba_ppu`、`game/gba_field_view`、`battle/gba_battle_view` | 动画解释、文字打印、窗口/调色板发布、声音请求、实例级 `TilesetDirtyTracker`、共享 BGR555/FNV-1a/Mode0 4bpp BG0 光栅原语及裸机只读 PPU 视图快照 |
| 持久化 | `game/save_state`、`storage`；模型与流式 `.sav` 编解码在 data 的 `save`、`gba_sav` | 游戏状态映射、兼容读档、4 KiB 扇区流式 Flash 读写、存储介质抽象 |
| 内容扩展与预览 | `game/{subsystems,studio_scene_preview}`、`studio_ui`、data 的 `authored_*`/`studio_*` | 复用正式规则和资源接口加载内容、隔离 Studio 覆写与脚本调试器子系统 |

调用原则是：**宿主驱动共享游戏，调度层调用功能所有者，所有者使用规则与表现
组件**。功能所有者是管理该功能状态、推进及结束的模块。绘图或数值模块不应
反过来操作 `FireRedGame`，独立菜单之间通过调用方交接，不能互相接管对方字段。

现有 `impl FireRedGame` 子模块仍可通过 `pub(super)` 访问大量状态；这是兼容
现状，不是新增独立组件必须接受整个 `&mut FireRedGame` 的理由。
优先传所需数据/窄接口，返回功能专属的 `Outcome`、`Effect` 或明确结果，
由原有调用点按原顺序执行副作用。不要引入全局事件总线改变原作回调顺序。

## 3. 状态只能有明确的写入所有者

| 状态 | 当前归属 | 写入和交接约束 |
| --- | --- | --- |
| 队伍、背包、钱、剧情 flags/vars、图鉴 | `game/state`；存档模型为 `SaveState` | 由负责业务的场地/战斗桥提交；绘制不得扣物品、发奖励或解锁剧情 |
| 战斗临时状态、出战槽、回合与命中控制器 | `battle/state`、`double_battle/state` | 战斗所有者推进；`game/{battle_frame,double_battle_frame}` 在现有同步点接回队伍、背包和结算，避免重复提交 |
| 随机数序列 | 游戏 RNG，战斗持有同步副本 | 沿用 `battle_frame` 的同步点；不得在绘制/日志中取随机数，不得为新子模块另起随机序列 |
| 输入、按键重复与本帧锁快照 | `input_dispatch`、`frame_callback`、`script_input`、对应活动场景 | 每帧由当前所有者消费；剧情终止确认的登记按键由脚本输入所有者暂存，脚本停止执行后的场地阶段仅消费一次，仍遵守场地锁且不改写全局按键；关闭菜单的同一次按键不能选择下一页 |
| 菜单页、光标、返回来源、进行中的道具事务 | 对应菜单/任务所有者 | 进入时创建，退出回调交还；返回地址和业务来源不能塞进共享导航记忆 |
| 地图对象、场地移动、切图状态 | 场地模块 | 地图数据提供定义，运行时持有实例；落脚/楼梯/门事件由原有阶段触发 |
| CPU 窗口、已发布画面、调色板和待传输资源 | 对应场景的 video/render 组件 | 更新、排队、VBlank 发布、绘制是不同阶段；退出时仍须交接未完成传输 |
| 存储位置与介质 | `storage` | 不把文件路径、localStorage 或设备句柄传入规则层 |

新增字段之前先确认它是持久状态、场景临时状态还是派生缓存：

- 持久状态走 `SaveState` 与 `game/save_state`，考虑旧存档默认值及往返验证。
- 临时状态放进功能所有者；需要挂到游戏时优先一个有类型的状态对象，避免散落
  多个互相约束的 bool/计数器。不要机械地把既有所有字段一次性打包迁移。
- 派生缓存写明来源、失效条件和生命周期；不得成为第二份权威业务状态。
- 调试观察应读取现有状态；新增观测不得推进时钟、改变 RNG 或保存用户游戏。

## 4. 帧顺序和复刻语义是接口的一部分

当前场地主入口为：物理输入 → `update`/`update_processed` →
`advance_vblank_rng` → HELP 门禁 → `update_game_callback` → 当前场景帧逻辑。
Title 自己采样输入并推进同一 VBlank，再把已处理输入交给
`update_game_callback`；宿主随后调用 `draw`。
这是入口导航，不可据此重新排列各场景内部的脚本、任务、精灵及 VBlank 阶段。
电脑盒子／孵化／场地改名／捕获命名的背景初始化或同步窗口绘制跨越 VBlank 时，`game/naming_frame` 在
Game 和 Title 的输入采样之前续跑未完成回调：继续中断时钟，回调返回后才
采样下一次按键、运行 HELP／场地逻辑和主循环尾部，不把每次显示刷新都当成
一次已完成的游戏回调。

- `frame_callback` 管回调/发布顺序，`frame_update` 管活动功能调度，
  `frame_render` 管画面合成。三者新增接线即可，业务实现进入负责模块。
- `draw(&mut self, ...)` 的现有签名允许缓存工作，但绘制次数不得决定游戏
  结果、计时或道具消耗。游戏推进不依赖宿主显示器刷新率。
- 输入锁使用帧初快照。提前返回、RunTasks 顺序、RNG 调用次数、原作整数
  宽度和任务完成后的下一帧交接都属于行为，不能以“整理”为由改变。
- 原作脚本/任务解释与宿主适配分开。`native_*` 代表特定原作语义，
  `*_game` 负责接入游戏；不要再复制一套仅供测试通过的“原生”流程。
- 脚本启用状态、玩家控制锁和对象冻结分开判断。YESNO／多项选择等已经接入
  返回任务的 Legacy 等待是停机状态；输入任务恢复脚本后，下次 ScriptContext
  才执行字节码。`release*` 解冻对象，不提前解除仍在运行的脚本控制锁。
  七岛轮船目的地菜单复用 `game/script_multichoice`，保留其固定窗口和行距；
  special 内联创建，waitstate 停机，调色板门禁与回答后恢复均由共用任务处理。
  场地电脑由原作 `EventScript_PC` 管开关机、选择与图鉴评价；选择器复用多选任务，
  `game/pc_field` 持有存储／玩家电脑／名人堂服务的调用者，实际退出才恢复 waitstate。
  大木评价复用场地打印器，原脚本依次等待文字、奖励音乐和新按键。
  `ListMenu` 的 special 本身内联返回，后续 `waitstate` 才停机；列表回答／销毁任务
  明确恢复调用者，窗口消失和任务缺失不代表成功返回。暂停的徽章列表仍拥有窗口。
  摇屏／电梯由 `game/field_shake` 的共享任务推进；special 内联返回，任务结束才
  启用停机调用者，已有的剧情延时继续计数。电梯窗景是独立的优先级8任务。
  圣安奴号离港同样由 `game/ss_anne_scene` 的优先级8任务明确恢复调用者，
  船体任务与尾流／烟雾精灵各自推进，不能以动画或任务消失推断剧情完成。
  `pokemart` 由 `game/shop_field` 的退出任务恢复；商店买卖／重建回调不能继续运行
  底下的场地。返回文字任务新建同优先级菜单时，保留原任务链的当帧遍历顺序。
  场地 Easy Chat 由 `game/easy_chat_field` 管编辑、保存的返回回调及场地重建。
  special 当帧创建的优先级0初始化任务由场地 RunTasks 执行；图形 DMA 等待
  保留同一回调，Game／Title 在下一次 ReadKeys 之前续跑，完成后才推进回调尾部。
  原剧情没有 waitstate，special 后的 fadescreen 内联执行；返场先轮询真实
  调色板，再运行优先级10的 ContinueScript 任务，不能以编辑窗口消失推断完成。
  图鉴奖状由 `game/diploma` 管初始化、同步打印续跑、奖励音乐等待与关闭；
  `video` 只管理原图块、窗口、DMA 和调色板。设计师室的返回使用优先级10
  ExitNonDoor 任务，天气淡入结束才解冻对象、交还控制，原 waitstate 不继续执行。
  诞生之岛三角岩石由 `game/deoxys_triangle` 的交互／等待／移动任务推进；
  场地效果活动位与任务是否存在分开，等待任务启用调用者后，下次脚本回调才继续。
- 单打与双打共享已证明语义相同的规则。双打的目标、原始队伍槽号、替补
  与行动排序保留独立所有者；不为消除文本重复强行合并回合控制器。
- 热路径避免每帧文件读取、JSON 解析、全资源扫描和重复分配。
  资源预加载/缓存必须保留明确失效点，不能让提帧修改逻辑帧数或输入节奏。

## 5. 新代码放在哪里

| 需求 | 首选位置 |
| --- | --- |
| 地图、剧情、种族、招式、物品数据变化 | 现有内容/提取流程、`firered/assets`、data 对应模块 |
| 不需要场景状态的伤害、成长、捕获等规则 | data 对应规则模块；已有战斗阶段规则仍先修在原所有者 |
| 门、楼梯、移动、地图事件 | `game` 中对应场地模块 |
| 新剧情指令/特殊服务 | 数据指令定义与剧情分发；复杂服务进入独立功能模块 |
| 单打/双打回合或招式效果 | 对应战斗阶段模块，见战斗导航 |
| 菜单/道具交互 | 对应 UI/事务所有者，公共绘制放表现组件 |
| 新的返回场地流程 | 现有 `field_party_return` 或对应返回所有者；保留返回来源 |
| 平台输入、音频设备、存储差异 | 先查 dotzuki 现有宿主／输出接口；通用能力在引擎补齐，游戏平台壳与适配模块只接线 |
| 新的回归 | 同功能测试目录和已有驱动；先复用存档与夹具 |

新增功能先查既有所有者。确有独立生命周期再开模块；按需要拆出 `state`、
`flow`、`render`、`tests`，不预建空文件和空抽象。文件按功能命名，避免新增
`misc`、`utils2`、编号版本或按开发批次命名的正式实现。

`game.rs`、`battle.rs`、`double_battle.rs` 继续做兼容入口，只保留模块声明、
导入/导出、薄适配及已有测试接线。新增 API 使用明确导出；可见性从私有开始，
按需放宽到父模块，不用扩大 `pub` 或泛滥的 `use super::*` 绕过职责边界。
既有宽导入在接触具体功能时逐步缩小，避免一次性改动整个模块树。

正式 Rust 实现进入 crate 的 `src/`，测试代码进入对应测试模块；新实现不要
放入 `assets/recreation-*` 再用 `#[path]` 接入。资源可以用 `include_bytes!`
等加载，移动代码时必须验证相对路径仍指向同一内容。
`*_gen.rs` 和提取资源由原生成器更新；不能通过手改生成结果维持第二套规则。

## 6. 已知结构债务与推进顺序

| 顺序 | 当前状态 | 持续约束 |
| --- | --- | --- |
| 1 | 原 `assets/recreation-*` 下的 Rust 实现与测试已全部迁回 `crates/*/src/`；`check_architecture.py` 拒绝外部 `.rs` 挂载 | 新增代码与测试直接放入所属 crate 的 `src/` 或对应 `tests/`，保留 `assets/` 内的原始对照数据夹具 |
| 2 | `FireRedGame` 与战斗结构仍是大状态集合，子模块共享父作用域 | 每次开发一个功能时确定单一状态所有者，减少新增散字段和跨模块直接写入；以调用边界而非目录数验收 |
| 3 | `StartMenu`、设置、图鉴页、摘要与训练家卡绘制已迁至 `crates/firered-app/src/ui/`，`battle` 保留兼容重导出 | 新增场地菜单直接依赖 `ui` 或各自功能模块，不得新增对活动 `Battle` 运行状态的依赖 |
| 4 | `move_anim`、`battle/move_effects`、`double_battle/effects` 已按解释器/任务/精灵及招式效果阶段拆分子模块 | 后续新增视觉任务或招式效果进入对应子模块，固定指令与随机数顺序，保持原作对照 |
| 5 | Web、桌面与移动端的关都启动/片尾软复位/标题重启统一复用 `boot::Root` | 预览复用游戏解释器，不另建平台专用的启动或规则循环 |

这些是待收敛项，不是本次已完成的重构，也不构成游戏已经完整复刻的声明。
无需在继续游戏功能前先做全仓库迁移；一次修改只处理一个可验证的边界。

## 7. 可执行检查与交付要求

从仓库根运行，无需 ROM、Rust 构建或生成报告：

```sh
python3 firered/tools/check_architecture.py
python3 -B firered/tools/test_check_architecture.py
```

检查器约束工作区依赖方向、共享 crate 的平台依赖隔离（禁止 `firered-data` 与
`firered-app` 依赖 `web-sys`、`wasm-bindgen`、`js-sys`、`winit`）、裸机 `firered-gba`
特性隔离（禁止启用 `std`、`studio`、`studio-preview`、`debug-server`、`pcm-assets`、
`audio-mixer` 等宿主特性）、默认功能中的点击移动、三个兼容入口的行数上限
（550 / 820 / 550，含注释和测试接线）与零非测试 `#[path]` 跨级挂载、`gba_ppu.rs`
禁止全局可变/同步静态状态、主状态结构体顶层字段水位上限（`FireRedGame` ≤ 465、
`Battle` ≤ 432、`DoubleBattle` ≤ 160），以及 `tools/` 顶层扁平脚本数量上限
（≤ 20，内部模块、检查与测试归入 `tools/{studio,checks,tests}/`）。同时 CI
`gba-rom-guard` 通过 `tools/checks/check_gba_rom_budget.py` 强制校验裸机出货版
ROM 容量（≤ 30.00 MiB）、静态 EWRAM（≤ 8.00 KiB）、IWRAM 热核与硬件主栈余量
（≥ 20.00 KiB）、单打/动画函数 Thumb 栈帧上限（≤ 6.00 KiB）及零宿主 JSON/Studio 符号泄露。
上限给正常接线留有余量，不能靠压缩代码、整文件 `include!` 或随意提高上限规避。
添加 crate 时同步说明职责及依赖，再更新检查器；它不是完整 Rust 语义分析器，不验证状态所有权或复刻正确性。
检查器也拒绝 `third_party/dotzuki-*` crate、本地引擎路径覆盖、未固定完整提交的
Git 引擎依赖和多个引擎修订混用；这是依赖边界检查，不是对游戏语义的自动判断。
该检查也接入 `scripts/battery.sh` 的 `architecture` 阶段及默认/quick 流程。

改变模块边界或共享接口时，按实际影响运行 Linux/Web 检查：

```sh
cd firered
cargo check -p firered-app --bins --features debug-server,studio-preview
cargo check -p firered-web --target wasm32-unknown-unknown
# 涉及移动端共享 API 或 feature 时再检查：
cargo check -p firered-mobile
```

再运行受影响功能的既有测试；状态迁移验证存档往返，时序/RNG 迁移验证原作
轨迹，UI 修改使用现有检查点看实际画面。结构移动和玩法修复分开验证，已知
失败不得以删除断言或放宽预期隐藏。纯文档修改无需启动整场游戏回归。

保留代码、正式素材、可复用测试/夹具、必要检查点和简短待办。临时日志、截图、
录屏、源树快照和重复构建用完清理；历史回归记录不追加到模块导航。
根 `assets/` 中仍有编译引用和维护中的夹具，不能因目录被忽略就整体当缓存删除。
个人存档不作为回归输出；本机复用档见 `assets/local-checkpoints/`。

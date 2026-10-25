# 战斗代码模块

全局职责与依赖规则见 [游戏模块设计](ARCHITECTURE.md)。本文只维护当前战斗
代码导航与边界，不记录每轮回归流水账。
本文描述本地已完成的拆分布局；设计提交本身不包含此前尚未提交的源码拆分。
未纳入拆分的版本中，对应实现仍位于 `battle.rs` 和 `double_battle.rs`。

`crates/firered-app/src/battle.rs` 和 `double_battle.rs` 是兼容入口：保留原有类型、函数导出和既有原生脚本模块的路径。实现位于对应的 `battle/`、`double_battle/` 目录。调用方继续使用 `crate::battle::Battle`、`crate::battle::StartMenu`、`crate::double_battle::DoubleBattle` 等原有路径。

这是结构拆分，不改变战斗规则、控制器顺序、随机数调用、输入、存档格式或绘制时序。旧的原生脚本适配模块没有重新实现。

## 单打与共用界面

以下文件均相对于 `crates/firered-app/src/battle/`。

| 职责 | 文件 |
| --- | --- |
| 战斗状态、事件、构造 | `state.rs`、`setup.rs` |
| 每帧更新、回合编排、文本步骤 | `update.rs`、`turn.rs`、`script_steps.rs`、`messages.rs` |
| 招式选择、行动限制、伤害与效果 | `move_selection.rs`、`mobility.rs`、`combat_math.rs`、`strike.rs`、`move_effects.rs`、`hit_effects.rs` |
| HP、濒死、替身等控制器推进 | `hit_controller.rs` |
| AI 评分、可行性、行动选择、训练家道具 | `ai_moves.rs`、`ai_viability.rs`、`ai_actions.rs`、`trainer_items.rs` |
| 特性、天气、回合末、延迟攻击 | `entry_abilities.rs`、`weather.rs`、`end_turn.rs`、`future_attack.rs` |
| 换人、经验、胜负 | `switching.rs`、`experience.rs`、`outcome.rs` |
| 道具使用、捕获、教学战斗 | `items.rs`、`capture.rs`、`tutorial.rs` |
| 入场、招式动画、整场绘制、血条、绘图工具、音效 | `sendout.rs`、`animation.rs`、`animation_render.rs`、`render.rs`、`healthbox.rs`、`drawing.rs`、`audio.rs` |
| 开始菜单状态、输入、绘制 | `field_menu.rs`、`field_menu_input.rs`、`field_menu_render.rs` |
| 背包、摘要、选项、窗口和训练家卡 | `bag.rs`、`summary.rs`、`options.rs`、`windows.rs`、`trainer_card.rs` |
| 图鉴列表、页面与捕获登记 | `pokedex_list.rs`、`pokedex_pages.rs`、`pokedex_registration.rs` |
| 调试观察接口 | `debug.rs` |

原有 `native_action`、`native_pp`、`status_pp`、`single_flow`、`move_end`、`action_finished`、`opponent_switch`、捕获及 Present 等模块保留原有职责。新增代码应进入负责该阶段的模块，避免继续向入口文件堆积实现。

## 双打

以下文件均相对于 `crates/firered-app/src/double_battle/`。

| 职责 | 文件 |
| --- | --- |
| 状态、单个出战成员、构造和入场 | `state.rs`、`battler.rs`、`setup.rs` |
| 行动选择、目标选择、回合和招式执行 | `selection.rs`、`targeting.rs`、`turn.rs`、`execution.rs` |
| 行动限制、命中、效果、伤害与后续效果 | `mobility.rs`、`accuracy.rs`、`effects.rs`、`strike.rs`、`hit_effects.rs` |
| HP 和招式结算控制器、气合拳预备 | `hit_controller.rs`、`focus_punch.rs` |
| AI、训练家道具、玩家道具、特性 | `ai.rs`、`trainer_items.rs`、`items.rs`、`entry_abilities.rs` |
| 换人、强制替补界面、经验、回合末、胜负 | `switching.rs`、`required_party.rs`、`experience.rs`、`end_turn.rs`、`outcome.rs` |
| 每帧 UI、消息、入场、动画、渲染、音效 | `update.rs`、`messages.rs`、`sendout.rs`、`animation_control.rs`、`render.rs`、`audio.rs` |
| 调试观察接口 | `debug.rs` |

原有 `use_move`、`action_finished`、`opponent_switch`、`present` 模块继续承担原生脚本阶段的适配。单打 `dispatch_effect` 与双打 `execute_action_target` 分别位于 `move_effects.rs`、`effects.rs`；本次保留其分发顺序和函数体，以便单独审查后续的内部拆分。

## 边界与测试

- `game/battle_frame` 负责场地与战斗之间的 RNG、队伍、背包及结果交接；
  战斗内的回合/效果模块不接管地图、剧情或存储介质。保持现有同步时机。
- START 菜单、图鉴/摘要绘图位于 `battle/` 是历史布局，逻辑上属于公共 UI。
  新场地功能不得因此依赖战斗运行状态；后续迁移保留兼容重导出。
- 单双打共享已确认语义相同的规则和表现组件；目标、队伍槽位及替补流程保留
  各自所有者，不以强行共用控制器消除差异。大型效果分发仍需后续按效果族整理。
- 状态字段、原来在入口内私有的函数和固有方法使用 `pub(super)`，只供战斗模块及其子模块协作。入口显式重导出原有名称；对外可见性保持不变。
- 子模块使用 `use super::*` 共享入口的类型和兼容名称，不增加新的运行时抽象、分配或动态分发。
- 原有内联测试放入 `battle/tests/` 和 `double_battle/tests/`。历史测试模块名多数保留，物理文件采用功能名，例如双打 `tests537` 对应 `tests/sendout_rendering.rs`。
- 最大的原 `tests` 模块使用 `tests/core.rs` 保存共享夹具，并按功能分到 `tests/core/`；双打替补回归类似地放在 `tests/replacement_flow/`。因此这些测试的完整名称多出一个功能分组，函数名不变。
- 原先已经独立的测试和外部原作对照夹具仍使用原路径。资源 `include_bytes!` / `include_str!` 随文件位置调整，指向相同文件。
- Studio 的边框预览从 `battle/windows.rs` 读取；需要共享战斗测试夹具的探针追加到相应 `tests/core.rs`，其他临时测试仍可通过兼容入口注册。

相关检查：

```sh
cd firered
# battle:: 过滤同时匹配单打和双打命名空间。
RUST_MIN_STACK=33554432 cargo test -p firered-app --lib battle:: -- --test-threads=4
cargo check -p firered-web --target wasm32-unknown-unknown
```

拆分前已存在的双打 Roar 替补回归失败单独保留；不要用结构重构来掩盖或顺便改动玩法差异。

# 懒惰特性回合验证

这项修复补上整个游戏可编辑审查中发现的运行时缺口：在编辑器为宝可梦选择原生 `TRUANT` 后，单打和双打首次行动都会提前进入偷懒。旧单打测试只断言计数器，没有断言伤害或 PP；旧双打测试甚至把首次偷懒当成预期。

新测试从双方实际回合输出检查伤害、PP 和偷懒提示，先复现失败（`before.log`），再验证“行动、偷懒、行动”。计数器在回合结束的特性阶段推进，睡眠和道具回合也计入；换入者拥有独立计数器。双打区分回合中与结束后的濒死替换。

参考原作的 [行动取消检查和回合结束特性处理](https://github.com/pret/pokefirered/blob/master/src/battle_util.c) 及 [换入处理](https://github.com/pret/pokefirered/blob/master/src/battle_script_commands.c)。本项不声称已复现原作所有行动取消优先级、技能交换、追打及双打动画时序。

测试命令：

```sh
cargo test --manifest-path firered/Cargo.toml -p firered-app --lib --no-default-features truant_
cargo test --manifest-path firered/Cargo.toml -p firered-app --lib --no-default-features battle::
```

专项测试包括双方三回合伤害/PP、睡眠和道具回合、玩家主动换入、单打更换者计数器清理，以及双打回合结束前/后的替换。现有编辑器的宝可梦特性字段和 `record.patch` AI 工具沿用原生 `TRUANT` 标识；本项没有增加新的自定义特性规则，也没有修改游戏内容或用户存档。

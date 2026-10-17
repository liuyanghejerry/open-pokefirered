# 双打已倒下队友目标的改选

问题：选中队友后，如果其在出招前已倒下，`pick_target` 返回None，攻击被取消。原作 `HandleAction_UseMove` 会将该目标改为攻击者正对面的敌人；该敌人也缺席时换至另一侧敌人。这一替换在重定向逻辑之后，不应再次执行 Follow Me / Lightning Rod。

修复：存活队友仍保持原目标；已倒下的同侧目标依次选择攻击者同flank敌人和另一个敌人。无敌人可用时仍返回None。未改敌方目标替换、随机目标与不听话随机目标路径。

证据：`assets/recreation-double-absent-ally/` 保存修改前源码、差异、原C分支、独立host C运行器与日志。运行器直接提取原函数最后的absent-target分支，position/side helpers用原四位置identity语义，在actor存活且至少一名敌人存活时枚举72组。不是完整原函数、ARM或原ROM实机执行证明。

新增两个回归：

- 72组逐行比较实际`pick_target`与原C结果，包含双方、两个flank、存活队友、已倒下队友和敌人替换，确认没有新RNG；队友替换场景另设置Follow Me与Lightning Rod，确认不在替换后再重定向。
- 双方四actor位置×正对敌人存活/缺席共8场实际shared双打实时SCRATCH：确认目标身份、准备与DataHp前HP不变、实际写回伤害、存活攻击者/倒下队友/另一敌人HP不被误改。场景在执行前设定队友倒下，不冒充完整入场或前一招击倒队友的合法存档流程。

早期测试误用MatchedDoubleStrike字段`target`导致编译失败，已修正为`target_slot`，失败日志保留。专项5 passed /0 failed（含3既有absent测试）。最终完整回归与构建结果见acceptance.json。

本轮无截图或存档访问。本修复不证明完整双打濒死/替换/原生通关或完整复刻。完整剧情、活动和跨平台验收继续。

最终完整回归2734 passed /0 failed /11 ignored，224.53s；Linux build和Web wasm check实际exit0。三项初末源码/fixture哈希一致且与当前工作树再核对。完整记录见acceptance.json。

# 双打濒死的强制玩家选人屏障

生产shared实时双打不再在replace_fainted里选首个活bench。缺席槽按原battler ID顺序标记，消息/经验控制器完成后打开强制队伍页面；选择完成后继续换入，不提交新行动、不递增回合或扣PP。敌方仍使用既有备用选择；旧immediate/eager测试路径保留原自动换人，不作为实际游戏流程证明。

支持B/CANCEL不能退出、濒死/蛋/已在场成员拒绝，玩家可选择任意有效备用；两槽按原顺序处理，先选者已占位，另一槽不能重复。玩家换入遭撒菱倒下时停止旧自动bench cascade，存储0HP并再次打开选择；中途撒菱重选完成后才恢复pending_turn，回合末替换不会重跑回合。

新增两专项覆盖非首个备用选择、不可取消、无效拒绝、无行动/RNG/回合消费，以及双槽同时缺席、选入1HP成员被三层撒菱击倒、重选同槽、占位拒绝和另一槽选择。原HandleFaintedMon/openpartyscreen与party_menu.c的SEND_OUT不可取消、ShouldUseChooseMonText作为依据，摘录沿前阶段证据。

未完整对齐：原选择成员后还有SEND OUT/SUMMARY操作窗及拒绝音效/打印时序；当前确认成员即换入。换入消息/动画与敌方重选沿用现有实现，不声明完整原作controller或ROM逐帧一致。这是向完整复刻推进的强制选择屏障，不能当整条party UI验收完成。

证据目录 assets/recreation-double-forced-party，含修改前源码、差异、专项/全量/构建日志及原生存档驱动。最终以acceptance.json记录实际终端与原生结果。

初次原生验证已进入强制party且B未取消，但脚本误从dbattle.msg读取拒绝提示；现有debug字段没有包含bench_msg，断言失败日志留存。修正为检查party/成员身份保持并截图目视拒绝文字，不据此修改游戏规则或删去有效拒绝检查。

原生截图发现已回复的走路草仍显示40HP而实时模型42：live_strike回调提前返回，强制页打开前未走普通store_battler同步。现advance_required_replacements先同步双方已提交HP/状态/PP，再建立party页面；专项追加实际live HP17/旧party HP的页面同步断言。修前完整2737/0/11、245.49s与Linux/Web成功是旧版证据，已归档before-party-live-sync；正在运行的原生QA按精确脚本PID主动SIGINT，实际exit130留存，不算通过。修订后的完整回归与原生结果另以最终acceptance为准。

最终2737 passed /0 failed /11 ignored，206.20s；Linux build与Web wasm check实际exit0，初末源码/素材hash稳定再核对。修后Linux二进制真实Route12训练家双打出现强制party，B不退出、Charizard濒死与Oddish在场拒绝提示目视核验，party走路草正确42/47，实际按键选RATICATE后继续。训练家获胜/返回overworld/保存副本通过（Charizard0/Oddish27/Raticate52）；原存档SHA不变，当前二进制匹配，native实际exit0，12张framebuffer PNG已目视核验。强制选择屏障通过不代表完整submenu/SUMMARY/音效或原作ROM调度验收通过。最终证据acceptance.json。

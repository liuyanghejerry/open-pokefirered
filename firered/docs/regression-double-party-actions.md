# 双打强制选人的操作窗与战斗 SUMMARY

原HandleChooseMonSelection先建立selection window，GetPartyMenuActionsTypeInBattle令普通成员SEND OUT/SUMMARY/CANCEL、蛋SUMMARY/CANCEL。现在A选择成员先开操作窗，SEND OUT才检查濒死和占位；拒绝后A/B确认回到强制队伍页。操作窗B/CANCEL只关窗，主party B/CANCEL用原SE_FAILURE不能退出；其他接受/移动/发送及原SendMon拒绝用SE_SELECT，不能笼统把全部拒绝设为failure音效。

复用StartMenu的实际Summary renderer，抽出draw_summary保持原字段/页绘制；双打持有只读Summary状态，可以浏览成员、INFO/SKILLS/KNOWN MOVES、MOVE INFO及现有21帧翻页（完整task时间线未重新独立验收），蛋只INFO，非INFO浏览跳过蛋。INFO A或B退出回到最后查看成员的操作窗；MOVE INFO B回KNOWN MOVES。战斗中A不建立招式交换，详情右上只显示原PICK，不误标SWITCH；字段默认非battle保留原field summary表现。

新增1专项，更新上一阶段2专项的按键流程以保留原断言：发送需要二次A，拒绝要确认，蛋不存在SEND OUT而非直接EGG拒绝。检查取消失败音效、开窗不换入、Summary浏览/页/详情/不变招式/无RNG回合消费/返回最后成员操作窗；原双槽/占位/撒菱重选仍覆盖。两张实际shared合成画面已目视检查，不当原生或ROM。编译初版PathBuf借用及翻页controls新增参数遗漏已修，失败日志保留。

尚未对齐完整原Summary loader/开关页fade/鸣叫任务，以及refusal原文本printer完成后确认的精确callback时序。现在Summary控制器持有在battle局部，不使用field交换行为。整条原作party/summary的逐帧门控仍未完成，完整复刻继续。

证据assets/recreation-double-party-actions，包含源快照/差异、原参考摘录、专项与完整回归/构建/实际native验证日志。最终结果见acceptance.json。

初版native脚本沿用旧注释的12帧等待，但现有FLIP_FRAMES常量为21，导致后续按键仍在翻页或Skills上并误查看PIDGEY，发送断言失败。失败日志与图片保留native-before-flip-wait-fix；修正脚本为21帧，不据此改变已通过专项的翻页控制器。完整回归之后只去掉battle.rs抽出helper的一行空白行尾空格，保留测试源码和format-only.diff，逐行rstrip等价；native启动哈希核对允许仅此明确格式差异，不泛化忽略其他源码变更。

最终原Summary按键音效纠正：MOVE INFO按A即使inBattle禁止swap也原SE_SELECT；B退出详情/summary没有额外SE。新增事件断言保留无swap/RNG/回合变化。最终完整2738 passed/0 failed/11 ignored，211.20s，Linux/Web实际exit0，初末与当前源码严格hash一致（包含格式修订）。最终同一Linux二进制真实Route12双打：强制party、二次A发送拒绝/确认，SEND OUT/SUMMARY/CANCEL，实际RATICATE INFO/HP64 SKILLS/TAIL WHIP详情PICK无SWITCH、B返回操作窗再SEND OUT，胜利返回overworld保存Charizard0/Oddish27/Raticate64，原存档SHA不变/native exit0。17张native framebuffer及2张shared合成图已目视核验，四张最终Summary图与已查看pre-audio图逐字节一致；不冒充ROM或OS/GPU。完整原loader/fades/cry/拒绝打印与换入调度仍未验收。

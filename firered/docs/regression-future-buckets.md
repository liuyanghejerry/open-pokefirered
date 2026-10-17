# 延迟攻击伤害桶与动态类型生命周期审计

进一步读取原 `HandleAction_ActionFinished` 确认，它在每次动作结束时将 `gCurrentMove` 设为 `MOVE_NONE`、将 `dynamicMoveType` 设为零；回合启动也清动态类型。原延迟攻击的回合结束函数设置攻击者、目标和伤害，但没有重新设置这两个变量。此前“觉醒力量/气象球的动态类型残留到延迟攻击”的待实现判断错误，原因是漏读了动作结束函数。历史台账与 acceptance 是当时审计记录，此条结论由本次原文证据明确否定，相关回归文档已追加纠正。

实际行为需要区分两个命令：

- `accuracycheck MOVE_FUTURE_SIGHT / MOVE_DOOM_DESIRE` 有显式招式参数，动态类型为零时使用该参数对应的招式类型。因此此前命中计算使用预知未来的超能类型、破灭之愿的钢类型是正确的，不需要添加全局动态类型状态来改变它。
- `Cmd_datahpupdate` 直接读 `gCurrentMove`。此时它是 `MOVE_NONE`，原招式表的类型为 NORMAL。两种延迟攻击的本体 HP 写回因此更新物理伤害桶，值为实际扣掉的 HP，包含过量伤害夹到剩余 HP 的情况。`SKIP_DMG_TRACK` 只禁止增加 `gTakenDmg` / 忍耐累计；它不禁止更新物理伤害桶。原 SpecialStatuses 的 general dmg 已预设为 0xFFFF，不应当成普通伤害记录。

本次在共享 `write_future_attack_hp` 的本体写回时更新对应物理伤害桶，保留已有特殊伤害桶，不改忍耐累计。零伤害将物理桶写为零。替身分支保持本体两种伤害桶不变。实时控制器仍在血条完成后才调用该写回，非实时计划复用同一规则。

提取原完整 `Cmd_datahpupdate`，初始化为正常延迟攻击到达时的 MOVE_NONE / dynamicType0 / SKIP_DMG_TRACK / special dmg0xFFFF。原 C 120 组零、普通、过量伤害与本体/替身 HP，双方共 240 次对照，检查 HP、替身、物理和特殊伤害桶、忍耐、消失请求。另用双方、两招、两种替身状态共八个实际更新场景确认：提示、动画、闪烁与血条期间，伤害桶仍旧；只有 datahp 写回后，本体桶更新；替身不更新。

专项两个测试通过。完整回归、Linux/Web 检查、修改前源文件和增量 diff 由 `assets/recreation-future-buckets/acceptance.json` 与日志记录。本次 C 控制器为桩，不是 ARM 或全局 ABI 验证；没有新增截图或访问、修改存档。

仍需继续：原生 healthbox 命中特效、完整 moveend 道具分支和其他记录、双打双槽、Enigma/教程等特殊命中流程及实际原生存档场景验收。游戏完整剧情、活动和全部 Dotzuki 平台仍未完成；本次不会把单个战斗修复视为完整复刻完成。

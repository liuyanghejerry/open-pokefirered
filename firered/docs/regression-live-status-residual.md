# 单打回合末逐项遍历与中毒/灼伤控制器

`FinishSingleTurn` 的实际UI路径不再一次执行完整两张回合末表。保留当轮排序和原来存活标记，使用 `AdvanceSingleEndTurn` 按侧计时、Wish、天气和双方各21个槽依次恢复执行。前一项的展示与控制器完成后，才进入下一项。无可见效果的槽遵循原while循环，在同一次调用连续扫过，不人为每槽增加一帧。纯逻辑 `plan_turn` 的 eager API 保留。

中毒、剧毒和灼伤槽只计算伤害并递增剧毒计数，实际 HP 保持原值。`ArmSingleResidual` 按原作脚本执行打印→64 callback固定等待→状态动画→状态控制器确认→自身血条→实际HP/玩家party写回→确认→tryfaint。替身与半无敌按 `Cmd_statusanimation` 原条件跳过状态动画，残余仍扣本体HP，不扣替身、不喂Bide，不写physical/special伤害桶。玩家HP写回后立即按原PlayerHandleSetMonData更新低血量音效，濒死停止警报不等到后续确认；1HP边界测试覆盖。血条使用现有native整数/Q8控制器，-1终端callback仍保持实际HP，下一步才写回。A/B只可完成打印，不能跳过固定等待或控制器。

濒死完成后才继续遍历，原作 `BattleTurnPassed` 在checkteamslost得出非零结果后停止剩余field/battler槽，因此终队KO跳到fainted-actions。双方均有剩余宝可梦时，另一方的后续槽在前一方的濒死确认后运行，不提前消费道具、扣血或改计时器。

验证：原作 `CalcNewBarValue` 与 `CalcBarFilledPixels` 原文host C，10组152 callback，包括maxHP7/47/48/180/714各满血和1HP。实际update240组合（双方×毒/烧×正常/替身/半无敌×两档文字速度×10血量），逐callback比较原始C current/shown/pixels，验证打印、64等待、动画条件、bar/data分离、party同步、被动伤害桶与faint屏障。额外验证终队毒KO停止对方残余，以及有替补时前一方替身濒死完整完成后，对方LEFTOVERS才从100加至111并进入中毒槽。新增无效果槽同一次调用完成的回归，旧HAZE测试保留能力检查并改查毒伤bar/data屏障；之前的剧毒取整1584 C组仍覆盖。

限度：侧计时器仍保留原有分组函数；其他slot已经逐项调度，但各slot自己的heal/chip/datahp多数仍是旧即时函数；不能宣称全部回合末控制器完成。Future Sight旧落点仍位于finish_turn前置代码中，其时序和bar/data/faint尚需迁移到原HandleWishPerishSongOnTurnEnd阶段。双打、全剧情/活动和其他平台验收仍未完成。原始C逻辑与局部bar证据不等于完整ARM动画逐帧对比。

最终全量、Linux/Web终态、私有存档实机与当前源码/二进制hash见 assets/recreation-live-status-residual/acceptance.json。无提交、合并或部署，原存档不改动。

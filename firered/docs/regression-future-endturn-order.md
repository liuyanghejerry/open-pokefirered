# 预知未来与破灭之愿的回合结束位置

原作 `BattleTurnPassed` 先运行 `DoFieldEndTurnEffects`、`DoBattlerEndTurnEffects` 和 `HandleFaintedMonActions`，再运行 `HandleWishPerishSongOnTurnEnd`。后者先结算延迟攻击，再处理灭亡之歌。此前 `finish_turn` 在这些回复、持续伤害和濒死处理之前扣除延迟攻击计数并造成伤害。

本次将原延迟攻击代码提取到 `ent_future_attack`，在单打实时表的第 49 槽恢复；前一槽完成持续伤害后的濒死处理。灭亡之歌和回合结束槽顺延。非实时 `plan_turn` 也在同一表位置执行延迟攻击。静默槽继续在同一次调用内完成，不新增空等待帧。

新增三个实际 `Battle::update` 测试：

- 双方目标、FUTURE_SIGHT / DOOM_DESIRE、八个随机种子，共 32 个扎根交互场景。目标初始 HP 为 1，最大 HP 为 160；扎根应先回复 10。延迟攻击命中时扣除 7–9 后剩余 2–4；未命中时保持 11。回复控制器活动期间，延迟计数仍为 1；回复完成后才出现延迟攻击提示。
- 双方仅剩一只、HP 为 1 且中毒。持续伤害先结束战斗，延迟攻击不出现，计数不再结算。
- 延迟攻击提示期间，双方灭亡之歌计数尚未变化；延迟攻击结束后才从内部 2 变为 1。

第一次专项测试把全部种子误当成必定命中，因原招式会未命中而失败。已按实际未命中提示分别核验 HP，保留失败日志。最终专项三项通过。完整回归、Linux 和 Web 结果以 `assets/recreation-future-endturn-order/acceptance.json` 和终端记录为准。

证据包括修改前源文件、增量 diff、原作源文件哈希与带行号范围的原文片段、专项日志及完整验证日志。本轮验证直接驱动实时战斗更新，没有修改任何游戏存档，也没有新增或声称完成原生截图验证。

仍需继续复刻延迟攻击脚本内部：提示固定等待、命中/随机伤害计算的发生帧、血条与实际 HP 写回、替身分支、moveend 以及双打两个延迟攻击槽。本次原文检查还确认 `HandleWishPerishSongOnTurnEnd` 设置 `HITMARKER_SKIP_DMG_TRACK`，而现有延迟攻击仍调用 `bide_feed`；原 `Cmd_datahpupdate` 会优先扣替身 HP，现有代码直接扣本体。两处均是下一步必须修正的已确认差异。灭亡之歌的顺序、计数与胜负流程也尚未完整对齐。完整剧情、活动及各平台验收仍未完成。

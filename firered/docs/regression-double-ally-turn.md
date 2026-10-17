# 双打完整回合中的队友倒下与目标改选

补足前一阶段直接将队友设为倒下再执行攻击的验证范围。本阶段不修改生产行为，增加一个完整回合回归。

由实际shared双打入场并等到选择菜单；队友当前1HP，仍存活。玩家通过真实A/D-pad选择SCRATCH及同侧队友，另一名玩家选择SPLASH。设置合法native RNG seed令敌方AI第一次目标选择落在该队友，依然保留回合启动随机抽取、AI选招与速度排序。敌人速度更快，实际SEISMIC_TOSS先命中并击倒队友，随后玩家已排队的SCRATCH改选对应敌人。

四场覆盖玩家左/右两名攻击者，以及敌方右侧有/无。右侧攻击者的正对敌人缺席时改选左侧。通过实际选择、完整resolve_turn、live_strike与回合收尾，不直接调用攻击函数或在选择后手动把队友设为倒下。

断言选择时队友1HP且目标身份为队友；敌方DataHp前仍1HP；随后SCRATCH准备时队友HP0且fainted；实际prepared目标为正确敌方槽；DataHp前敌方仍旧HP，写回后确实受伤；攻击者与另一存活敌人不误伤，SCRATCH/SEISMIC_TOSS各扣1PP；回合计数推进一次、pending_turn清空。

这是合成控制器场景：PORYGON、修改当前HP/maxHP与速度和受控RNG。不能当作合法存档通关、原作ROM、原生窗口画面或完整AI对齐证明。无截图或存档访问。原absent分支72组C差分证明仍见前阶段 `regression-double-absent-ally.md`。

证据目录 `assets/recreation-double-ally-turn/`，包含修改前源码、仅新增测试的差异、专项日志、全量/构建日志及acceptance.json。专项1 passed/0 failed。生产修复仍是前阶段的pick_target分支，不在本阶段重复计作新增实现。完整复刻继续。

最终2735 passed /0 failed /11 ignored，207.66s；Linux build与Web wasm check实际exit0。三项初末源码/fixture哈希一致，已再核对当前树。

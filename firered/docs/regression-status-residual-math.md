# 中毒、灼伤的原作文字与剧毒取整

原作 `battle_util.c` ENDTURN_BAD_POISON 先做 `maxHP / 16`，最低 1，再乘已递增、上限 15 的计数。此前 Rust 使用乘法后除法，非 16 倍数的最大 HP 会多扣血；最大 HP47 的第二次剧毒由5修为4。Rust计数表示下一次倍率，原作表示已完成次数，测试显式转换两者。

`Step::Residual` 使用原作两行文字：`{name} is hurt` / `by poison!` 或 `by its burn!`，去除调试伤害后缀。

验证使用 `assets/recreation-status-residual-math/build-original-oracle.py` 提取原作三个 case 的原文并通过 host C 执行，生成1584组 fixture，覆盖最大 HP1、2、3、7、15、16、17、47、48、180、714，原作计数0..15，以及HP0/1/max。Rust双方共3168次对照，验证伤害、计数饱和、HP、濒死标记，以及不扣替身、不积累Bide、不消耗RNG。额外测试双方的中毒/灼伤文字。

这项改动不证明回合末整体已复刻。当前 `finish_turn` 仍集中预计算残余伤害，提示前可能已写入HP；原作要求打印并等待、状态动画、healthbarupdate、datahpupdate、tryfaintmon、checkteamslost逐阶段执行。需要继续把整个回合末遍历迁移为实时、可恢复的控制器，避免仅推迟一次写回却保留其他后续提前结算。双打与全剧情平台验收仍未完成。

最终测试、构建及私有存档实机结果见同名 assets 目录的 acceptance.json。原存档不改动，无提交、合并或远端部署。

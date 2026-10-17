# 替身伤害与命中效果修复

单打此前把击破替身的余量扣到本体，并给部分本体受伤计数、接触特性及目标附加效果放行。双打对应分支会吸收整次命中。修复保留命中前的替身状态，避免替身被击破后再判断时误认为没有替身。

证据：
- before/：编译修复前代码，重放此前真实 Codex 的伤害特性／种族绑定方案。六项检查中四项单打失败，双打两项通过。一次15伤害打在1 HP替身上使本体1000降到986；粗糙皮肤还错误扣攻击者62 HP。
- after/：同一方案、同一六项实际回合检查在修复后全部通过。
- native-targeted.log：两个永久单打回归通过，替换原有几乎不检查实际伤害的测试。
- battle-regression.log：单打／双打全量战斗模块604通过，3项原有忽略。
- ability-regression/：原有真实 Codex 方案的七项伤害规则编译回归，独立检查倍率、HP门槛、固定伤害、免疫、保护及队友隔离。
- current-build/：当前本地试玩的标题、FPS、键盘与刷新位置恢复。

此处重放既有真实模型方案，没有声称本轮新调用模型。所有测试方案在隔离数据中保存／编译，不修改用户存档或源游戏内容。

原作依据：
- https://github.com/pret/pokefirered/blob/master/src/battle_script_commands.c ，Cmd_datahpupdate 的替身分支不进入本体扣血；SetMoveEffect 对替身阻止目标效果。
- https://github.com/pret/pokefirered/blob/master/src/battle_util.c ，ABILITYEFFECT_ON_DAMAGE 的接触特性和 COLOR_CHANGE 要求目标实际受伤。

这是单次命中路径修复，不宣称完整连击结算或全部原作／自制特性回调完成。现有单打 MultiHit 路径的抽样与近似仍需独立核对及修复。

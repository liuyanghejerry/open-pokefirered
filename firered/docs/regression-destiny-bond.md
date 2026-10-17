# 单打同命的提示、血条与 HP 写回

普通单打 live tryfaint 的旧实现，在同命提示前直接把攻击者 HP 设为0；文字也硬编码“The foe”。现在新增 DestinyBond step 与独立控制器，按 BattleScript_DestinyBondTakesLife 的原始命令顺序执行：双方带前缀名字的两行提示、等待打印及64 callback、绕过替身的攻击者血条、datahp 写回、攻击者 faint，随后返回目标 faint 和 move-end。printstring 对应原 STRINGID_PKMNTOOKFOE：“{B_DEF_NAME_WITH_PREFIX} took / {B_ATK_NAME_WITH_PREFIX} with it!”。

控制器保存攻击者开始的 HP；提示/等待/血条全程实际HP不变。血条复用已与原C核对的 HpBar；endpoint/-1 controller callback 后保留屏幕0值，再写回实际HP0，之后确认控制器并开始攻击者 faint。PASSIVE_DAMAGE 使 Counter/Mirror Coat 伤害桶保持原值，Bide 活动累计收到扣血量。替身HP不被本次扣血消耗，后续自身 faint 清理才消掉。怨念提示仍在同命前，目标濒死流程在攻击者濒死流程之后；固定等待和血条不能被按键跳过。自动结算期间不显示按A箭头。

专项实际update共64组合：两边攻击×maxHP7/47/48/180×攻击者替身开关×怨念开关×慢/快文字。逐callback比较原 C HP-bar fixture 的 current/shown/pixels/terminal，确认血条完成后才 datahp、Bide累计且物理/特殊桶不变、绕过替身、双 faint 顺序、经验在faint期间不提交且fainted recipient无奖、无额外RNG。旧3项tryfaint专项仍通过。source assembly原文与SHA在original-script.s/json，数值fixture继承113用例原C oracle；这不是原ARM完整battle/OAM绝对帧证明。

首轮新测试错误地等待必定独立出现的 ApplySingleTryFaint 节点；没有吸血/反伤提示的普通命中会从 PreFaint 同回调进入 tryfaint。测试改从真实 PreFaint 节点核对，HP/次序断言不弱化。中间显示审查又发现普通文字箭头仍启用，补上独立controller的自动等待排除；旧源码全量任务主动停止，记录和旧原生验证保存在 before-arrow，不作为最终验收。

当前修复覆盖经过 SinglePreparedDamage/ApplySingleTryFaint 的普通单打 live 结算。plan_turn 的纯逻辑模拟仍立即给最终 HP；多段、Explosion/特殊未使用此 barrier 的即时尾部还需迁移，不能据此宣称所有 move-effect 组合的同命已经逐脚本完成。FaintNamed/Spikes替补链、Substitute转回真身和特殊form控制器仍待做；合法游戏HP范围中的四类数值验证不等于所有越界调试HP的healthbarupdate限幅已覆盖。

最终全量2671 passed / 0 failed / 11 ignored，206.72s；监督 exit0、源码哈希终态一致，Linux构建3.44s与Web wasm32检查6.02s通过。原v57私有副本真实Route1：喷火龙用同命后被波波撞击击倒，第149观测回调进入名字提示，波波实际HP15保持到第398回调才0；波波faint完成后才喷火龙faint，退出保存喷火龙HP0无毒。已检查完整提示及HP0截图，无按A箭头。记录为本引擎观测回调，不声称原ARM绝对帧等价。原存档SHA256 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120 未变。最终二进制 c02d0e05ff856059486dab6fd4d02ea86f52e00bc11d51dd76e638309781b695，与当前构建字节匹配。

证据 assets/recreation-destiny-bond/acceptance.json、source.diff、focused-final2.log、test-job.json/test-terminal.json、native/result.json 及截图。完整复刻目标继续活动；本轮未提交/合并/部署，未修改原存档。

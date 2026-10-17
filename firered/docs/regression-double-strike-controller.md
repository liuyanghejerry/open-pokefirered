# 双打单目标攻击控制器回归

2026-10-12，证据位于 `assets/recreation-double-strike-controller/`。

## 原作依据

本地原作 `data/battle_scripts_1.s` 的 `BattleScript_EffectHit`（239–272）要求 accuracycheck → attackstring / ppreduce → critcalc / damagecalc / typecalc / adjustnormaldamage → attackanimation / waitanimation → effectivenesssound / hitanimation / waitstate → healthbarupdate → datahpupdate → critmessage / resultmessage / seteffectwithchance → moveend。这里不能同步算完再补一个动画。

`battle_interface.c:1850–2078` 的 HEALTH_BAR 分支调用 CalcNewBarValue(..., 6, 1)：maxHP ≥48 时每回调移动1HP；小于48时使用 Q24.8 与 maxHP×256/48 的步长；数值到达目标后下一回调返回 -1。CalcBarFilledPixels 读取原始 currValue，不把圆整后的显示HP当作像素数。

`battle_anim_mons.c:1908–1922` 的 GetBattlerSpriteSubpriority 返回原生四位置 30/40/20/50。Cmd_createsprite 必须按实际 attacker/target 的位置减去 subpriority offset；不能把所有粒子统一移动到攻击者的层级。

## 实现

将原 strike_once 拆成命中检查、伤害计算和应用已保存结果三个阶段。Standalone component 仍同步调用三段，原有算法回归保持；真实 Game shared Double 的单目标非连续命中伤害路径保存 MatchedDoubleStrike / PreparedDoubleStrike，依次运行 Text、Animation、AnimationController、Healthbar、DataHp、AfterHit。文字控制器完成后才滚暴击、伤害浮动与对应 Focus Band；动画使用同一个 EncounterRng，先于命中后状态/接触特性。

动画与血条期间保持真实HP和后续行动PP；血条显示值独立，用原 Q8/integer 算法及像素floor绘制；DataHp 才进入保存结果的应用函数，随后续执行本行动消息和 pending_turn。没有克隆战斗、回放行动或为了补动画预先算完后续行动。SFX/cry通过实际四个角色接入，调试增加当前控制器、目标和血条值。

同时修正 MoveAnim createsprite 的实际 attacker/target subpriority，包括单打自我目标；双打绘制直接使用真实粒子层级，移除按攻击者位置统一修正层级的做法。

## 验证

5 个新增 tests 覆盖：文字结束才进行 crit/spread；FLAIL 的两次随机特效先于 STATIC 接触roll；文字/动画/血条期间真实HP和伙伴PP不变；同侧目标的坐标与伤害；四个真实行动按0/1/2/3续执行且 residual只一次；HP bar整点/Q8/增长/非零像素floor；16个角色组合的粒子层级及单打自我目标。专项均通过。

首轮完整回归 2563通过/4失败/11忽略，四个 Game fixture 仍假定选择后立即KO，或只用 page()推进 session。现改为驱动实际控制器，并增加选择后尚未击倒断言，保留EXP、PP写回、win/money和Tower settlement原检查；专项通过。一次后续运行因发现粒子层级问题，明确终止已确认活跃的测试 executable 2096589，监督输出exit101，保留 final/invalidation.json，不作为验收。最终监督 2139586 exit0：2568通过/0失败/11忽略，206.45s（监督209.56s），9源码hash匹配。Linux build exit0 3.00s，Web wasm check exit0 4.33s，未改golden。

最终 native v57 私有副本只移除Twins defeated marker、设置lead FLAIL/满HP、partner GROWL及速度，正常Route14交互和菜单选择。观察 227 回调：真实敌方HP61在动画和 45 血条回调期间保持61，血条走向17，DataHp提交为17；伙伴PP保持40。每回调核对原LCG，唯一动画额外draw在观测frame29，1VBlank+2动画draw，714587862→241061347。frame40和半程血条PNG实际目视；半程血条灰去一段，而真实HP仍61。最终binary SHA256 a11b332882063a3bb15ca76316b9857f723a15c2927398aa69f8997cd24a5d00；原checkpoint SHA256 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，私有QA进程均已退出。招式为受控fixture，不声称自然合法获得。

## 未完成

此阶段接入真实单目标伤害控制器，不代表完整双打攻击脚本VM。多目标、连续命中和Explosion目前仍走同步路径；状态/强化类攻击尚需动画控制器。当前DataHp应用函数仍集中执行命中后效果，需要继续拆出 crit/result 的原waitmessage、seteffect、contact/items/moveend边界；effectivenesssound、hitanimation blink、Substitute控制器、完整monbg/BG效果、特殊固定伤害脚本独立命令时序及原CPU/帧缓冲逐帧对照也未验收。完整剧情/活动和全部Dotzuki平台复刻目标保留。未提交、未部署，未改用户原档。

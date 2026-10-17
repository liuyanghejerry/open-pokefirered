# 单打束缚的回合末伤害、动画选择与解除

按原ENDTURN_WRAP先减计数。仍有剩余次数才发起General_TurnTrap→原`{name} is hurt / by {MOVE}!`→固定64等待→自身native血条→datahp/party/低HP音效→确认→tryfaint。动画期间保留前一提示，提示/血条/终端均保持旧实际HP，替身跳过General动画但仍伤本体，不扣toy、不写Bide。计数降0只发原`{name} was freed / from {MOVE}!`并等待64，无动画、血条或伤害；不解除Mean Look、Ingrain等其他限制。0HP时原槽不减计数。原逻辑plan_turn仍eager，Step::Chip数据结构保留，解除提示改原两行。

原动画选择任务以前缺失并落到默认task，无法正确选Fire Spin/Whirlpool/Clamp/Sand Tomb。新增原自销毁任务写args0及立即结束：83→1、250→2、128→3、328→4，其余Bind/Wrap→0；真实调用传原move id，6种束缚均按对应脚本。同时移植ConstrictBinding回调：原Target坐标（忽略pic offset）、affine args2变体、等待arg7=FFFF时保持暂停、之后按args3重复压缩，affine结束才销毁。初轮默认回调提前消失/没有明显图形的证据存before-binding-port。没有新增素材或更改原施放时已正确的3..6内部计数。

原AnimTask函数host C全部65536 u16参数及destroy记录；实际VM验证无滞留task/默认时长。原WRAP case C864组（max1/7/47/48/180/714×HP0/1/max×counter0..7×6moves），双方1728检查伤害/解除脚本/减计数/动画参数/被动桶。原C bar10组90callback，240实际update（双方×6move×Sub×10血量）比较2160callback，动画先于原提示、等待64、bar/data/faint屏障，10组解除不伤/不动画/不清其他束缚及dead guard。另有原三回调1440行host C注入affineEnded标志对照暂停/重复/销毁/变体，并验证原暂停矩阵、1..3次压缩及frame18仍有可见绑定精灵。原绑定/持续次数等既有测试保留。

限度：实机仅WRAP/Bind分支，其他类型由原C选择器/实际VM与update覆盖，未宣称全ARM动画/音效逐帧一致。施放部分完整controller、其他持续伤害/berry、分组侧计时/Future Sight、双打与完整剧情活动平台仍待做。原存档不改动，无提交、合并或部署。

最终全量/Linux/Web、私有v57 DRATINI7合法WRAP的六阶段实机图/保存及hash见assets/recreation-wrap-residual/acceptance.json。

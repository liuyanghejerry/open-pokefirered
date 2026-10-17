# 单打出招前后替身与真身的控制器

原 PlayerDoMoveAnimation / OpponentDoMoveAnimation 共用四阶段：behindSubstitute 且 flag_x8 尚未设置时，设标记并启动 SubstituteToMon；等待特殊动画后 DoMoveAnim；主动画结束后若 behindSubstitute 且 multihit<2，启动 MonToSubstitute 并清flag；等待特殊动画并完成控制器。中间多段命中保留真身和标记，后续命中不用重复移出，最后一击才换回。

新增 SingleMoveController 包裹普通 start_move_anim，主动画在移出期间存于Box避免扩大栈对象；移出完成重新绑定body图像，再启动原主动画；主动画后换回玩偶，确认回调完成后才释放命中反馈、healthbar/datahp。general-table label动画保留独立规则，SUBSTITUTE创建时尚未behind的显示行为保留。所有动画仍在同一move_anim通道更新/发声/取drawn图片，特殊转换不增加RNG。控制器等待期间不显示按A箭头。

Step::MultiAttack 增加原剩余counter，由HitSeries.count-index生成，保留提前KO时尚未完成的次数；不从已生成/成功hit steps推算最后一击。原剩余counter>=2时，主动画后保持真身；下一动画跳过重复移出并按自己的counter决定换回。换人及faint清理会重置标记。

新标记与faint衔接时，不能根据当前显示图决定是否转换：多段中间命中已显示真身但behindSubstitute仍成立。faint初始化改用替身HP活动状态，即使当前picture为body，也运行原SubstituteToMon特殊动画，再沉降。双方此边界测试验证64 pause之后仍进入swap，swap完才SE_FAINT/slide，替身HP直到清理不提前变化且无额外RNG。

host C oracle提取两个DoMoveAnimation原函数，使用异步special/movie stubs产出32组合：双方×behind开关×原flag开关×remaining0..3。比较移出/主动画/换回请求及终态flag；不把stub时间当原ARM绝对帧。实际swap任务的原C逐callback依据沿用single_substitute_swap_original.csv。专项四项包括32组合、双方实际live Tackle在完整转换控制器前目标HP/命中不动且其后按bar/datahp提交、提前KO保留remaining=2及2→1只一出一回、已显示真身的faint边界。原三个替身专项仍通过。

原生验证脚本首轮持续按A跨越动作菜单并重复已存在替身，已停止并保存旧日志；修正为等待自动结算后再选SPLASH，不改游戏执行行为。faint边界源码变更前的全量任务也主动停止，before-faint-boundary中间记录不是最终验收。

最终全量2678 passed / 0 failed / 11 ignored，214.12s；监督exit0、记录源码hash终态一致。Linux构建3.26s及Web wasm32检查5.58s通过。最终原v57私有副本真实Route1，明确RIGHT选cursor1并验证Move_SPLASH：玩偶移出→完整真身执行SPLASH→玩偶从边缘返回→控制器确认→动作菜单，已查看四张最终截图。控制器phase0/1/2/3均实机记录，期间玩家HP132、替身HP42保持不变，随后敌方回合正常消耗替身HP，退出保存玩家HP132。原checkpoint SHA256 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120 未变；最终二进制93d901cf96c1d6c8403f6af2e3de701d2dc0fa68fb172b68f544bb7202634c22 与当前构建逐字节匹配。

另一轮驱动DOWN选二招被2×2菜单拒绝，停留于slot0，已停止并保存before-native-selection；新脚本检查cursor和实际Move_SPLASH，不把重选替身当正常出招证据。上一轮single-substitute原生记录也做选招勘误，替身生成/毒濒死转换证据仍成立，但第二行动不能声称SPLASH。

证据 assets/recreation-substitute-move-controller/acceptance.json、source.diff、original-controller.csv/oracle-source.json、focused-final.log、test-job.json/test-terminal.json、native/result.json及PNG。

剩余：替身创建的HP成本仍未拆成动画后的独立healthbar/datahp；双打普通招式控制器的整套转换与各特殊/general动画还要单独核对；多段damage/effect本身仍有旧预计算路径；FaintNamed/Spikes、特殊form及原ARM整场/OAM绝对帧比较未完成。完整剧情、活动及所有平台验收继续活动。本轮未提交/合并/部署，未修改原存档。

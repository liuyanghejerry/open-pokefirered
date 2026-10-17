# 单打附加效果提示与move-end之间的阻塞

上阶段已把正常单打伤害拆到真实datahpupdate，但ApplySinglePostHit仍一次执行附加状态及接触/濒死/经验尾部。新增ApplySingleMoveEnd marker：post-hit只做seteffectwithchance及riders，提示页被真实script runner播放后，才进入move-end。准备 payload继续保留before HP/sub标量，替身已打破也不能让本次接触/附加状态穿透。confusion/flinch的准备结果在secondary节点提交并清空，避免尾部重复。活跃live路径的Defrost/Rage检查移至move-end；旧离线plan_turn使用同一旧尾部，未声称离线路径等同真实UI。

64实际Battle.update用例（两边攻击×有无替身×16种子）验证：Poison Fang准备及HP提交时目标未中毒，actor HP仍300；secondary只消费一次chance draw，出现状态页时actor仍300，整页期间RNG不变；move-end才变282。原Gen3 ROUGH SKIN=maxHP/16，故扣18；原src/battle_util.c:1982-1995核对。替身1HP被打破后body HP不变，无中毒及接触伤害，仍执行原chance draw。Pursuit测试的辅助驱动改为先通过真实更新完成pending post，再执行后续switch命令，避免绕过新marker。

原Cmd_seteffectwithchance逐字C host执行6400组合：percent0/10/30/100、Serene Grace、CERTAIN、NO_EFFECT、has-effect及roll0..99。Rust selector的dispatch/certain/RNG调用次数全部匹配，C还检查effect byte与multihit effect清零。SetMoveEffect为记录调用的stub；不涵盖内部免疫/status脚本。来源和编译脚本在chance-oracle-provenance.json/build-chance-oracle.py。修复的metadata generator已支持空alias、真正goto终止、条件fallthrough、排除注释引用；Hit tuple=(true,false,false)，Absorb无通用chance，Recoil为certain。仅静态可达性，不能证明每个动态脚本分支。

最终全量 2662 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 223.88s；监督2427350/子2427351，exit0，记录源码hash终态一致。Linux构建及Web wasm32检查通过。初次64用例错误按ROUGH SKIN的1/8期望扣37，核对原作1/16后修正期望，未修改生产粗糙皮肤代码。概率枚举为4×2^4×100=6400。

实机Route1 Pidgey3 / Poison Fang，原v57私人副本lead改level5/attack1来避免KO，非正常属性校准；HP15→13，提交前无中毒，提交后才触发一次chance RNG。299次前置单帧只消耗VBlank一次，secondary那帧多一次draw，roll7<=原move表30，触发poison页，actor HP177保持。实际查看datahp-before-secondary.png和secondary-printed.png（HP下降先于PSN出现）。binary 5cd3072f642c9da6c175fbbbfb2771e6713a2dec5dbd81ebc14f04cdf27c3779，原checkpoint哈希不变。

限制：move-end尾部仍将接触状态、faint、recoil/drain和EXP等改变合并，Defrost提示之后的其它move-end阻塞也仍待拆分；特殊脚本/Bounce/多段/Explosion及原ARM绝对帧未完成。本阶段只验收上述secondary屏障，不将单打post-hit或完整复刻标记完成。

证据assets/recreation-single-post-hit/acceptance.json、barrier-source.diff、source.diff、test-job.json、test-terminal.json、native/result.json，新增fixtures/secondary_chance_original.csv。没有提交、合并、部署或原始存档修改。

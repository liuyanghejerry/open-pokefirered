# 双打后效HP控制器回归

2026-10-12，证据 `assets/recreation-double-post-hp/`。

原 `BattleScript_DoRecoil`、`AbsorbUpdateHp`、`RoughSkinActivates` 均 healthbarupdate→datahpupdate→print/wait64；`ItemHealHP_Ret` 则先General_HeldItemEffect→回复提示/wait64→healthbarupdate→datahpupdate。原Shell Bell提示来自 `sText_PkmnsItemRestoredHPALittle`。

新增typed PostHpPlan，在live userHP/RoughSkin/ShellBell实际HP改变前保存request，不先改数值再回滚。显示血条按已有原整数/Q8算法移动，真正HP、Bide/物理特殊记录和faint标记在PostHpData才提交。Recoil/Absorb/Ooze与RoughSkin在提交后显示提示；Bell先播放实际四位置绑定的持有物动画、原两行回复提示与64等待，再血条/提交。Bell record提交后归零、不消耗item、不重复提示。动画共享EncounterRng，后续行动保持暂停。Standalone仍走原即时API。

3新增tests覆盖Take Down/Double Edge/Absorb/Ooze/Dream Eater五条路径：血条期间HP/记录/partner PP不变，提交时记录一次，Dream Eater不吃Ooze，Recoil不更新Counter记录而Ooze更新特殊桶；Bell movie→65typed caption→bar→datahp与record reset/no duplicate；RoughSkin过量伤害完整记Bide但不改物理特殊桶，HP0不可被Bell复活。旧contact/ShellBell与RoughSkin测试更新为驱动真实bar/datahp。focused19通过0失败0.95s。

完整监督3890303 exit0：2581通过/0失败/11忽略，203.26s（监督217.60s），9源码hash一致；Linux build7.01s/Web wasm7.03s exit0，golden未改。

Native v57私有受控Scratch/Growl/速度、受伤lead持Bell，经原Route12情侣NPC/菜单，真实Nidoran Poison Point。1187callbacks包含239held-item movie观测，item caption65typed callback、heal bar8回调，真实HP150一直保持到PostHpData，再157；partner PP40保持。每回调LCG核对，caption/bar仅VB；动画随其真实Random入口消耗共享流。Held item frame60、完整回复提示(未heal)、提交后PNG实际查看。binary SHA256 db878f3a8d840c895e66c30c70c2dc2f0a0c333ba3b250d92f343ddb18a9e894，源checkpoint SHA256 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，native副本进程关闭。Fixture非自然获得声明。

仍缺濒死动画/经验在tryfaintmon中的原控制器（当前登记仍在tail之后）、主技能/药品/回合残余回复HP控制器、免疫/部分旧tail顺序、多目标/多段/Explosion、NoAnimations开关、完整monbg与原CPU/帧缓冲phase差分。完整剧情/活动/所有Dotzuki平台目标继续，未提交/部署或改原档。

# 蜕皮治愈、剧毒计数与状态图标

原作 `ABILITY_SHED_SKIN` 在掷骰成功时清空整个 status1（包括剧毒计数），无条件清除 NIGHTMARE，发出 SetMonData 立即同步队伍状态。原代码只清主状态，剧毒计数残留又被 ent_poison_burn 当作独立中毒条件，造成已治愈仍扣血。现在同时清状态、剧毒计数、噩梦与玩家party，并同步当前双方Mon状态；残余伤害只在实际Poison状态下使用剧毒计数，其他状态即便带残余计数也不会被当成剧毒，Burn仍按普通灼伤计算。

实际回合末的蜕皮控制器按原脚本打印 `{name}'s SHED SKIN / cured its {condition} problem!`，condition为原poison/burn/sleep/paralysis/ice。逻辑状态与队伍已经治愈，旧健康框图标仍保持到文字打完并固定等待64 callback之后；updatestatusicon完成后才确认并进入下一槽。A/B只完成打印，不跳过等待，不显示按A箭头。没有多余出招或状态动画。

原作能力case原文host C oracle672组，7种主状态（含None/普通毒/剧毒）×16计数×噩梦有无×三种随机余数。计数按Rust的表示显式转换：普通毒无剧毒计数，剧毒字段表示下一次倍率，并非原生status1位字逐位存储。双方共1344对照：主状态、计数、噩梦、混乱保留、队伍状态、RNG次数、是否发动与同回合毒伤抑制。实际update20组合验证双方五主状态、两档速度、固定等待、图标延迟与同回合无剧毒伤害；另有150组非毒状态/残留计数检查。既有单/双蜕皮随机测试继续保留，原单打文案断言迁移至原字符串。

该阶段不证明全部回合末或双打控制器完成。回复/其他持续伤害的内部bar/data阶段、分组侧计时器、Future Sight原时序、双打状态控制器与完整剧情/活动/平台验收仍待做。原C逻辑oracle不等于ARM图标和音效逐帧验证。

最终全量及Linux/Web终态、私有存档四阶段截图、当前源码/二进制hash见assets/recreation-shed-skin/acceptance.json。原存档不改动，无提交、合并或部署。

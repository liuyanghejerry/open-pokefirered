# Skill Swap 交换光球

2026-10-12，证据 assets/recreation-skill-swap-orbs/。原 battle_anim_psychic.c:304–354/801–888 为task创建的私有sSkillSwapOrbSpriteTemplate，原素材提取只遍历script createsprite，故此前缺模板和BLUEGREEN_ORB素材。

新增extract_skill_swap_orbs.py从原16×16 indexed PNG/内嵌原palette、private template和4组affine表提取，已有元数据记录/二进制前缀逐项不变，仅追加256 indexed像素。原PNG SHA256 4d1e305bfafb6e8ddd0a67ec1d300b7951cfed90d6331cdc2cecab6ccf3c1111；--check确认全部4affine、调色盘/256像素与原源一致。首次提取尝试相邻.pal路径，但该资源原调色盘来自PNG，没有.pal，改用原PNG palette后成功；首次异常在写资产前，未留下半写入。完整重生成通用动画素材后须再运行此脚本以保留task私有模板。

AnimTask_SkillSwap初始化counter6，首step发球，之后每7callback发球，12次在1/8/15/22/29/36/43/50/57/64/71/78；最后再18callback等待，到96销毁任务。ANIM_TARGET左上→使用者左上振幅−10；使用者右下→目标右下振幅+10；原种类front/back尺寸和picture offset/elevation/cap104计算边界，不用固定64px假边缘。InitAnimArcTranslation速度16，不在task创建时调用精灵callback；下一精灵callback推进16次，第17次直接DestroySprite。原CreateSprite子精灵不加visual count，task自己等待；subpriority0/OAM priority2。四affine依次循环，缩放从256或240/208/176开始，逐帧增减8。新增SkillSwap/SkillSwapOrb状态机，使用原linear/arc算术而不提前chained step，单打/双打共用真实模板和affine。无Random。debug动画输出实时age/位置/affine以供实机计数。

新test32个attacker/target/role组合，包括同侧/自身目标，选择Porygon/Charizard/Oddish/Snorlax不同边界；核对12次生成、96任务回调、age0无提前位移、16步u16方向/累加/正负正弦、17次销毁、四affine逐帧scale、priority和非counted、原模板真实加载、不耗Random及无fallback。focused1通过0失败0.02s。

完整监督2995848/子2995849 exit0：2610通过/0失败/11忽略195.81s（监督含编译205.05s）；九Rust源码加两资产和提取脚本共12hash一致。Linux build20.57s/Web wasm check27.97s完成。

Native私有v57正常Route14 Twins菜单选择己方partner，受控burned Alakazam/SYNCHRONIZE向Seaking/WATER_VEIL用SkillSwap。788callbacks/191movie；真实动画记录112个有orb的frame，两方向各12个birth，target方向帧41/48/55…118，actor方向59/66/73…136，间隔均7，affine变体0/1/2/3循环，age≤16。两方向首生成差18是当前script解释器/执行调度的观测值，未声称已对齐ROM绝对frame。9个movie PNG及success/cure/icon3PNG实际查看，见光球路径/缩放/恢复；能力取得后两个caption各65typed等待、旧BRN到cure结束才清除、HP177/47/partnerPP40保持。原checkpoint hash9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，binary8ce22034c2ae185552d49035426f38b451aac5ff855cd14bacae6124a71954ee，独立native进程退出。受控队伍/能力/速度并非自然获取或完整原作CPU/framebuffer证明。

另外核对先前两阶段截图中Alakazam/Seaking背面图，实际就是正确原种类图片；battle_backs记录的两种类可见像素/透明mask与原PNG完全一致。此前文档中“沿用旧图像元数据”没有证据，已更正并保留party-art-check.json实际验证。初逐字节比较失败来自透明项RGB无需可见颜色一致，按可见像素+alpha核对后零差异；不改变资产或生产代码。

仍待：RolePlaySilhouette、同盘全局fade覆盖优先级、task priority/精灵槽不足/逐帧OAM先后、完整原CPU/framebuffer比较及其他状态/多目标/残余/完整剧情活动/全平台。完整复刻goal继续，无提交、发布或原档修改。

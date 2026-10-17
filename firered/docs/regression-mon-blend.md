# 宝可梦渐入渐出调色任务

2026-10-12，证据 assets/recreation-mon-blend/。本轮修复 AnimTask_BlendMonInAndOut，Skill Swap 原脚本对目标和使用者分别 RGB_WHITE/12/3/1。

原 battle_anim_mons.c:1603–1660：初始化不写调色，不执行step；++counter >= delay时系数递增，达到target后递减，降到0减重复次数并销毁；delay0和1均每callback一步，delay3每3次一步。BlendPalette从unfaded原颜色计算，OBJ调色盘第1..15项，透明项0不改，系数0恢复原色；无Random。旧port只Fixed时长且误用delay+1、额外+1，12/3/1计97callbacks，原step为72。

新增BlendMon状态机、每角色palette写入和下一frame传输快照；角色绘制应用RGB555混色，单打与双打共用，健康框和其他角色不染色。单打不存在的partner在init直接结束。两个新tests覆盖4attacker×4scriptroles×5delays（80组合），2cycles每种48×max(delay,1)实际callbacks；从0到12到0、重复、延迟前不写palette、旧值下一frame显示、未选角色无写入、无RNG、不存在partner即退。首次focused失败因为新测试将delay尚未达到时预期为Some(0)，原init未写palette应为None，修正此期望后2通过0失败0.01s；生产逻辑未为此更改。

尚未验收完整动画：SkillSwap orb、RolePlaySilhouette仍缺；活跃全局fade同时覆盖同一OBJ palette的写入先后与fade最终保留色尚未做ROM oracle；任务优先级冲突、多任务同盘覆盖、精确CPU/framebuffer对照仍待检查。实际QA只验证独立SkillSwap调色显示/恢复及其后原status controller，受控队伍种类的背面图已于后续SkillSwap阶段对照原PNG核实（party-art-check.json）。完整剧情/活动/平台目标不变，无提交/发布/原档修改。

完整监督2811863/子2811902 exit0：2609通过/0失败/11忽略204.92s，九源码hash一致。Linux build15.53s/Web wasm check20.51s完成。

Native私有v57 Route14 Twins SkillSwap正常菜单目标己方partner，764callback观测/167movie（旧192，减少25与97→72差一致）；success/cure均65typed等待通过。8个movie PNG及最终图标PNG目视看到双方错时染白并恢复，framebuffer局部比较确认双方图片有颜色变化、敌方区域零变化，最后与初始图像区域完全一致；两块己方取样区域边界可能包含邻接图片，不是独立sprite像素oracle。原checkpoint hash9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，binary 5fdf58bf209d5f2ed5595d6e290bf4828beca9f1a6e36ad7bb3498db0abe7493，实机独立进程已结束。受控party/stat fixture非自然获取或完整原作CPU/framebuffer证据。

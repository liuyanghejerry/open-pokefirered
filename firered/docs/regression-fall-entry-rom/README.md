# 原落洞入口、天气门和结束条件对照

2026-10-11。证据 `assets/recreation-fall-entry-rom/acceptance.json`。入口固定CSV SHA256 `eea969a4de619b4f69950f7c5b1916ae4fa174af8d6c85d2f533013158e6da87`；结束固定CSV SHA256 `45108040bf5b2a32b38158d0f9c710b82c7dea3cf6a8fbb2954fa93f036af3b1`。

原BPRE回调：FallWarpEffect_1 0x080844bc、_2 0x08084564、_7 0x08084708；callback dispatcher 0x08084484，原camera lookup 0x0805fa60。沿用原Pallet snapshot，每例reload后修改RAM，不写原ROM。私有ROM副本最终复采与两份fixture逐字节一致；独立Python按原源码/Thumb与原RAM bitmap审计。

入口8240行：4方向×4模式×表0/63×全部256 OAM byte，共8192；另4方向×3single/held movement guard×4mode，共48。逐完整32byte task数据、invisible/fixed/held/frozen/无关rawflags、OAM priority不相关位、packed mode与cached table、held face action、Sprite.data2、Avatar.preventStep、camera state核对。原入口捕获MODE不是TABLE；只有无single/held override时接受held face、unfreeze并清held-finished；OAM仅改priority两bit为1，mode仅高两bit改2，camera进入state2，return TRUE。也验证了已有held movement不会被这次请求覆盖；未采QuestLog playback覆盖分支。

天气门1024行：全部256palette state×task phase index -32768/1/32767/0（后两边界是synthetic，不是自然dispatcher输入）。仅palette state1保持phase，其他state使signed16 phase+1；全部返回FALSE，确认天气开放那一帧不会直接执行下降。未证明整个天气任务、所有天气渲染或自然调度。

结束32行：Pallet(3,0)/B3F(1,86)/B4F(1,87)/B2F(1,85)×原grid land/water×on-foot/already-surfing×var0/9。grid仍是原Pallet，native coordinates7,7为land行为0，14,24为water行为21；只改SaveBlock1位置group/map与玩家coords，不能叫自然到达双子岛。Native函数真正调用MetatileBehavior_IsSurfableInSeafoamIslands、原surf transition、原camera reset/pan安装、VarSet及FindTask/DestroyTask；task15独立head/tail，已有其他自然task不经dispatcher。逐ret、var、Avatarflags/transition/preventStep、field effect id、控制锁、camera state1、panX0/Y32/callback0x0805ae75、help22及任务active清0、全部taskwords保持核对。冷surf新blob选择captured Sprite.inUse bitmap的最高free slot；warm用synthetic sentinel effect-id0x55，原guard保留它，未证明已有真实blob的自然调度。

原结束样本与 `src/quest_log_player.c` QL_GfxTransition_StartSurf 共同揭示当前复刻warm请求重建blob/重启动画的差异，生产 `force_surf_avatar` 增加已冲浪guard。专项测试既检查helper立即保留counter37/动画，再经真正special dispatcher的4帧harness确认counter继续到41，不能错误要求四帧后仍37。首次旧生产body实际重建后counter3，作为诊断保留。全量检查和Linux结果见acceptance，不把早期failed或中间source通过当final。

复采命令：`python3 firered/tools/compare/verify_fall_entry_rom.py --rom assets/recreation-oracle-resumed/rom.gba --state assets/recreation-oracle-resumed/states/pallet_outdoor.ss1 --output <new-directory>`，工具使用ROM私有副本；需要mGBA路径默认 `/tmp/pokefirered-rom-tools/unpack/usr`。探针日志保留mGBA受控RAM/CPU运行产生的硬件/DMA诊断，本批不证明VRAM/DMA或自然视频输出一致。

与 [既有下降/晃屏CPU](../regression-fall-phase-rom/README.md) 合起来提供全部七callback的受控局部状态证据；不是完整自然field scheduler验证。已有 [游戏任务接入](../regression-fall-task/README.md) 的普通hole/warphole scope不变。完整主支线活动、QuestLog playback/原save菜单、共享Sprite/OAM/VRAM/camera自然scheduler及全平台仍待，native_scheduler_equivalent=false。


最终2421app/0fail/11ignore（340.59s）与Web16.10s通过；data495沿用。700frame实际Seafoam与10PNG通过。另发现自然Route3 driver卡在原Disable拒绝：修成先确认再选合法有PP招式，prepared原Robin实际战斗观察拒绝->EMBER->胜利、90frame回场/菜单、2PNG通过。此fixture仅私有HP=max，不宣称自然m08已过。初回场PNG尚在fade，被最终清楚PNG替代。自然42795仍续跑。

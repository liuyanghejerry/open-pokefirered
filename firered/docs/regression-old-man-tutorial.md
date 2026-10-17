# 原作老人捕捉教学与三项回归修复

StartOldManTutorialBattle 原先仅设置标志并启动普通野战。现在独立 old-man 控制器自动播放：64帧后选择 BAG，再64帧开包；教学背包只含 POTION/POKé BALL，按原 Task_Bag_OldManTutorial 的102/204/306/408活跃回调检查点，ITEMS→KEY ITEMS→POKé BALLS→USE→关闭，并恢复玩家背包。投球前打印原 STRINGID_OLDMANUSEDITEM。必定三次摇动成功，不进行捕捉/AI/攻击随机判定；Gotcha打印后等待127回调，返回 B_OUTCOME_CAUGHT=7。不送出玩家宝可梦，不给玩家独角虫，不开图鉴/命名，不增加捕获统计，不写回玩家队伍。

教学特殊调用预先按原 CreateMaleMon 建立雄性 WEEDLE5，每次先Random32 OT、后Random32 PID，非雄性重试；之后两次packed IV draws。64种子对原C CreateMaleMon/GetGenderFromSpeciesAndPersonality及随机宏host执行吻合（CreateMon为记录参数并取IV的stub，不声称完整原Pokemon结构/ARM执行）。教学强制Slice过场，seen标记按原battle_main排除教学类型。

导出原old_man_back_pic.png的4帧，65536 RGBA字节全匹配原indexed PNG透明像素。原老人throw pose按24/9/24/9回调选择；菜单提示为原“What will the / old man do?”。捕捉成功后独角虫保持隐藏，落地精灵球保留在成功页，视觉状态与玩家捕获交付状态分开。原ARM绝对帧、pocket/window渐变回调、完整投球运动及音频同步仍待专项校准，不能以活跃任务计数替代绝对帧证明。

此前 battle_exp_lands_at_the_faint 的固定400帧窗口未覆盖新增crit/result/post-hit演出；改为等待真实EXP页（8000帧失败上限），保留“提示时经验未提交，bar落地才提交”断言。没有通过强化玩家或缩短演出来掩盖教学缺口。

新增3项测试（action/bag回调与干扰输入、无按键成功/非交付/队伍背包不变、64种子生成对照），原教学场景测试增加队伍/背包/图鉴不变及outcome7断言。最终全量 2660 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 245.14s，监督2187359/子2187360，exit0，源码hash一致；Linux/Web日志通过。前两轮2660/0/11结果及因继续修正成功页而取消的中间运行均保留，最终验收以当前test-job/terminal为准。

原v57私人存档，真实ViridianCity剧情入口，无按键的教学选包/投球完成并发放TEACHY TV；队伍及图鉴不变，背包只新增奖励，原checkpoint SHA256不变。最终binary 1f657e33b4036dc8c69d90750a31259d77864887a7da4c7a5b5b018c69b9724f；392组4帧battle-only检查仅有每帧VBlank RNG，无其它随机调用。实际查看菜单、选球USE及完整Gotcha成功页。前两次driver接口/消息格式错误保留日志，不当作游戏验收结果。

证据 assets/recreation-old-man-tutorial/acceptance.json、source.diff、native/result.json、native-rng-check.json、old-man-art-check.json、male-oracle-provenance.json。没有提交、合并、部署或原始存档修改。解决Dotzuki接入阶段的3项回归失败；single-post-hit仍需继续，全部剧情/活动/平台及整个复刻目标尚未完成。

验证日志补注：中间取消cargo后旧test子进程曾继续写入复用日志，产生一条非当前终态的264.20s结果。最终按监督2187359的exit0、最后245.14s结果和源码hash一致验收；live-test-executable.json保留当前测试进程证据。

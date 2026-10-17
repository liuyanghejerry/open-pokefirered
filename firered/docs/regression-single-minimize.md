# 单打 Minimize 标记、自用能力目标与 Stomp 倍率

2026-10-13，证据 `assets/recreation-single-minimize/`。上一阶段的变小动画已通过原 C callback oracle 和双打截图核对；本阶段补齐单打机制与单打实际画面。

新增 player/enemy Minimized volatile 与当前动作 HITMARKER_OBEYS 上下文。正常动作重置服从上下文，实际 RandomMove 不服从分支置 false，called/rebound 继承；Minimize 在能力变化前、即使闪避已满仍设置服从者标记。实际不服从选出 Minimize 仍提升闪避但不设置标记，下一正常动作恢复服从。Haze 清能力而保留标记；换人及接棒不保留，tryfaint/濒死处理清除。原 Cmd_setminimize、Stomp script、damagecalc 和 BatonPass status3 mask 的摘录/hash 延用上一机制阶段证据。

检查同时发现通用 StatStage 分支把自用正向能力提升写给对手，并进行不应存在的 accuracycheck。本阶段按 MoveData.target_user 选择自己并跳过自用 stat accuracy draw；对手向降低继续使用旧命中判定。九个自用/降能力招式（SwordsDance、DefenseCurl、DoubleTeam、Agility、Amnesia、Harden、Growth、Meditate、Screech）回归覆盖实际目标和数值。其它单打属性控制器的提示格式、上限停顿和 GeneralStat 动画尚未因此验收为原作控制流。

Stomp 仅以 EFFECT_FLINCH_MINIMIZE_HIT 和目标标记判定倍率，在 crit 后/随机伤害修正前乘2，不采用后世必中或 BodySlam 加成。两侧×Stomp/BodySlam×32seeds=128组伤害/RNG对照，原 base/crit免疫/16种 damage_spread 复算匹配；正常与marked的RNG state/calls相同。另覆盖实际accuracy miss、Protect和Substitute仍拦截/承受原路径，标记不绕过这些门。

新增四项专项3.04s通过；初次测试 fixture 误调用 Battle.clone 导致编译失败，修正为独立同种子 battle，失败日志保留。最终完整回归和源码hash见 acceptance。新调试状态输出 flags/evasion/obeyed/实际matrix与clones，第一次完整2648通过/1失败/11忽略220.97s，唯一失败为golden schema新增字段。正常基线生成后独立比较：smoke79条无新字段，sight138条仅3条battle记录新增默认Minimize状态，全部其余state相同。已有framebuffer fingerprints不属于该golden test门，生成器暴露先前图形阶段漂移，本阶段保留原fb值，仅更新state字段；完整生成结果和检查记录另存。

Linux debug-server build14.72s、Web wasm check17.42s通过。原v57存档只复制到私有文件，把第一招设为Minimize；Route1草丛真实野生遭遇，经FIGHT菜单选招。实机调试状态确认player标记true/enemy false、闪避1/0、player PP9、画面HP177；内部plan_turn已预先算出下一次敌方Tackle后的HP174，说明单打整回合提前计算的提交时机尚未修正；12个动画采样帧包括三残影、清残影、第三轮最小停留和恢复。原checkpoint SHA2569561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变。

从原Charizard PNG/back coordinates独立复算本体directQ8/脚底偏移/残影matrix与Y位置/OBJ优先级/BG混色：12帧×26880field pixels零差异，范围为本次正常单打实际图形。原PNG的gbagfx颜色在单打obj_mix经过RGB555展开，本体颜色复算亦包含该阶段；初次checker未包含这一点的失败记录保留。151次实际动画单帧推进验证LCG及calls，只有一次VBlank draw/无额外动画Random。验证驱动的地图键名、单帧方向输入和遭遇transition打断几次失败均保留，修正驱动后实际战斗已通过，未改游戏来迎合脚本。

首先需消除单打整回合预计算，按原controller逐步提交HP/能力/volatile；还需原CPU所有不服从/called/rebound组合、原完整伤害流水线跨天气/屏障/临界边界、单打完整属性动画/提示/上限控制器、所有招式/剧情/活动及目标平台。上一动画阶段资源耗尽、sprite-ID别名、ARM/OAM/GBA硬件RGB555精度限制仍成立。完整复刻目标未完成。没有提交、合并、部署或改写原存档。


最终完整监督3122138/子3122140 exit0：2649通过/0失败/11忽略218.13s（监督224.11s），记录的所有源码/素材hash与当前一致。native binary d2b18ea716abc696f7f7dfb66c9264111a3dc9afb8656002fc44c289b268c154，最终driver 3261242结束；12截图像素检查及151动画单步RNG检查通过，实际查看三残影和完整EVASION提示。source.diff/acceptance、4专项与完整/build日志、原源码摘录/hash、golden唯一schema差异检查、失败驱动协议和最终截图协议均保留。

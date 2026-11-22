# 零售火红招式动画时长采样

2026-09-13 的 mGBA 采样记录战斗中 `gAnimScriptActive` 从开启到关闭的帧差。BPRE v1.0 中该字节位于 `0x02037EE1`，其后为 `gAnimVisualTaskCount`。仅在同时观察到起止时计算时长。记录中的 `none` 表示采样窗口内未见对应边沿。[寄存器观察](anim_window_poll.txt) · [邻近字节](anim_hood.txt)

例如，POUND 的起止为 104 和 134，共 30 帧。EMBER 为 106 到 175，共 69 帧。14 招与常用 50 招各自保留原始记录，可用于验证后续版本。长招式需采到实际结束。[14 招记录](anim_len_14moves.txt) · [常用招式记录](anim_len_top50.txt)

同目录的 EMBER、FIRE PUNCH 和 POUND 图片是当时解释器与零售版的定点对照。当前规则、图层、音效和时序的验收入口见[战斗模块](../../../battle-modules.md)和[回归待办](../../../RECREATION_TEST_TODO.md)。

11 月 22 日将上述两份采样按招式名去重后，共 62 个名字。59 项记录到起止边沿，其中 13 项的时长等于当前解释器在默认上下文导出的数值。其余 46 项需确认当时实际发动的招式、蓄力或释放回合、目标和比较边沿。THUNDERBOLT、NATURE POWER、ERUPTION 缺少结束边沿，须重新采样。地震、飞踢、草笛和吐丝另有可定位到具体起止帧的[对照表](../../../regression-m876/notes.md)。

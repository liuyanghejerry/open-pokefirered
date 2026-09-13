# v5r/v6 收敛指标作废（M366 勘误）

convergence_v5r/v6 的 rom_net 来自 120 张 ×2 帧窗口的像素差分
（capture_rest.lua）：280 招的 rom_net 全部挤在 89~117，动画长于窗口的
招式在尾部饱和（PSYCHO_BOOST 被记为 39 帧）。v5r 的"收敛 58%"是每招
delay 乘 0.3~3.0 拟合该测量垃圾常数的结果（over-fitting），校准表已于
M366 删除。

真机对照的替代方法（游戏自身状态量测，非像素差分）与 14 招 + top50
实测见 docs/audits/2026-09-13/move-anim-semantics/。

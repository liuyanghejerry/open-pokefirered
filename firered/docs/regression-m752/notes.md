# M752 — 博物馆的琥珀学者交回原作脚本

M750 那张表里的一条：PewterCity_Museum_1F_EventScript_OldAmberScientist
（scripts.inc:142-157）整条 runnable —— 问话、checkitemspace 与它自己的没地方分支、
setflag FLAG_GOT_OLD_AMBER、removeobject 展示、giveitem_msg（KEY ITEM 号角）。

改法两处：交互分支先让执行器接手（手写版兜底）；set_flag 里的第二处同步 ——
FLAG_GOT_OLD_AMBER 一置位，端口的 got_old_amber 故事旗标跟着真（和 M751 的
FLAG_SYS_B_DASH 同一形状）。

测试：museum_guide_and_the_old_amber 的琥珀那半改成把场景驱动完。
电池 app 1204 / data 305 / content 24/24 / playthrough 11/11。

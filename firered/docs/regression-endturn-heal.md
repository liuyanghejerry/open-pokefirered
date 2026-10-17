# 扎根、雨盘、剩饭的回合末回复控制器

按原脚本接入三种回复：扎根 General_IngrainHeal 与剩饭 General_HeldItemEffect 先动画、后原名字提示；雨盘只提示，无额外动画。General动画沿用原替身跳过规则，仍对本体回复。动画期保留上一条已打印的提示，直到原printstring阶段才替换，不提前隐藏对话框。

动画及确认→打印→固定64 callback等待→自身native血条→实际HP/玩家party写回→确认→下一槽。前三阶段、血条中段和-1终端callback均保持旧实际HP，写回后立即更新低血量音效。回复不扣替身、不写Bide/physical/special伤害桶，剩饭不消耗。满HP/濒死不发起回复，雨盘受有效天气和AIR_LOCK/CLOUD_NINE抑制。原逻辑plan_turn的eager API保留，文字改为原名字/能力/道具的两行文案。

原C CalcNewBarValue/CalcBarFilledPixels原文host oracle10组90 callback，覆盖maxHP7/47/48/180/714各1HP及max-1封顶回复。实际update240组合（双方×3kind×替身有无×两档文字速度×10血量），逐callback比较2160次C current/shown/pixels，并验证动画有无、旧页保留、64等待、HP/party/data屏障、低HP音效、伤害桶、替身和道具保留。独立遍历测试验证同侧100→扎根111→雨盘122→剩饭133→中毒，后续计时器不提前更新；另验证满血、濒死及天气抑制。

保留边界：其他berry/Wish/heal/chip内部控制器、分组侧计时器、Future Sight原时序及双打/完整剧情活动平台验收仍待做。数值C回调与原脚本顺序证据，不等于全ARM动画/音效逐帧对比。

最终全量与Linux/Web终态、私有v57蔓藤怪合法特性/INGRAIN/LEFTOVERS两个连续回复与VINE_WHIP结束扎根战斗（原规则禁止RUN）的实机截图与保存、源码和二进制hash见assets/recreation-endturn-heal/acceptance.json。原存档不改动，无提交、合并或部署。

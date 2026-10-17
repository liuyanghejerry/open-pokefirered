# 双打 HP 数字模式的 Linux 原生存档验收

使用当前 `firered-app` Linux debug-server 二进制，在私有 v57 存档副本上进入 Route12 的 GIA & JES 实际双打。保留 CHARIZARD63 / ODDISH18 原统计，配置合法等级招式 GROWL、SWEET_SCENT、ABSORB（20 PP）及 HM STRENGTH。原始存档不修改。

证据目录：`assets/recreation-double-hp-native/`；扣血运行 `native-qa.py`、回复运行 `native-heal-qa.py`，各自协议、结果与 framebuffer PNG 留存。截图来自实际 Linux 游戏进程的 framebuffer；不代表原作 ROM 或宿主窗口/GPU截图。

扣血场景：START 从条切换为数字，两次敌方攻击使喷火龙 177→174→171。滚动和 DataHp 前终端数字已变化，而模型仍保留旧值；之后模型写回。再次 START 恢复条。实际训练家战斗获胜，返回地图并保存私有副本。

回复场景另设走路草当前 HP 为40/47，保持原统计；通过实际菜单选择 ABSORB 与存活敌人，检查 PostHpBar / PostHpData / PostHpReturn。

失败历史保留：早期 PP25 预设不作为验收；两次回复脚本漏处理独立 `target` 阶段，导致误选 SWEET_SCENT，亦不作为成功证据。修复的是验收输入驱动，未改生产游戏逻辑。此前猜测对方目标死亡后的自动换目标存在缺陷，当前证据不支持该结论。

本轮生产源码未改变。已有同一源码的完整回归2732 passed /0 failed /11 ignored与Linux、Web检查可复用，当前运行逐项核对源码哈希。这里只增加原生实战验证；完整剧情、活动、其他战斗路径和各平台的完整复刻仍未完成。

最终回复验收通过：ABSORB实伤4，走路草40→42，中途数字41、终端42；PostHpData模型仍40，PostHpReturn模型42。战斗胜利返回overworld并保存，原存档SHA保持不变。运行实际exit0，PNG已目视核验；所有PostHpBar/PostHpData记录确认模型仍为start。最终结果与哈希见acceptance.json。

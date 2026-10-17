# 新游戏双子岛水流标记修正与连续验收起点

2026-10-11。从新游戏运行 m01–m05 时，发现尚未进入双子岛的存档已经含有 `seafoam_b3f_current_stopped` 和 `seafoam_b4f_current_stopped`。旧结果保留在 `assets/recreation-fresh-main-20261011/opening` 与 `checkpoints`，不能作为修复后新游戏连续验收的起点。

## 原版规则与修正

原版 `SeafoamIslands_B3F/B4F_OnTransition` 只检查自己的落石对，满足条件才设置 `FLAG_STOPPED_SEAFOAM_B3F/B4F_CURRENT`，并切换对应平静水面布局。`Route20_OnTransition` 在该原标记未设置时重置落石链。开局原标记均未设置；下层落石隐藏状态由首次 Route20 入场初始化。

删除每次地图加载、每次石头落洞时无条件检查两个楼层的 `refresh_seafoam_currents`。判定交给已有的原版编译脚本。Route20 的推石位置缓存清理读取同一个原标记；保留旧名称作为该原标记的兼容镜像，原 `setflag`/`clearflag` 同步镜像，旧存档已有镜像可由原脚本读取。未自动清除历史存档的停止标记，因为无法仅从标记区分真实解谜与旧缺陷写入。全新连续验收使用新的 `checkpoints-fixed`。

新增回归覆盖：开局、无关切图、首次 Route20 初始化、未完成的楼层、落石到齐后进入其他楼层仍不判定、进入对应楼层判定、另一楼层仍未完成、完成后 Route20 保留落石对、清除原标记同时清除镜像。

## 验收范围

当前实际流程为新游戏 m01–m05：开场和命名、自然领取小火龙及研究所对手战、1号道路到常磐市、商店领取包裹、返回大木领取图鉴和五个精灵球。调试 `newgame` 命令启动开场，后续采用实际按键；阶段存档由调试 save API 保存，未宣称原标题菜单或原存档菜单验收。输入记录保留；没有直接给予宝可梦、物品、徽章、剧情旗标或坐标跳转。

`review_checkpoints.py` 只从这些新生成阶段存档的副本加载 Continue、等待90帧并截取当前引擎画面，不修改阶段原件。截图证明当前 Continue 后画面，不能代替开场逐帧原 ROM 对照。

最终结果及哈希见 `assets/recreation-fresh-main-20261011/acceptance.json`。旧 m24 路线曾明确依赖错误停止标记，后续新游戏验收到双子岛时必须完成真实落石谜题；本轮没有证明完整主线、支线或活动通关。完整复刻目标仍在进行。

后续真实楼梯、落洞写入及 B4F 冲流接入见 [双子岛冲流回归](../regression-seafoam-current/README.md)。本页 receipt 保留前一批源码范围。


后续自然m05→m07已完成：森林/练级/进化/小刚/第一徽章/TM39通过，84战斗、2whiteout、2157.2s，见 `assets/recreation-fresh-main-20261011/acceptance-m07.json`。当前源码Continue副本检查通过；原菜单save与全剧情仍不在本范围。后续m08/m09由83360续跑。


原m08/m09路段83360因实际Disabled招式重复确认停滞，保留证据后exit130；驱动修复经过原Robin实际战斗验证，42795从原m07重新续跑，范围仍未接受m08/m09。见route3-disable-stall.json及route3-mtmoon-fixed-driver-launch.json。

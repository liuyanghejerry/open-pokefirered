# 正辉分离装置、船票与电脑（2026-10-22）

从金珠桥真实 checkpoint 继续，正常回中心治疗、穿过二十五号道路七场实际
训练家战斗，进入海角小屋。原求助、进入传送器、启动电脑、相机移动与原剧情
继续执行，正辉在同一房间变回人形，没有以重进房间代替人物切换。

## 人物真实位置与验证器修正

原 `BillExitTeleporter` 是向下一步；随后 `BillWalkToMiddleOfRoom` 向右四步、
向下两步。从 OnTransition 设置的 `(3,3)` 出发，最终是 `(7,6)`。
旧验证脚本按重新载入地图的模板 `(7,5)` 来站到 `(7,6)`，实际撞上人物。
原游戏此处切换与移动正确；这是验证脚本的位置假设错误。

`bill_receive_ticket` 现读取可见人形正辉的实际位置，从下方邻格对话；不强制离开
重进，也不会在人形缺失时用重载掩盖问题。四项测试覆盖实时终点、模板位置、
人形缺失及已有船票。对应原生失败现场保留，同一 PID 2291080 在玩家 `(6,6)`
处继续，走到 `(7,7)`，按 A 实际取得船票。

同场完成感谢、发票和圣特安努号介绍。恰好一张 S.S. 船票，正确设置
`FLAG_GOT_SS_TICKET`、`FLAG_GOT_SS_TICKET_DUP`、
`FLAG_HIDE_NUGGET_BRIDGE_ROCKET`、`FLAG_SYS_NOT_SOMEONES_PC`。
没有离开或重载房间；同场存档 SHA256
`8f89073ada1d6500c8c5a463c87e06f7bf8ec68077c9528365762b540ea416db`。

## 冷读档与图鉴展示

独立 Continue 后完整队伍／HP／PP／背包保持一致，再对话不重复给船票。
实际走出并重进房间，原 OnTransition 激活 RETURN_AFTER_SS_TICKET；在电脑上
依次选择伊布、火伊布、雷伊布、水伊布，各在原 waitbuttonpress 时截图，真实
按 A 关闭后执行 SetSeenMon。四种均登记“已见”，已捕获列表仍为原三项，
退出菜单后恢复场地。菜单与四幅图片、正辉人形和场地截图已目视。

最新可继续存档：`bill-cold-pc-genuine-native-20261022/pc-complete-save.json`，SHA256
`08309d430d2e7edeb74e64f7c51c7aa40770100c44ea53980b41cedfd67b92ac`。
位置海角小屋 `(4,6)`，火恐龙 29／小拉达 16，钱 4180，金珠与船票各一。
后续继续小霞道馆与主线。

## 证据范围

回执根目录为仓库相邻 `../firered-recreation-validation-20261019/`：

- `bill-cottage-genuine-native-20261022/`：七场途中战斗、原求助／装置／人形终点、旧导航误判。
- `bill-ticket-same-room-finished-native-20261022/`：同一进程邻格对话、船票与四个旗标。
- `bill-cold-pc-genuine-native-20261022/`：冷读档、重复对话、四幅图鉴展示及最终 checkpoint。
- `bill-helper-native-20261022/`：最终 100 项 Python 检查回执与源码哈希。

本批仅改验证工具与其交互路线，未改游戏规则，未重跑完整 Rust 回归；使用同一
冻结原生二进制 `28bf663b0a05d9138bd4a671dd411429b8a021fb659e8394287ae22b4c36ead3`。
未新增 Web 端正辉验收；装置动画的逐帧原 ARM／PPU 对照也未在本批新增。
这些现场结果不代表完整复刻或所有角色／回答分支都已验收。

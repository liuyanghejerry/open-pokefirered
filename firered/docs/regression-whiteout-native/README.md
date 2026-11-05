# 战败恢复窗口与治疗交接审计（2026-10-24）

`game/whiteout/recovery.rs` 持有黑屏恢复窗口和打印器；`game/whiteout.rs`
负责恢复地点、淡入和治疗脚本交接。入口 `game.rs` 保持 478 行，HEAD 中
为 113,105 行。模块拆分说明见[模块导航](../GAME_MODULES.md)。

## 修正内容

- 删除按 Unicode 字数乘四计时、自动关闭的旧绘制。直接使用两条原作编码
  消息及玩家名称展开，交给共享原生文字打印器。
- 原作窗口 30×11 tiles，位置 `(0,5)`；FONT_NORMAL 从窗口内 `(2,8)`
  开始，行高 14，透明／白／深灰配色。CPU 窗口复制在 VBlank 发布。
- `PrintWhiteOutRecoveryMessage` 的 literal speed 1 对应内部延迟 0，
  不采用 OPTIONS 的速度。关闭 A／B 加速不代表关闭提示：两条原文均以
  `\p` 结束，必须等待新的 A／B；一直按住不能自动确认。
- 注册、打印、EOS 转北、下一任务回调移除窗口／开始淡入分开执行。
  淡入完成后只安装治疗脚本，留给下一 ScriptContext 执行。
- 回家判定使用原作 lastHealLocation 的 map、warpId、x、y，忽略结构体
  padding；保留判定结果到淡入结束。Studio 自定义恢复脚本入口继续保留。
- 驱动 `frlg.py` 改为观察真正的打印器提示后按键，删除盲等 1,200 帧。

## 原作与验证范围

参考 pret/pokefirered 固定提交
`037335f4c725d7c9aecdac87066f2002b4bd7e14`：`field_screen_effect.c`、
`strings.c`、`new_menu_helpers.c`、`overworld.c`、`white_out.inc`、`charmap.txt`。
六个文件与该提交逐字节核对，独立按字符表编码两条 C 字符串，与生产
`field_message_native/templates.json` 一致，包含末尾 `FB FF`。

这是原文和源码流程核对，没有编译完整原作任务作为时序 oracle，也不是
ROM 逐帧、逐像素、OAM、音频或资源分配等价证明。窗口与回调行为由本批
集成回归和实际运行另行验证。

最终 64 项唯一相关测试通过，涵盖战败、野外中毒、静态遭遇战退出、恢复
地点、护士／妈妈、一之岛离场、治疗与 Quest Log。新增测试覆盖两个目的地
和三档文字选项、长按与新按键、移动／START 锁、打印／淡入／脚本交接及
完整原生恢复位置判定。未运行全量测试（当前测试清单 4,606 项）。

七项既有失败在本批修改前全部复现，以下五项最终通过：

- `a_trainer_loss_whiteout_hands_the_field_back`
- `a_whiteout_at_home_uses_the_house_tile_and_wording`
- `one_island_centers_exit_rows_are_the_scenes_own`
- `the_centers_send_off_hands_the_player_to_cinnabar`
- `the_wake_up_scene_runs_the_nurses_heal_chain`

旧测试从已弃用的 `dialogue` 改为观察原生文字打印器，驱动确认真实提示；
保留原有文字、治疗、坐标、旗标及离场断言。另两项
`johto_center_shop_berry_and_ledge_use_real_interactions` 和
`trainer_held_draft_reaches_real_battle_and_consumes_after_healing` 未在本批修复。

Linux `mobile`／`debug-server` 与 Web debug 构建通过。三个 Python 驱动／
fixture 语法检查通过；未执行完整 Studio 注入 fixture，不以语法检查代替
它们的运行结果。

## 实际运行

Linux 从未经编辑的 `scripts/playthrough-checkpoints/m03_to_viridian.json`
开始，实际走到 1 号道路、自然遇敌，仅选择 GROWL 导致战败。回家后完成
妈妈治疗，正常 SAVE；随后实际出门、走到常磐市并进入中心，返回道路
再 SAVE、自然遇敌并战败。最后完成护士治疗、SAVE、退出进程、读取该
保存并再次 SAVE。没有设置运行时位置、HP、RNG 或旗标。

Web 使用私有 Playwright 上下文，在首次启动时载入精确普通存档，之后
只通过键盘操作游戏。回家路径使用用户普通存档的副本；中心路径使用上述
Linux 正常生成的 `center-route1-input-save.json`。两条路径均实际遇敌、
战败、治疗、SAVE、刷新后 Continue、再次 SAVE。

| 路径 | 金钱 | 最终 HP | 保存读取 |
| --- | --- | --- | --- |
| Linux 回家 | 2,944 → 2,888 | 22/22 | 正常 SAVE；随后继续步行至中心 |
| Linux 中心 | 2,888 → 2,832 | 22/22 | SAVE、进程冷启动读取、再 SAVE |
| Web 回家 | 3,000 → 2,960 | 18/18 | SAVE、刷新 Continue、再 SAVE |
| Web 中心 | 2,888 → 2,832 | 22/22 | SAVE、刷新 Continue、再 SAVE |

每条路径均在恢复提示完整显示后等待至少 240 个原生更新／4 秒网页时间，
提示不自动消失；START 不开菜单、方向键不移动，新的 B 才进入治疗流程。
实际保存与读取验证全满 HP、一次扣款及队伍数据保留。网页两次载入的
WASM 压缩文件哈希均与本地构建相同，最终运行没有脚本或加载错误。

已查看两端黑屏三行文字、提示箭头、治疗返回及保存读取截图。部分
`healer-first`／`released` 快照仍处于窗口发布边界，不作为稳定场地图像
依据；普通保存后的画面另外检查。未同步两端输入帧数，不宣称完整存档或
画面逐帧相同。

## 保留问题与证据

首轮测试暴露旧驱动不确认恢复提示、轻量 debug observer 不含窗口、以及
对 `press` 帧数的错误假设，已修正。原生实际运行还修正了遭遇战字段、HP
上限字段和起始地图假设。使用旧存档完成回家后继续走主线会重新触发 Oak，
于是改用既有普通剧情检查点；没有修改旧存档旗标。首次 Web 启动因 8080
本地服务已退出而连接失败，重启服务后通过。这些失败记录保留。

前一批未定位的 Chromium 页面崩溃仍未修复，不能以本次通过替代其排查。
完整复刻、另外两项失败和其余剧情仍待继续。用户存档及 ROM 哈希不变；
点击移动没有启用，未提交或部署。

外部证据目录：
`/home/jerry/develop/firered-recreation-validation-20261019/whiteout-recovery-20261024/`。
包含修改前快照与结果、64 项测试明细、构建日志、原作编码检查、实际输入
驱动、普通存档副本、调试状态、截图和首轮失败。摘要与源码哈希见本目录
`acceptance.json`。

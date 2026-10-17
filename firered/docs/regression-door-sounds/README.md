# 原版门音效分类与当前主线驱动

## 修正

原版 `GetDoorSoundEffect` 按 `sDoorGraphics` 的 sound 字段区分普通门和滑动门。已导入的 `DoorAnim.sliding` 就是该分类，之前运行时在脚本开门、交互进门和默认到达开门三条路径全部播放 SE_DOOR。现统一从目标 metatile 查询分类：普通门 SE_DOOR，其余（包括未注册 lookup）SE_SLIDING_DOOR。`closedoor` 按原版脚本命令只启动关门动画，不再播放开门音效。

用户 ROM SHA1 41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc；唯一完整 32 项 DoorGraphics 表在 0x35b5d8，19 normal、13 sliding。核对 metatile/sound/size 和实际 ROM 图像/调色板指针。原游戏厅对应玉虹市 34,21 的地图块为 0x294，原分类 sliding；真新镇玩家家 6,7 为 0x2A3、normal。名称或门的外观不能替代实际分类。未注册项只核对参考源码的返回规则，未宣称原 ROM 执行该案例。

## 验证与边界

证据目录：`assets/recreation-door-sounds/`，完整来源与产物 SHA 见 `acceptance.json`。

- 新增脚本 opening/closing，以及交互进入/default exit 音效时点两项回归。目标测试 2 项通过。
- 全应用测试 session 24881 已 terminal exit0：2445 pass、0 fail、11 ignored，278.97s。
- 数据测试 498 pass、0 fail，3.27s；Web wasm32 编译通过，23.96s。
- Linux 两份私有 m10d 副本只准备初始地图/位置，此后真实 Down/Up：游戏厅 9,12 → 玉虹市 34,22 → 游戏厅 9,13；玩家家 4,7 → 真新镇 6,8 → 玩家家 4,8。各往返两次正确 SE start event，没有另一种门声，START/B 操作恢复。四张最终截图已查看。
- 两次生命周期/静态参数编译失败以及两次测试定位/帧断言失败留档；最终测试记录独立保存。
- 四项既有保护输入及 m10d 原件 SHA 保持。没有提交或部署。

本批音频证据是 Sfx 事件派发，不是实际听音或 PCM 比对；准备入口不是自然主线或原 ROM CPU callback 轨迹。Web 仅编译，不是网页运行验收。GPU、BG/OBJ 独立淡入、原任务优先级、天气和完整原生调度仍未验收。

## 自然学习与续跑

v3 自然小霞战协议已验证 ODDISH 学 SLEEP_POWDER 的真实 summary Down（cursor 0→1）和 A：保留 ABSORB，替换 SWEET_SCENT。协议前缀没有状态注入，证据见 `assets/recreation-fresh-main-20261011/learning-review/acceptance.json`。这是旧 v3 运行版本的学习策略验证，不能覆盖新门声版本或证明小霞获胜。

v3 已 terminal：四次真实全队战败，没有 m10_cascade 或 m12_bill_ticket。新驱动在命名招式不属于当前成员或 PP 用尽时，用当前实际出战物种/招式/PP 的威力×属性×STAB×命中率排序；所有攻击用尽但状态招式仍有 PP 时选择合法状态招式。此评分不是包含双方实时能力值和状态的完整伤害计算。打完馆内训练师后走路草 HP 不足 80% 或 ABSORB PP 不足 10，则实际出门找护士、再返回道馆。没有修改战斗数值或 HP/PP/EXP/剧情状态。11 项驱动回归通过；初旧 fake 重复返回确认前菜单导致重复选择断言失败，调整为确认后的实际转换快照。

v4 新独立目录 `cascade-bill-strategy-v4` 从原 m10d 启动至 m12；source/binary 快照与 SHA 存于同级 `cascade-bill-strategy-v4-launch.json` 和 `-source/`，session 39485。主线验收待实际节点、存档与协议验证，不能用 launch 或单测替代。

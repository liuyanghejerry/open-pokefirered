# 地图内落脚统计与跑鞋路线（2026-10-22）

参考：`pret/pokefirered` `037335f4c725d7c9aecdac87066f2002b4bd7e14`，BPRE rev0。

## 本批改动

真实存档已有 1,492 次端口行走记录，但没有 `GAME_STAT_STEPS`。原作在
`field_control_avatar.c::ProcessPlayerFieldInput` 的 tookStep 分支先递增该统计，
再处理其他步数计数器和步数事件；`FieldGetPlayerInput` 区分实际落脚与转身／强制地形。

在现有 `on_arrive` 地图内 `field_step` 分支补上遗漏的 `IncrementGameStat`。
计数没有放在按键、转身或动画帧上；保留已有剧情锁定和训练家优先级。
旧存档的缺失历史统计不根据 `total_steps` 猜补。通用计数上限仍使用前一批修正的
原 `0xFFFFFF`；前一批完整原 C 的 2,304 组计数边界对照继续通过。

五项新增测试覆盖实际按键行走、等待与 Continue、转身与碰墙、B 跑步和上限、
剧情移动以及真实训练家视线优先级。旧 Repel 优先级检查改为等待原文字打印器
实际注册，不再在冻结任务刚创建时读取文本；保留 RNG、遇敌状态及步数顺序断言。

```sh
RUST_MIN_STACK=67108864 cargo test --manifest-path firered/Cargo.toml \
  -p firered-app --features debug-server --lib original_step_stat
```

修正前两个新增检查失败、三个负向检查通过；修正后五项通过。连同 Repel 优先级、
原战斗统计和粉丝俱乐部检查，共 15 项相关测试通过。

## 真实路线与保存

使用此前实际取得首枚徽章的网页 SAVE 在 Linux 继续，回到深灰市，走完助手送跑鞋
剧情，进入三号道路并冷读档。记录到了以下七个原始打印器文本源，而非手写替代对白：

* `PewterCity_Text_OhPlayer`
* `PewterCity_Text_AskedToDeliverThis`
* `PewterCity_Text_ReceivedRunningShoesFromAide`
* `PewterCity_Text_SwitchedShoesWithRunningShoes`
* `PewterCity_Text_ExplainRunningShoes`
* `PewterCity_Text_MustBeGoingBackToLab`
* `PewterCity_Text_RunningShoesLetterFromMom`

`FLAG_SYS_B_DASH`、助手离场和深灰市 scene 2 正确，冷读档后仍有跑鞋。
起点、队伍、剧情和位置均来自实际产生的普通 SAVE，没有运行时状态修改。

新 Linux 构建从这份真实三号道路 SAVE 继续。普通走一格用 16 个公开更新回调，
B 与右键同按跑一格用 8 个回调，原步数统计从 0 → 1 → 2。等待、只转身和独立
进程 Continue 均不额外计数；冷读档重存的完整统计、队伍及背包与此前相等。
该片只使用正常物理输入回调和后端 SAVE，没有验证 Linux 原 SAVE 菜单。

Web Release 实际完成标题／CONTINUE、再走一格与跑一格，通过 START → SAVE →
确认／覆盖写入步数 4，保存次数 2，战斗计数保持不变。刷新 CONTINUE 后检查了
精确槽位字节与队伍、HP、PP。另开独立浏览器载入这份实际网页 SAVE，不移动，
再次通过正常 SAVE 菜单保存，仍为步数 4、保存次数 3，直接验证引擎内的统计恢复。
走路、跑步、保存和冷读档截图已目视；页面显示 60 FPS。实际加载的 WASM gzip
与构建回执一致。可选本地编辑器可用性探测的 404 单列记录，游戏资源正常加载。

## 后续进展

下述剩余范围是本批当时的状态。跨地图连接后续已修正并单独验证，见
[跨地图连接落脚处理](../regression-connection-arrival/README.md)。后续完整应用回归为
4321 通过／91 失败；强制地形、跳跃和完整原帧对照继续保留。

## 本批当时的范围和剩余工作

**本批没有完成全部落脚时序验收。** `on_arrive` 的跨地图连接分支在地图内统计块
之前返回，仍需对照原 CameraTransition／FieldInput 的交接处理；不能把地图内检查
当作连接边界已完成。强制地形、跳跃等完整原帧对照也仍须继续。本批剧情移动和
训练家优先级的负向测试不替代这些检查。其余统计触发点和完整剧情／活动尚未验收。

应用完整回归：**4,316 通过、91 失败、11 ignored、2 项排除**。
与 `battle-stats-full-20261022` 相比只消除了上述 Repel 观察器失败，无新增失败。
两项排除仍为未改动的 PC 释放穷举。数据代码本批未修改。

测试、Linux 和 Web 构建使用同一份冻结源码清单
`3bc3ed8df310073a122e9a406b7674410a8841360fcf9826fc0bb5519a12eece`，期间无源码变化。
本说明及台账在验证后补写。默认方向键／A/B 配置未变，未发布远端。
用户默认 SAVE、ROM 和验证源存档保持原字节。

详细回执位于相邻
`firered-recreation-validation-20261019/step-stats-checkpoint-20261022.json`。

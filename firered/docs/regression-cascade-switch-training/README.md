# 小霞前置：真实换人练级与当前出战招式

2026-10-11，未提交工作树。完整复刻和小霞／正辉主线验收仍未完成。

## 已确认的问题及修改

原自然运行 `cascade-bill` 的协议证明走路草确实出场、获得过经验，并且
倒下时未获经验；不需要修改原作经验规则。吸取镜像战耗时之外，发现驱动
换人后继续读场外 `party[0]` 的招式和 PP：火恐龙的 SCARY FACE / GROWL
被错误当成走路草的招式，之后反复出现没有 PP 的拒绝。

只读 battle 调试状态新增实际 `player_species`、`moves`、`pp`，来自当前
`Battle.player`，不改变战斗状态。`steer_to_landing_move` 据此选择能命中的
实际招式，并跳过已耗尽 PP；Transform 等改变招式时也不读原场外招式。
旧 binary 没有这些字段时，只按真实 battle-party 身份匹配唯一场外成员，
不把另一只宝可梦的招式当作当前出战者，也不猜测身份不明确的重复成员。

`grind_lead` 新增可选伙伴策略，仅用于小霞的走路草培养：走路草先出场，
真实 POKéMON 菜单换上火恐龙完成战斗，存活参与者按原规则分经验。
没有注入 HP、PP、经验、等级或获胜结果。原其他调用保留普通练级。
凯西可在换人当回合使用 Teleport；合法逃跑无经验奖励，驱动继续下一场，
不再要求已经结束的战斗还存在操作菜单。

## 验证

- 四项 Python 回归通过：换人后的当前招式／实时耗尽 PP、改变后的招式集、
  旧 binary 的正确成员身份、无法唯一匹配时不猜测。
- Linux 从只读 `m10b_caught` 的私有副本开始，实际队伍菜单让走路草领队，
  步行遇到 WEEDLE L7，真正换上火恐龙并用 EMBER 完成战斗。
  走路草经验 973→999，火恐龙 17056→17082，各得 26；二者存活，火恐龙
  攻击招式消耗 PP。API 前后保存仅用于检查原生数据，不是菜单 SAVE 证明。
- 私有观察存档独立 `--load`、90 帧、START/B 通过，原档未改。
  新最终观察存档哈希与该 reload 输入完全一致。五张截图已检查；`won`
  位于回场淡出中，`after_reload` 单独展示清晰场景，不把它冒充即时回场帧。
- Web wasm32 编译通过，2.43 秒；Linux debug binary 正常重新构建。
  本轮只在 Rust 增加只读调试字段，未重跑 Rust 全量；上一批 2439/0/11
  的结果不是本轮全量结果。

证据在根目录 `assets/recreation-cascade-switch-training/`，包括实际协议、
API 观察存档、截图、测试、原失败记录及 acceptance receipt。
初 probe 的 save 路径错误和更改 private cwd 后未缓存数据表的错误均保留；
修正驱动的保存 API 使用及先缓存原书，不更改游戏数据。

## 自然主线续跑及边界

确认旧进程 66738 live，并观察实际无 PP 拒绝后，对已核实 PID 497976 发
SIGINT；随后确认 terminal exit 254，保留完整旧输出，未因观察超时重启。
`cascade-bill-switch` 首次 shell 日志使输出目录非空，在游戏启动前失败；
移到目录外后启动 17459。该运行两场战斗后遇凯西合法 Teleport，被过严的
旧驱动断言停止，terminal exit 1；原日志、协议、source hash 和源码快照保留。

修正后 `cascade-bill-switch-v2`（18175）从同一自然捕获检查点继续，通过
真实输入练级，仍朝 `m10_cascade` / `m12_bill_ticket` 推进。
launch receipt 与完整 source 快照在 `assets/recreation-fresh-main-20261011/`。
该进程已自然完成 `m10c_grind`：14 场野生遭遇后走路草 L13，经验 1281，
相比捕获边界增加 308；火恐龙也增加 308。检查点 52284 字节，manifest 的
bytes/SHA 与文件一致；保存前的协议只含实际按键、步进、等待及一次 API 保存。
私有 current binary `--load`、START/B 和再次私有 API 保存后完整 party 一致，
原检查点哈希保持，两张额外截图已检查。完整记录在
`assets/recreation-fresh-main-20261011/acceptance-m10c.json`。
`m10d` L16 和小霞／正辉仍由同一进程继续验证。
尚未以这些局部测试宣称小霞或正辉完成，也不是新 ROM CPU、标题 Continue、
全 Quest Log 回放、全部剧情活动或所有 dotzuki 平台证明。

# Dotzuki 0.9 接入验证（尚未全量通过）

PR #1 已合入 feat/johto-mvp，当前 main 工作树没有该升级。本次按其目的更新共享依赖，Cargo.lock 实际解析 Dotzuki 0.9.1；取消 crates.io 的本地 engine override。原本地副本包含额外的 facing lock / movement direction 能力，保留文件和在途修改，但生产依赖不再使用它。FireRedActor 薄适配层只保留该行为，并设置原作 1/2 px 每帧步速，插值和碰撞仍使用发布版共享 actor。

Linux check/build、Web wasm32 check 均通过，朝向锁定 5 项通过（含原冠军结局）。独立 harness 将先前生产 actor 与新适配层比较 50,000 个确定性操作状态及到达结果，全匹配。覆盖锁定、独立方向、放置、碰撞、跑步、速度覆盖与 nudge，非穷尽/ARM 绝对帧证明。

原 v57 存档的私人副本跑 Route1 Pidgey3 / Tackle，15→0 的 Q8 HP 控制器及延后提交通过。8 张截图血条各384像素对原 PNG/PAL 与 C 数据零差异；182 次逐帧 RNG 检查通过。原存档 SHA256 保持 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120。查看了黄色血条实机截图。

完整回归：2654 通过 / 3 失败 / 11 忽略，232.72 秒，supervisor 1589638 / child 1589639，exit101；记录的全部源码 hash 终态一致。失败为 battle_exp_lands_at_the_faint、teachy_tv_granted_after_tutorial、viridian_triggers_road_and_gym。前者400帧内未显示经验页；后两者实际让玩家普通战斗并输了 WEEDLE，故教学剧情没有完成。现有 StartOldManTutorialBattle 实现自身明确标注 old-man controller / 投球规则缺口。不能将本轮称为全量验收通过，不能只加强玩家来掩盖原作捕捉教学缺失。下一步检查经验提示时序，并补原作老人的捕捉演示。

同时修复尚在制作中的 single-post-hit 元数据生成器的标签可达性错误（goto 终止、空 alias 跳转、条件分支 fallthrough、剔除注释引用）：Hit 不再错误标为含效果设置，Absorb 不再错误执行通用附加效果随机数。该阶段仍未完成，另存资产目录。

证据：assets/recreation-dotzuki-09-integration/acceptance.json、source.diff、test-job.json、test-terminal.json、actor-parity-result.json 及 native/*.png。没有提交、合并或部署；完整复刻目标继续活动。

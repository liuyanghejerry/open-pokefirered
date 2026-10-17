# 倒下自动换人：永久 PP 与携带物持久化

## 实际缺口

`cascade-bill-strategy-v5` 首次自然击败小霞，协议最后 ODDISH 0 HP / ABSORB 13 PP，自动换入其他成员后战后 m10 存档却为 ABSORB 20 PP。`Step::AutoSwitchBackup` 仅将旧 party 行 HP 设为0，然后直接 swap，丢掉独立 live `player` 的 PP / 携带物及状态。普通 `try_switch_with` 和最终 `finish` 有复制规则，倒下替换路径遗漏。

参考原版 `Cmd_ppreduce`（battle_script_commands.c:1122）对永久招式发 REQUEST_PPMOVE 更新真实 party；`sync_battle_pp` 按永久名称与 PP 上限同步，跳过 TRANSFORM 复制招式。因此本次在自动换人之前同步状态、非变身永久 PP、携带物；之后沿用原来的 Natural Cure 和 origin slot swap 流程。没有修改攻击、经验或治疗规则。

新增两项测试：倒下 ODDISH 13 PP / 已消费的 Sitrus 不恢复，finish 后仍回原 party 行；倒下的变身 Ditto 保持永久 TRANSFORM 9 PP，复制 ABSORB 不写回。连同已有菜单游标和游戏倒下/复活测试，4 项目标测试通过（session63026，exit0，0.60s）。原版代码和修改前 battle.rs，以及真实 PP13→20 证据保留在 `assets/recreation-faint-persistence/`。本批不是新的 ROM CPU trace 或所有 TRANSFORM/MIMIC 行为验收。

全应用 session63530 及 wasm32 check3590 已启动，最终结果另见验收记录；自然验证80325在独立 `m10-fixed-pp-natural` / `checkpoints/` 从保护 m10d 重跑，仅按键，不覆盖 legacy v5 证据。launch/source/binary SHA已归档，验收仍需实际完成、协议和存档重载，不能用启动或目标测试替代。

## 主线节点

V5 44371 已 terminal exit0：m10/m12 两节点，9实际战斗，0全队战败，487.6s。小霞徽章/TM03及比尔分离/SS_TICKET标记与背包通过；m10和m12各私有 --load90 / START-B / API save 全party与bag精确相等，4截图已查看。m10存档97382 bytes，m12 91679 bytes，manifest各bytes/SHA完全一致。

节点证据分别在 `assets/recreation-fresh-main-20261011/m10-review-v5/` 和 `m12-review-v5/`。m10重载是旧运行版，m12重载是新PP修正版，结果含各binary SHA。legacy自然主线前缀不注入状态，但已确认倒下PP缺口，所以只认故事节点通过，不能认完整原版战斗一致性；独立新运行会验证修复。Bill路线开始的真实护士治疗恢复全party，为后续正确状态续跑提供边界。全部主支线活动、后续主线、楼梯/图形/调度等剩余工作未完成。

本轮没有原标题Continue、菜单SAVE或Web实机验收，没有提交或部署。


更新：80325修复版自然首次Misty通过，实际ABSORB13→永久存档13，21167私有重载整party/bag精确保持、START/B、2PNG已查看，见natural-acceptance.json。初full63530 terminal143缺汇总，非pass，保留初日志；重新full supervisor PID696314仍需最终exit/summary。56502新主线从Bill续至m15，后续节点未验收。

最终full已完成：supervisor696314实际cargo exit0，2447通过/0失败/11跳过，216.85s。natural-acceptance.json已记录最终结果及日志SHA，初143记录保持。

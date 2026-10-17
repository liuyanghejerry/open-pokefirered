# 场地步进事件优先级

依据原 `src/field_control_avatar.c` 的 ProcessPlayerFieldInput、TryStartStepBasedScript、TryStartStepCountScript 和 `src/wild_encounter.c` 的 UpdateRepelCounter。原 TryStartStepCountScript 在步行亲密度更新后，依次调用 VS SEEKER、毒发、ShouldEggHatch；任何返回 TRUE 的事件占据脚本入口并立即返回。SafariZoneTakeStep 位于其后。Repel 倒计时位于整个 step-count 调用之后，野生遭遇更晚。

## 本轮变化

此前 Game 在计数事件前抽野生遭遇，并先执行 daycare_step_tick，再检查 VS 到期；VS 到期仍继续扣毒伤/Safari 步数，孵蛋也没有阻止 Safari 结束。现在按原先后关系执行，事件接管后即停止后续计数和遭遇抽取。daycare_step_tick 返回实际孵化与否；普通毒伤未濒死仍允许后续事件。

Lifetime/renewable、按摩冷却、Selphy 请求、Birth Island 岩石步数移至 coordinate/warp 之前；coordinate/warp 接管时仍保留这些全局计数，步进事件则跳过。脚本锁定的移动不推进这些普通输入计数。forced tile 不生成 tookStep；已有强制移动到普通落点时保留全局/亲密度/Safari 调用，跳过 VS、毒、蛋、Repel、wild 分支。

最后一个 Repel 步数结束时使用原 EventScript_RepelWoreOff（MSGBOX_SIGN），阻止本步继续抽野生遭遇。提取器新增这个 C 引擎入口；补 argparse/有效源码目录校验，帮助或无效路径不会再生成空表。较新原作源码将红莲道馆第一题 Quz1 改为 Quiz1，提取时统一保留已打包地图使用的 Quz1 标识，定义/引用一起转换，避免 map event 指向不存在的脚本。未修改原作源码。

## 验证

四项 `field_step_priority` Game 测试：

- VS / poison faint / egg hatch / Safari end / Repel end 五个同一步竞争场景，分别断言后续 counters、HP/egg、script owner、RNG 未被执行；普通毒伤继续孵蛋、无孵化时继续 Safari。
- 实际第100步到期不扣毒伤；原草地遭遇 tile 上 Repel 提示保持 wild cooldown 和 RNG 未变化。
- 强制落点和 script lock 分支。
- 实际室内出口传送，保留全局步数/按摩冷却，但不充 VS、不扣毒伤、不推进蛋/Repel。测试驱动等待切图完成，因此 high byte 应因 map reset 清零；低 byte 保留31用于证明没有误执行充电。

提取器 `--check` 通过；帮助/无效路径前后资源哈希一致；已打包第一题左右事件与编译脚本 ID/runnable 一致。首次完整回归仍含过时的 warp high-byte 断言，2353通过/1失败/11忽略；修正测试边界后专项4通过，最终完整回归2354通过/0失败/11忽略（239.74s），包含修正后的warp断言和canonical脚本资产；data453通过、Web wasm通过，receipt `assets/recreation-step-priority-acceptance.json` passed。不能把首跑当通过。

Linux 使用上一轮 actual-ready checkpoint 的只读私有副本，专门设置 lead poison/HP1、毒计数4、VS high99、Repel1，实际走一步确认先到期，再 Save/Continue 和下一步毒发；另测最后 Repel 步数的原提示和关闭。session42603/42666均exit0，包含完整提示打印、关闭/save/Continue计数0且不再提示；八PNG已查看，无动画错误。属于设置边界条件的实际运行验收，不是自然整段剧情，也不是原 CPU 全 dispatch 探针。所有本轮进程已终态，无提交/部署。

## 边界

本轮以原 C 控制流及 Game 竞争条件测试证明先后关系，没有原自然场地 CPU 全任务时间轴证据。现有 walking friendship 数值/随机机制和 save counter owner 未据此认定完整原版一致；全部 native avatar flags、Union Room/Quest Log playback gate、连接地图跨界落点、trainer sight/OnFrame 与 tookStep 的完整调度仍待系统审计。Quest Log 自然录放、从新游戏连续全部剧情和全平台验收仍未完成。

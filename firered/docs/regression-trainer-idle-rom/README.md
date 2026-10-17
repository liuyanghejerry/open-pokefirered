# VS SEEKER 原版举手待机与恢复

本轮实现 RaiseHandAndStop/Jump/Swim（movement type 0x4d/0x4e/0x4f），而非通用 Jump 动作。依据原 event_object_movement.c 的三类 movement callback、action 0x98/0x99/0x9a，以及 vs_seeker.c 的 RespondantIdle、步数结束和切图恢复流程。

## 原 CPU 证据

`tools/compare/verify_trainer_idle_rom.py` 在私有 ROM 副本和隔离对象/精灵上执行原 BPRE CPU 回调，再调用 AnimateSprite。三个回调地址为 0x08063304、0x08063324、0x08063344；每类初态及 300 次回调，共 903 行固定快照。

`trace.csv` SHA256：f6125fe4f2adf6727b868d41d6a3384e53441d2978a5f502481047af7659d1d3。

逐行记录 movement/action stage、action ID、四个动作数据槽、x2/y2、singleMovementActive/disableAnim，以及动画 number/command/delay/loop/beginning/ended/paused/image。Rust 数据测试及实际 Game update 测试均逐字段比较全部 903 行。Jump 最高 y2=-5，Swim x2=-2..1，Stop 保持举手图像；Jump 两次起落之间等待17回调，第二次落地后等待81回调。动作回调与 AnimateSprite 的先后顺序是证据的一部分。

重验命令（仓库 firered 目录，mGBA 开发库在私有目录）：

```sh
python3 tools/compare/verify_trainer_idle_rom.py \
  --rom ../assets/recreation-oracle-resumed/rom.gba \
  --state ../assets/recreation-oracle-resumed/states/pallet_outdoor.ss1 \
  --output ../assets/recreation-trainer-idle-rom-verify
```

该证据只覆盖隔离原动作回调和精灵动画，不证明原自然完整 field task 调度、冻结任务、切图任务或图像选择。

## Game 接入

- 使用前快照保留原模板 graphics ID；最后一个接受响应的重复训练家决定所有匹配模板的待机类型。变量图像 ID 不提前解析。
- 使用任务完成时写当前模板及 live 对象 movement type；偏移只影响绘制，不移动 logical tile。Save/Continue 保存模板类型，重建精灵后重新启动动作数据。
- 菜单/冻结保留动作阶段和动画时钟；清除 held movement 则按照原 ObjectEventClearHeldMovement 将 movement/action stage 归零。脚本 Face 打断后可重新举手，不永久等待已换成循环动画的 END。
- 100 步到期先清 readiness/charging，再按 physical object 顺序等待玩家站定和对象落地、冻结；按全部 raised normal/buried 模板逐项消费原随机方向，包含未生成对象，恢复模板并解除冻结。
- 切图扫描当前 physical live raised 对象，保留原方向随机调用，清 x2/y2；战后恢复朝向于下一正常对象回调生效。

专项覆盖三类完整 Game 903 快照、重复对象末项 graphics 类型、模板 Save/Continue、菜单/冻结暂停和恢复、脚本 Face 打断重启、真实第100步到期等待落地、未生成匹配模板的随机消耗、切图归零。最终验收：完整应用2350通过/0失败/11忽略（273.18s），专项11通过，data453通过，Web wasm通过。Linux真实100步充电、背包使用、峰值/两次落地停顿、Save/Continue和再走100步到期均通过；六PNG已查看，无动画错误。结果见 `assets/recreation-trainer-idle-acceptance.json` 和台账最终验收条目。所有进程已终态，无提交/部署。

## 验收边界

后续到期事件与中毒/孵蛋/Safari/Repel/wild 的优先级已修正，详见 ../regression-field-step-priority；完整原自然 step dispatcher 仍未验收。尚缺 inactive/retired object 的完整 native flags、动态脚本库存外指针、背包 fade、运动中 registered item guard、完整 field sprite pool 与原自然 task CPU 时间轴。水上偏移到期恢复保留原未显式归零行为，但没有自然原水上场景实驱证明。Quest Log 自然录放、从新游戏连续全部剧情和全平台验收仍待；本记录不是完整复刻完成声明。

# VS SEEKER 使用任务与响应等待

Game 使用过程从即时状态更新改为持续的场景任务。依据原 vs_seeker.c Task_VsSeeker_0..3、field_effect.c Task_FldEffUseVsSeeker 和 event_object_movement.c StartAnimInDirection/WaitSpriteAnim。

使用可用时关闭背包并冻结对象；15 次 item task 回调后进入 effect 等待，首次蜂鸣再等16次，第二次间隔11次。item task 先读 effect-active，effect task 再推进。effect 先等前一个 held action 完成，启动男女步行/骑车 VS 图像及动画0；等待实际 animation END 的 held action，再恢复 normal/bike/surf 图像并执行恢复朝向的 held action，完成后移除 effect。响应在下一次 item task 观察到移除时才消耗charge和抽RNG。

训练家分别执行原未战 !、拒绝 X、接受 walk_in_place_faster_down + !! 脚本；玩家执行三段 delay_16 + StepEnd。玩家脚本 registration 完成后，才根据使用前 Gather snapshot 向同训练家所有对象槽传播状态。无响应时显示原 not-ready 对话，由任务处理打印和 A/B 关闭；接受或未战直接归还场景。最后任务回调仍占有当前帧输入，避免同帧又执行 ordinary field input。多个图标各自按 local-ID/map identity 绑定并使用已有原图标时钟，不覆盖前一个训练家。

新增 StartAnimInDirection 动作等待实际 sprite ended，没有85/89常量计时器。原 CPU 男女foot/bike/暂停960快照重验见 ../regression-vs-seeker-animation-rom；该探针仅证明 sprite 时钟，未直接证明自然全任务调度。

Game 专项包含男女foot/bike/surf图像恢复、朝向保留、31/42蜂鸣、暂停100callback不提前消耗charge或抽RNG、真实held恢复、三段delay16不提前传播、多个响应图标、概率/duplicate RNG、mutable template snapshot、无eligible保留charge、Save/Continue/100步过期及实际再战。旧专项改为正常 update 驱动任务完成，原状态/RNG/范围断言保留。脚本 seeker_use 按活动任务状态等候，不再要求即时响应文字。

证据输出：assets/recreation-vs-seeker-task-*。Linux从上一轮实际ready存档只读复制，真实走100步过期/充电，真实背包use、使用图像/响应图像和Save/Continue；不是新游戏连续全剧情，也不是原自然 CPU 全任务逐帧对照。最终验收：应用2346通过/0失败/11忽略（275.65s），专项8通过，data451通过，Web通过（4.01s），Linux真实使用与Save/Continue及四PNG查看通过。验收记录 assets/recreation-vs-seeker-task-acceptance.json；所有进程终态，无提交/部署。

后续 RaiseHand Jump/Swim/Stop 已接入当前对象和模板，原 CPU 903 快照及恢复验证见 ../regression-trainer-idle-rom；这不改变本页上一轮验收的源码范围。仍待背包自然fade交接、运动中registered-item guard、所有 native object flags/field sprite pool分配、step dispatcher优先级及完整原任务CPU对照。Quest Log自然记录/Continue回顾、完整新游戏连续全剧情和所有平台也未完成。本修正不能作为完整复刻验收。

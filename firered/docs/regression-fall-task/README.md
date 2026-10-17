# 落洞到达任务接入

2026-10-11。代码为 `firered-app/src/game.rs` 的 `advance_warp_fall`，scalar 为 `firered-data/src/fall_phase.rs`。最终检查结果及源码 hash 见 `assets/recreation-fall-phase-rom/runtime-acceptance.json`。

保留原洞口脚本的20帧站立与60帧隐藏等待。目的地地图建立后启动正常渐显、特殊地图音乐、冻结对象和控制、CameraObjectReset2 对应的固定镜头；保存 live subspriteMode，设临时 priority1/mode2 并隐藏玩家。天气 gate 即使开放也先 yield，下一帧执行原下降初始化。下降用原有 Sprite.y/corner/coordOffsetY 计算起点，临近地面恢复 saved mode、清 fixedPriority、触发真实 ground Begin；落地请求 stop/landing ground 回调并发声。phase5与第一次晃屏同帧执行，4/-4/4/-4/2/-2/2/-2/1/-1/1/-1共12次，完成后的下一帧才释放控制、恢复镜头和NPC、执行双子岛surf/temp条件。图层绘制与对象可见性都使用同一个晃屏偏移。MODE从未当作TABLE缓存覆盖。

原版依据：`src/field_effect.c:1155-1291` 七callback/dispatcher，`src/overworld.c:898` 双子岛surf条件。phase3–6的8305受控原ROM输出沿用 [原CPU对照](../regression-fall-phase-rom/README.md)；本批没有新采原phase1/2/7或自然原调度。

逐帧应用测试 `fall_hole_runs_its_20_60_frame_script` 检查原出发20/60、到达隐藏/临时优先级、天气yield、下降可见、ground恢复、全部phase、12个pan值以及末帧仍锁/下一帧解锁。旧测试只在fade16结束断言任务完成，现按真正arrival补全，首次旧断言失败保留 `runtime-targeted.log`；修正后 targeted 通过。

Linux：`audit_runtime_fall.py` 使用 m05 原件的私有副本，通过debug warp准备Route20 reset及B2F(23,8)，此后实际按键进入洞口；逐700单帧观察 B3F(23,9) 到达task、全部六个可观察phase索引、12个pan值、隐藏/priority/mode/锁，完成后由原B3F地图脚本普通传送至B4F(27,21)再走至(27,18)，保持冲浪。原 current 到 B4F 不是第二次 FallWarp；初QA错误要求第二次fall，运行时记录已证明仅B3F拥有fall，已修正检查，失败protocol保留在runtime-linux。最终原件不变、API save与START/B通过。9阶段PNG+menu组成contact.png，已目视查看。

这是准备起点后的实际动作验证，不能宣称从新游戏自然推进至双子岛或完整Strength谜题。没有原存档菜单证明、自然QuestLog playback证明、全局task/Sprite/OAM/VRAM/camera回调等价证明，也未覆盖所有地图落洞。native_scheduler_equivalent仍false。当前fresh主线session85383从旧binary继续，不能把它当作本批落洞实现的运行验证。无发布或提交。


全量回归发现 `warphole` 的 stage2 入口绕过初始化，已提取 `start_fall_arrival` 共用，薄冰逐帧回归及 Linux 实际上/下/上踩薄冰通过。Icefall QA 仅私有副本 party=[] 防止偶遇，不能算自然游戏链。最终应用2420/0/11ignore（218.80s）、Web7.53s；data495沿用scalar批。两个Linux final共1000观察帧/19PNG，源码稳定后全部通过。


后续 [入口/天气/结束CPU补证与重复surf修复](../regression-fall-entry-rom/README.md)：原9264+32受控输出复采，warm surf guard修正；不改变本页自然scheduler未证明的范围。

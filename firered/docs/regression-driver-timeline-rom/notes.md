# ScriptMovement / held动作逐帧对照（2026-10-09）

范围：原版Pallet博士rating场景的一段移动，从首个已发动作对齐后，
比较NPC目标坐标、heldActive/Finished、登记finished与Frozen共248帧。
不是整个游戏、绝对互动起始帧、所有动作、图像或完整任务调度的零差异验收。

零售BPRE rev0 ROM SHA1：41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc。
输入pallet_outdoor.ss1 SHA256：
c70a871c8444527dd7c01e77937b7691b37a0196427d34f6e3768a67b14bd00b。
只在受控检查点设置VAR_MAP_SCENE_PALLET_TOWN_OAK(0x4050)=2，
原版OnFrame脚本随后自己lockall、设置博士模板(14,14)、addobject、
applymovement并waitmovement。没有注入移动字节、调用模拟的原生
动作函数、补丁ROM或修改原始存档。该场景不作为正常击败四天王的证据。

原始250帧中博士在第3帧生成并移动，记录第3..250帧共248条。
原生gTasks通过16×40字节ROM回调/active签名查到0x03005090；
实际priority50移动任务的对象ID数组和finished mask被逐帧读取。
gObjectEvents=0x02036E38，博士slot3/local3，gSprites=0x0202063C。
Sprite大小68字节，x/y+0x20/+0x22，data[2]+0x32。
保存native坐标包含MAP_OFFSET7，测试明确减7；未把Sprite屏幕坐标
直接当作端口的世界像素坐标。Sprite原始值供后续绘图/回调对照。

CSV SHA256：4e4e437d596cd45f8fa398f0a71ee6974b7eed71d6acb85e32ec6d45049dec80。

| 帧 | 原生观察 |
|---|---|
| 3..18 | 第一walk_left，首帧current=(20,21)，第18帧heldFinished=1、登记未完成 |
| 19 | 第二walk_left开始，current=(19,21)，heldFinished清零 |
| 34 / 35 | 第二动作完成 / 第三动作开始 |
| 50 / 51 | 第三walk_left完成 / 第一walk_up开始 |
| 210 | 13段normal走完，最后动作heldFinished=1但登记仍未完成 |
| 211..214 | walk_in_place_faster_up，214完成held动作 |
| 215 | STEP_END被Task消费，actionId=255、heldActive/Finished清零、finished=1、Frozen=1 |
| 216..250 | finished登记持续存在，位置和冻结状态保持 |

对应源代码：script_movement.c ScriptMovement_TakeStep每个Task pass
最多读取一条指令；held完成由AnimateSprites对象回调写回，下一帧
Task才能消费它。普通walk连续像素没有插入空白帧，但不能在落地帧
提前将ObjectEvent.currentCoords改为下一段目标或提前消费STEP_END。

端口改变：注册过的scripted动作完成后只设置动作完成状态，下一帧
才推进指令。零时长Face/flag动作也保留一个Sprite执行帧；未注册
手写engine动作暂时仍走旧推进器。动作完成状态独立记录，避免
玩家field控制器清除held标志后脚本指针无法继续。NPC存档快照现在
也读取有效脚本lerp目标，不再把脚本中途像素截断为currentCoords。

`scripted_oak_actions_match_native_held_and_finished_frame_boundaries`
从真实模板写入/addobject路径创建博士，执行已有原版对应移动标签，
以首个动作帧为单位对齐CSV全部248条，逐帧比较上述四类状态。
端口绝对OnFrame/ScriptContext起始帧未在这个测试中对齐。

博物馆回归发现已完成的原地动作仍留在队列等STEP_END时，旧
in_place_left把timer0解释为未起步，重画下一条腿。现在动作完成
后返回普通站立画面；原有[7,7,2,2]动画断言保持，没有放宽帧数。
槽重用Face回归改为首帧检查heldFinished和finished=false，下一帧
检查STEP_END；这是原生指令边界改变，不是任意增加等待上限。

复现（firered目录）：

```sh
python3 tools/compare/verify_held_driver_timeline_rom.py \
  --rom ../assets/recreation-oracle-resumed/rom.gba \
  --state ../assets/recreation-oracle-resumed/states/pallet_outdoor.ss1 \
  --output ../assets/recreation-driver-timeline-verification
cargo test -p firered-app --lib --features audio-mixer scripted_oak_actions_match_native
```

默认runner=/tmp/mgba-headless（mGBA0.10），可用--mgba覆盖。
验证器先固定ROM/state摘要，再复跑原生脚本，比较整个CSV并独立
断言每16帧的held完成边界和最终215帧的finished状态，不刷新样本。

仍待：完整ScriptContext→Task→Sprite分阶段绝对排序、玩家控制器
与held状态的准确相位、全部legacy engine动作、NPC/玩家全部原生
ObjectEvent字段、动画命令/图像/地面特效、Quest Log与Continue集成。

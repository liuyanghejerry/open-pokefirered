# 原版落洞到达 scalar callback 对照

2026-10-11。`assets/recreation-fall-phase-rom/acceptance.json`；固定 CSV SHA256 `3bc8a8f4c26fabc162da437dab7f6e2165784422be8e1a4dd0d617f0af59a35e`。

ROM `sFallWarpEffectCBPtrs` 在 0x083cc034，七 pointers 分别 0x080844bd/0x08084565/0x08084581/0x080845f5/0x080846ad/0x080846c9/0x08084709。源码 `src/field_effect.c:1155-1291` 与实际 Thumb code 的存储操作、调用和条件相符。本批只受控调用第三至第六函数，未执行整个 dispatcher 或自然 scheduler。

8305 行：phase3 576（six y values × four signed corners × three coordOffsetY × four modes × two table values）、phase4 7680（eight y2 boundaries × five speeds，包括 synthetic -1 × three accumulators × two restore guards × four saved modes × four current modes × two table values）、phase5 4、phase6 45（nine signed shake amplitudes × five counters，包括 int16 边界）。每次加载同一原 Pallet state，再写私有 RAM 输入；ObjectEvent flags为synthetic 0xa5a5a5a5，其余task words sentinel。普通下降的自然 speed 是 1/2/4/8，额外边界不是正常玩家状态。

独立 Python 按原 C 与 Thumb 的 signed16 wrap 核对全部返回值、y2、ObjectEvent move/stop/landing/fixed/invisible flags、packed mode/table保存、priority byte不变、全部32bytes task data和 camera raw storage。phase3起始y2=-y+corner-offset；phase4速度1→2→4→8，y2≥-16恢复saved mode并清fixedPriority/触发move ground，y2≥0钳制0并置stop/landing flags；phase5禁用pan callback并初始化4/0、return TRUE；phase6每次翻转振幅、每4次算术减半、振幅0才进下一phase。SetCameraPanning原rawY包含基线32，不能直接把原存储值当显示晃动。

初探针PAN_X读错0x03000e80，独立审计在phase6发现原 setter结果不符；按原 ROM literal 修为0x03000e98重新采样。错误trace-before-pan-pointer-fix.csv只作诊断。最终 CPU 与 Python 审计全部通过，private ROM副本再次采样逐bytes等于固定fixture；ROM/state与其他两个保护存档hash均保持。

复采：`python3 firered/tools/compare/verify_fall_phase_rom.py --rom assets/recreation-oracle-resumed/rom.gba --state assets/recreation-oracle-resumed/states/pallet_outdoor.ss1 --output <new-directory>`。mGBA依赖默认 `/tmp/pokefirered-rom-tools/unpack/usr`，可用--mgba-root更改。

本轮不改 runtime，不运行无关 broad tests；previous 2420app/494data/Web结果仍覆盖未改runtime。完整原下降/晃屏任务、phase1/2/7、held-facing/天气/全camera与Sprite ownership以及自然剧情仍需接入和验证。已确认 live main session85383持续运行，不能因观察时间重启。


后续 Rust scalar 实现：`firered/crates/firered-data/src/fall_phase.rs`，逐8305原ROM输出通过；data全量495/0，Web check通过。证据 `assets/recreation-fall-phase-rom/rust-scalar-acceptance.json`。尚未接入游戏到达任务，既有原CPU receipt范围不变。


后续游戏任务已接入，完整范围/两种入口/检查结果见 [落洞任务接入](../regression-fall-task/README.md)。旧CPU与scalar receipt是历史证据，原范围不变。

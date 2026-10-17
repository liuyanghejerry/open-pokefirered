# VS SEEKER 原版角色动画时钟证据

原 ROM 的 AnimateSprite/StartSpriteAnim 在隔离 RAM sprite 上执行，共 8 组、960 个状态快照，覆盖男女步行/骑车，以及中途暂停。提取的两套 AnimCmd 与 BPRE v1.0 地址 0x083a2fa8/0x083a2fd8 逐字节一致。graphics→table 的绑定来自原数据提取；本探针不直接执行原 avatar graphics 选择。

trace.csv 是原 CPU 输出，不由 Rust 实现生成。phase0 是初态，phase1 是 StartSpriteAnim，后续是 AnimateSprite 或 pause 写操作。步行首次 ended 在 phase86（85 次 AnimateSprite），骑车在 phase90（89 次）。插入 17 次暂停调用及两次 pause 写操作后分别 phase105/109。男女相同。Rust 校验每个快照的 number/command/delay/loop/beginning/ended/paused/image/flip。

原 field_effect.c Task_FldEffUseVsSeeker 等 held movement 实际完成后恢复头像，再等待恢复朝向动作完成才移除 effect。Quest Log 记录里的 89 不是所有场景的 field effect 生命周期。本证据不覆盖自然任务调度、背包交接、HeldMovement 回调、蜂鸣和响应等待；这些仍待接入及验证。

重验命令（仓库根目录）：

```sh
python3 firered/tools/compare/verify_vs_seeker_animation_rom.py --rom assets/recreation-oracle-resumed/rom.gba --state assets/recreation-oracle-resumed/states/pallet_outdoor.ss1 --output assets/recreation-vs-seeker-animation-rom-verify
```

验证器只写指定 evidence 输出，不更新此目录固定轨迹；校验原 ROM/ss1 哈希及副本不变。

固定 trace SHA256：090dcc5e33108cefbbbe621b093bc74b09fc3d98528b52425d34c77b050bf435。

本轮同时修正 Game 的训练家身份来源：可见列表按当前对象模板顺序读取 normal/buried trainerType 和 script 指针，live NPC 仅提供实际对象/逻辑坐标；同编号再战状态传播读取所有当前模板，包括未 spawn 的实例。专项覆盖 mutable BEN script 改成 CALVIN、保留 cached BEN、两次原 RNG draw、未spawn传播与非trainer类型排除。现有原脚本指针库存以外的动态指针仍不支持。

原响应、未出现在画面中的实例传播目前仍在 use_vs_seeker 内即时发生；该修正只完成身份/模板读取，不代表 Task_VsSeeker_0..3 或 response/raised-hand movements 已复刻。无新增自然 Linux 视觉验收，本轮验证使用实际 Game 回归和独立原 CPU 动画证据。

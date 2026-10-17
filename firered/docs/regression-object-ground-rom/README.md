# 原版地面流程：触发、缓存、覆盖状态与过滤

美版 FireRed v1.0 BPRE，ROM SHA-1 `41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc`。
CPU 探针直接调用原函数，固定样本不能由复刻代码重新生成或覆盖。

- `phases.csv`：Spawn/Begin/Finish × 256 组控制位 × 4 组现场坐标，共 3072 条。
- `filters.csv`：256 组控制位 × Cover/Puddle，共 512 条，检查其他位保持。
- `covering.csv`：256 current × 5 previous × 16 covering 状态，共 20480 条。

原函数地址：Spawn `0x080687f0`，Begin `0x0806883c`，Finish `0x08068890`，
缓存采样 `0x08067c24`，Cover 过滤 `0x0806879c`，Puddle 过滤 `0x080687d4`。
阶段样本仅比较本组件的八个控制/覆盖标志（mask `0x003c003c`）与两字节缓存。
Reflection bit17 不在本组件范围。探针使用不可见 camera local127 抑制视觉创建，
但真实原版查询、缓存和清理仍执行；不能据此宣称完整地面效果渲染或调度一致。

核心时序：仅触发对应 ground pass 才采样两个地形字节。Spawn/Begin 消费 move，
清 disableCover；Finish 消费 stop，清 landingJump。Begin 的 cover 过滤清四类覆盖状态；
Finish 在 landingJump 时抑制 puddle。FireRed 的 short grass/deep sand/Pacifidlog
谓词始终 false；shallow water 要求两格均为 0x17，hot springs 要求两格均为 0x28。
重建 Sprite 只置 move 并清四个覆盖状态，保留 stop/disableCover/landingJump 和缓存。
Continue 后首次 callback 才进行 Spawn 采样。

Game 用固定 16-slot bank 保存真实组件，inactive 保留、reuse 本槽清、map reset 全清。
旧 elevation.behaviors 仅作为兼容镜像，由实际 ground pass 更新；旧存档缺少新 bank
时迁移既有镜像，未知历史保持默认。普通行走、held/script walk/jump、长跳中点、
free NPC 与 trainer sight walk 已接入；Surf/Waterfall special 和完整 native scheduler
仍需独立审查。新只读 `get_object_ground` 不消费 gate。

验证命令（输出写入临时目录，不修改固定 fixture）：

```sh
python3 firered/tools/compare/verify_object_ground_rom.py \
  --rom assets/recreation-oracle-resumed/rom.gba \
  --state assets/recreation-oracle-resumed/states/pallet_outdoor.ss1 \
  --output /tmp/firered-object-ground-verified
```

固定 SHA-256：

| 文件 | SHA-256 |
| --- | --- |
| phases.csv | 907b4e63c2ba31776b5026984406adf0d5a9810406419bcdce66fb7d21d6ee8d |
| filters.csv | a6b5cd45b22fd109400bc25b2d62c43603ad6359804bceaff2c761974a9f5d53 |
| covering.csv | 5ed4c53c08dd85523bc5fda92125b08f2e125efb03fbf196582ab183a22df2a7 |

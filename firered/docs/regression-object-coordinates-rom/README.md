# 原对象坐标三组 halfword 对照

本范围实现原生 initial/current/previous 三组 signed16 坐标（包含 MAP_OFFSET=7）与16个物理对象槽的持久状态。它是自然 Quest Log 的前置组件，尚未证明完整 ObjectEvent、Sprite/OAM 历史或自然录放完成。

## 原 CPU 证据

BPRE ROM SHA1：41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc。

ShiftObjectEventCoords 0x0805f700、SetObjectEventCoords 0x0805f710、ShiftStillObjectEventCoords 0x0805f818、UpdateObjectEventCoordsForCameraUpdate 0x0805f82c。

8个边界值：-32768/-32767/-8/-7/0/7/32760/32767。Shift和Set各4096记录，Still64记录，摄像机开关/active槽/平移组合4096记录，总12352。逐36字节比较，除坐标12字节外其余字段保持。摄像机关闭或inactive时不变；active时三组坐标都作signed16回绕减法。

固定 coordinates.csv SHA256：445edaea094d7b8a2c040b804b876a1c3964267628b7b64637b1372255c9e89d。

从原CPU受控调用采集，经独立算术逐记录审计、Rust逐全部原记录比较，以及 private ROM 复采验证。不是原自然调度全流程采样。

```sh
python3 firered/tools/compare/verify_object_coordinates_rom.py \
  --rom assets/recreation-oracle-resumed/rom.gba \
  --state assets/recreation-oracle-resumed/states/pallet_outdoor.ss1 \
  --output assets/recreation-object-coordinates-verified-final
```

## Runtime 与存档

- inactive/retired槽保留三组坐标，reuse仅初始化本槽，正常切图清全槽，重建Sprite不清坐标。
- Save严格16记录及signed16 pair，缺字段旧存档仅从已知逻辑状态迁移，不能恢复未知原始历史。
- Continue在地图回调前恢复坐标；原生current/initial决定实际精灵重建位置/home，previous决定实际地面回调的前一格。高程缓存直到真正Spawn回调再采样。
- 三类owner普通移动、长跳中点和结束、地图连接、setobjectxy、free NPC接入。转向按原FaceDirection作ShiftStill，不触发地面采样。
- 代欧奇希斯岩石开始即Shift到目标，像素随后插值；结束ShiftStill并请求Stop。更新存档模板不修改active对象initial/home。补冲浪上下水、攀瀑、门前步进等坐标入口。
- SS ANNE的Sprite x2偏移不更改原对象坐标。旧瞬移式cutscene fallback记录最终位置，仍不算完成原帧级动作流程。

## 验证与边界

Game专项覆盖三owner移动/跳跃/转向，retired/save/reuse/connection，previous格高程15抑制缓存写入，以及Birth Island实际岩石特效与中途Continue。

Linux私有存档副本：真实两步、两次台阶跳跃、16槽Continue与首回调保持，共11截图。debug placement和私有边界fixture明确保留，不当作从新游戏连续全剧情证据。

验收日志、最终源码哈希和保护资源哈希位于 assets/recreation-object-coordinates-*；完整结果以 acceptance.json 为准，运行中的验证不算通过。

剩余：其余flags/scalars、所有特殊动作/原调度路径、完整Sprite/OAM历史、自然Quest Log录制/Continue回顾，以及全新游戏全部主支线活动连续与全平台交付。

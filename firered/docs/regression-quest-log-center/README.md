# Quest Log：原版宝可梦中心治疗事件

2026-10-11，当前未提交工作树。完整复刻尚未完成。

原版 `data/scripts/pkmn_center_nurse.inc` 在治疗动画及
`HealPlayerParty` 之后调用 `SetUsedPkmnCenterQuestLogEvent`。
本轮将此前为空的 special 接入事件 11（无 payload）。不在通用治疗处
记录，以免把母亲治疗、团灭恢复等计为使用宝可梦中心。

`src/quest_log_events.c` 的原版策略是：没有正在录制的场景时，事件 11
不创建场景；已经录制时追加事件。同事件且同 action index 的连续通知
被抑制，之后另一次实际拜访推进 action index，仍须重新记录。
现有 writer / admission 保持这个策略，本轮没有改变数据格式。

## 验证

- 两项新增实际脚本测试通过：两次护士治疗分别记录 action index 3/5，
  同 index 重复通知不改变 bank；拒绝、普通治疗及空闲场景不写中心事件。
  核对 HP、PP、使用次数、保存及重新加载。
- 完整 app 测试：2436 通过、0 失败、11 忽略，213.01 秒。
  两项专项测试 0.62 秒。Web wasm32 编译通过，2.32 秒。
  data 未修改，沿用上一批 496 通过，未本轮重跑。
- Linux 两个独立目录复制自然 `m11_rival` 存档，队伍确实受伤。
  一个准备 Vermilion 首次到达场景，并实际步行进入中心；另一个直接
  准备中心空闲场景。都通过真实护士问答先拒绝、再治疗，菜单 SAVE，
  独立 `--load`，检查完整场景 bank 和 START/B 响应。
  前者记录一次事件 11，后者不启动场景；拒绝均不治疗、不记录。
  八张最终截图已目视检查。

证据位于根目录 `assets/recreation-quest-log-center/`，包含驱动、协议、
观察、私有菜单存档、截图、测试日志及 `acceptance.json`。
入口存档和 ROM / 原模拟器状态 / M36 / 原只读存档均核对哈希未改变。

初次专项测试的两次失败也保留：一处错误期待中心事件开启新场景，
另一处错误期待后一次拜访也被抑制。修正测试预期符合原版，未更改原版策略。

## 验证边界

Linux 使用准备地点，不能证明自然主线到枯叶或标题 Continue。
本轮没有新 ROM CPU trace、Web 实机或 localStorage 验证。
完整 Quest Log 事件、回放、最终还原、原版 callback/task 时序、
全部主线支线活动和所有 dotzuki 平台仍待完成。

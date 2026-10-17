# 已有训练师显示名称编辑

真实隔离 HTTP 服务与浏览器完成 YOUNGSTER_BEN 显示名称从 BEN 到 ALEX、保存和重新载入。ID 字段仍禁用，服务器保存后除 name 外的整个记录保持相同。列表与标题同步显示 ALEX；修复了最初截图中仍显示 BEN 的问题，最终截图已目视检查。无响应模拟，原项目哈希未变。

运行时隔离编译验证同批新建训练师和修改原有训练师名称，TrainerDb 按原 ID 读出 ALEX，队伍构建测试通过。这是实际数据层验证，尚未单独截图验证原有训练师的战斗开场名称。

后端同时覆盖 AI record.patch 改名、非法名称拒绝及 ID 变更拒绝。未在本次验证中重新调用真实模型。

## 战斗画面补充验收

`check_studio_dialogue_runtime.py --trainer-name` 保存对既有 YOUNGSTER_BEN 的 name 修改，并通过 NPC 剧情绑定发起真实战斗。保持原队伍和 ID。最终 `battle/battle.png` 已目视确认显示 “YOUNGSTER ALEX would like to battle!”；最初的截图过早、文字尚未出现，已延后到开场文字显示时重验。

完整战斗胜利后 defeated_trainers 仍记录 YOUNGSTER_BEN，重复交互进入 “Good battle.”，无重复挑战，角色可继续移动。原项目资源哈希未变。此测试执行明确构造的 record.patch 方案，不声称本次又运行了真实 Codex 模型。

# 原生招式动画编辑

真实隔离 Studio HTTP 服务中，浏览器选中 TACKLE，更换动画模板为 EMBER，资源预览显示火焰精灵，保存并重新载入。随后恢复 TACKLE 自身动画。读取接口确认除了 animation 外所有字段相同，原项目哈希未变，无响应模拟。browser/editor.png 已目视检查。

后端七项测试覆盖新招式、动画别名、整组保存失败回滚、原生动画恢复、源模板独立性与旧版本拒绝。原生源动画保留于 studio_sources，运行时仍读取 moves 表。

## 实际战斗

`check_studio_dialogue_runtime.py --native-move` 将原生 TACKLE 的动画改为 EMBER，保存后编译实际游戏。玩家在战斗中使用 TACKLE；检测到 gEmberSpriteTemplate 并截图，画面同时显示 “CHARIZARD used TACKLE!” 和火焰粒子。截图已目视检查，PP 从 35 降为 34。胜利、战后对话、恢复移动均通过；原项目资源哈希未变。

此处执行固定的 record.patch 方案，未在本轮单独调用真实 Codex 生成方案。

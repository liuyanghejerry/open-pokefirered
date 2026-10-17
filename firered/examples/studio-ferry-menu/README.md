# 渡轮共享菜单文案

在「渡轮菜单文案」中修改 OTHER／EXIT。AI 使用 record.patch ferry-menu:overview，path 为 other 或 exit。原生选项编号、翻页与取消语义保持不变，原文件目的地数组和来源说明保留。

证据：
- backend.log：字段保护、字体宽度、版本冲突、未保存上下文与后续失败回滚。
- ai/：真实 Codex 原始方案，原样保存至隔离数据。
- browser/：真实后端的整组应用／撤销／保存、手工撤销／重做／重载、超宽拒绝及修正。
- runtime-final/：编译原始 AI 方案，原作船员两页来回切换、退出／B取消、实际靠岸；自制船员共享退出文案、稳定目的地与控制释放。
- current-build/：当前本地试玩标题、FPS、键盘和刷新位置恢复。

首次 runtime/ 有一项验收错误地要求原作取消剧情结束后 VAR_RESULT 仍等于127；实际 EventScript_CancelSail 会用 specialvar IsPlayerLeftOfVermilionSailor 覆盖它。修正验收检查原脚本保存的目的地结果 VAR_0x8006=127、未航行、位置与控制权；最终证据使用 runtime-final/。

这项不代表完整原作船票／剧情分支或全游戏编辑能力已验收。纯草地自制港口是交通测试场景，不是美术交付。

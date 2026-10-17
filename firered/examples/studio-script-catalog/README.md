# 剧情指令目录补齐

编辑器原先只从导出剧情中的直接调用推导参数形式，遗漏了已在 supported 中声明、引擎也已实现的九条指令。本次增加受 supported 约束的已核对参数形式，结构表单和 AI 读取共用目录；不允许未支持指令绕过校验。

同时修复 setorcopyvar：立即数按值赋值，变量参数按变量值复制。copyvar 保持原变量复制行为。

证据：

- backend.log：9项剧情结构测试。目录与当前151条声明支持指令完全对应；新增九条形式及错误参数数量、未知引擎指令拒绝、跳转引用和原有剧情编辑流程检查。
- ai/result.json、ai/report.json：真实 Codex 创建地图、地图入场剧情及NPC剧情并绑定，共五项操作；包含全部九条遗漏指令。未经改写保存到隔离资源，正式资源哈希未变。
- browser/report.json、script-editor.png：手动创建、流程结构编辑、引用保护，九条指令均可选；checkflag 保存后刷新仍保留。
- runtime/report.json、test.log：AI原方案在隔离资源保存后编译，两项实际游戏测试，覆盖立即数与变量赋值、大于调用／跳转、标记真／假、金钱奖励、统计读取、变量等待、淡出／淡入、NPC替换队伍招式及隔离文件存档保持。
- current-build/report.json：当前本地构建的浏览器试玩、刷新原地恢复和FireRed启动。

browser.log 是首次夹具未等待异步记录加载完成的失败日志；browser-verified.log 与 browser/report.json 为最终证据。

仅九条遗漏指令的这组参数和执行路径经过本次运行验证，不代表所有151条指令、任意special函数或所有原作剧情已完整重演。当时金额大于65535的通用剧情参数仍由u16解析；后续修复及独立运行证据见 ../studio-script-money/。本次运行使用1000奖励。

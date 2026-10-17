# 落地条件回调与预览入口等待

修复两处实际问题：
- enter_map在落地回调执行后清理dialogue，关闭刚创建的对话。现在进入地图时先清理旧对话，然后执行回调。
- ScenePreview直接覆盖初始化回调的script_run。现在等待当前回调及其保留的续程结束，才启动显式预览入口，并在启动时重新解析NPC。pending入口尚未启动时不报告finished。

`conditional_arrival_callback_preserves_dialogue_and_first_variable_match` 在修复前分别复现这两处失败（dialogue-before.log / entry-before.log），修复后覆盖：无条件匹配、变量对变量比较、第一行优先、对话等待、延迟、释放控制、再进入不重复、显式预览入口等待初始化。77项完整场景测试通过（regression.log）。

WASM已重建。`test_studio_map_arrival_dialogue_browser.cjs` 在前一份AI测试房间上人工添加文本/落地脚本/绑定，不声称新回调由AI生成。实际浏览器确认：第181帧仍显示ARRIVAL CALLBACK对话，ENTER为1；A确认、delay完成后ENTER为2，DONE为true、dialogue与script_locked为false。0内容保存请求。waiting.png和finished.png已目视检查。

范围限制：此项处理有条件的落地回调与显式预览入口。四个立即回调之间的等待调度、等待过程中换图/战斗/旧NPC失效组合，尚未完整实现与验收，不能把此证据扩大成全部地图生命周期完成。

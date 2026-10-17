# SUMMARY 成员切换回调（2026-10-14）

本次范围是双打强制换人界面中的 SUMMARY 成员浏览。接受上下键后按原 Task_PokeSum_SwitchDisplayedPokemon 逐回调停止旧鸣叫、移除画像、读取新成员、清窗口、复制新文字，最后重建画像并播放新鸣叫。切换期间不接收退出或再次切换；浏览本身不播放 SE_SELECT。弱状态使用 weak cry，蛋不播放鸣叫；退出仍返回最后查看成员的操作窗。

原 SeekToNextMon 创建同优先级任务；task.c 的任务链在当前任务之后执行新任务，因此停止旧鸣叫发生在接受方向键的同一帧。case11 保留 link busy 等待。原完整切换函数用资源、打印、VRAM 叶函数桩编译为 host C，正常/蛋及 0–2 次 busy 共 84 行参考，逐行比较步骤与事件。TryPlayMonCry 调用位不代表蛋实际发声，蛋静音由控制器专项验证。

渲染复用现有 SUMMARY 文字和背景组件，分别验证旧文字无画像、清窗口、新文字无画像、新画像四阶段。中间帧没有独立原机 VRAM/palette 对照；画像动作、完整资源调度及其他 SUMMARY 细节不属于本次完成声明。

验证证据位于 assets/recreation-summary-member-switch/：原文和 oracle、专项/全量日志、源码初末 hash、阶段差异、原生协议与截图、acceptance.json。全量 2746 passed / 0 failed / 11 ignored；Linux 构建及 Web wasm 检查均 exit 0。原生验证结果另由 acceptance.json 记录，截图来自 Linux 进程 framebuffer，不是原 ROM 或宿主窗口截图。

最终原生脚本 exit 0：真实 Route12 强制换人中 RATICATE→PIDGEY→RATICATE 的两次停止和两次 normal/pan0 新鸣叫通过断言，无 SE_SELECT。五张中间/完成画面已目视；继续换人、获胜、回到 overworld 保存成功，源存档 SHA 未变。最终保存队伍 HP：[['CHARIZARD', 0], ['ODDISH', 44], ['RATICATE', 45], ['PIDGEY', 20], ['HORSEA', 18]]。

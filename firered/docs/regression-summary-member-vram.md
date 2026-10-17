# SUMMARY 切换的窗口上传边界（2026-10-14）

上一版成员切换把 case3 的 WRAM tilemap 清空直接呈现为可见空白，导致 case3–9 中间帧露出洋红色标题条。原 FillBgTilemapBufferRect_Palette0 只修改内存；case8 正文打印使用 TEXT_SKIP_DRAW，也只写入窗口像素缓冲。现在提交前保留原窗口内容。

原 case9 的标题与控制文字使用速度0，打印后上传窗口；普通成员的等级和昵称先用 TEXT_SKIP_DRAW 绘制，再由速度0的性别打印上传整窗（无性别也经过此调用）。因此普通成员在 case9 后显示新标题、等级、昵称及旧正文。蛋不经过性别打印，仍保留旧等级/昵称至 case10。case10 提交正文及背景地图，case11 重建画像并发鸣叫。

同时纠正蛋的等级/昵称：PrintMonLevelNickOnWindow2 的参数 str 从未使用，蛋分支只是清空窗口。现有 “No data” 字样不符合原函数，已移除。

专项以实际 framebuffer 检查 case1 后旧画面在后续内存写入阶段保持不变、提前上传标题时正文仍旧、提交后正文正确及蛋空栏；原生验证另外采集旧文字、内存清空后仍旧文字、先换标题、正文提交和重建画像。原源函数及 hash、源码差异、测试和进程终态、私有存档协议位于 assets/recreation-summary-member-vram/。

本次实现遵循正常 DMA 队列及时提交的窗口边界。原 VBlank DMA 的门限/积压、闪光 BG 调色板在 case3 的提前变化及蛋页签仍需另行完善；以上不是原 ARM/GPU 每帧画面的全面证明。

最终全量 2747 passed / 0 failed / 11 ignored，测试进程 236.46s；Linux/Web/native 全部 exit 0，源码初末/当前 hash 与运行二进制严格一致。真实 Route12 私有副本的两张旧窗口截图逐字节一致，六张 native 成员帧已目视。完成训练家战斗返回 overworld 保存，源存档未改；最终队伍 HP [['CHARIZARD', 0], ['ODDISH', 44], ['RATICATE', 45], ['PIDGEY', 20], ['HORSEA', 18]]。首次专项编译的坐标推断错误记录已保留。

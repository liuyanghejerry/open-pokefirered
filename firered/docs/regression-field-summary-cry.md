# 场外 SUMMARY 蛋静音与原鸣叫模式（2026-10-14）

场外 MonMenu 确认 SUMMARY 原先对所有成员立即调用 cry，导致蛋发出底层 HORSEA 的普通鸣叫。现在通过共享 summary_mode 先过滤普通蛋和显式 bad-egg 标记；模式选择与双打 SUMMARY、进化选招 SUMMARY 共用，正常成员仍保持 pan0。

共享 should_play_normal 原先以 hp*2>maxHP 判断，错把51/100等整数血条仍为黄色的成员当成普通鸣叫。原 ShouldPlayNormalMonCry 根据 GetHPBarLevel 的48像素整数结果，fraction>24才绿色；51/100、52/100均弱，53/100普通，92/180、93/180弱，94/180普通。HP==maxHP原为FULL。异常状态只看 STATUS1_ANY|TOXIC_COUNTER（0xFFF）；当前 typed 状态中的 None、零睡眠计数及挥发性的 Confusion 不应当作异常。

从原 ShouldPlayNormalMonCry/GetHPBarLevel/GetScaledHPFraction 全函数产生的14210行host C参考逐项比较，覆盖11种maxHP、每一合法HP值和若干原status值。新增typed adapter/egg静音回归；既有双打淡入与首次鸣叫用53/100普通、52/100弱的正确夹具。单打放球和双打放球接入相同major status判断。另核对原野生滑入和孵化动画直接调用PlayCry_Normal，保持这些入口无条件普通，避免将新的HP规则误用于原本不走Should的调用。

原调用链审查也证实场外 SUMMARY 目前未接入完整setup/fade、PLAYCRY callback输入门和成员切换任务。当前确认帧仍直接播放非蛋鸣叫；本次只修正是否发声、模式规则及调用入口，不声称已完成场外生命周期或原逐帧时机。双打现有setup/淡入/成员切换回调继续使用共享规则。

最终验证与源码hash、原函数材料、模式参考、私有Linux事件/截图在 assets/recreation-field-summary-cry/。原生场外覆盖蛋/坏蛋静音、实际CHARIZARD原max180的92弱与94普通、Some(None)普通、Poison弱及Confusion普通；由实际事件派发证明输入走到对应声音请求，不冒充扬声器听感或原ARM音频执行。私有副本保存，原用户存档保持不变。最终检查结果见 acceptance.json。

最终 data 511 passed / 0 failed / 0 ignored（测试3.65s，监督3.89s），app 2749 passed / 0 failed / 11 ignored（测试248.45s，监督282.52s）；Linux build 与 Web wasm check 实际 exit0，47个源码/素材/夹具路径验证前后及当前hash一致。14210行host C参考编译和运行均exit0，CSV与进入回归的fixture逐字节相等。

七个Linux场外私有变体均通过：egg/bad-egg为0次cry；92/180与Poison各一次weak，94/180、Some(None)、Confusion(3)各一次normal，均CHARIZARD、pan0。非蛋选择及鸣叫同为frame275，蛋选择frame327，明确保留确认帧发声的现状，不将其认作原PLAYCRY回调时机。七张INFO画面已目视，30空闲帧后截图逐字节稳定；HP/状态/声音依据state、保存及SFX事件核对，INFO图不单独证明这些值。退出至overworld、保存后相关元数据均保留，源存档SHA256 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未改。实际driver exit0（61.62s）；七个应用由验收清理主动SIGTERM，实际终态-15且已reaped，不伪称应用自然exit0。

bad-egg夹具仍显示EGG而非BAD EGG，本次只认证显式标记静音，未认证其名称/画像或GBA checksum处理。typed状态也不承载任意原0xFFF原始位组合/单独toxic counter；原位掩码只在host C参考中核对。原调用链审计文件描述修正前逻辑，保留为历史证据。本小部分至此收尾，完整复刻仍未完成。

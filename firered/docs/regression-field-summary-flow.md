# 场外 SUMMARY 进入、浏览与返回回调（2026-10-14）

正常场外 party 的 SUMMARY 原先确认即切页面并鸣叫、没有 loader/fade，不能上下浏览，B/START直接返回裸party。现 StartMenu 有独立场外流程，复用原函数对应的 SummarySetup、MemberSwitch、BG/OBJ PaletteFade 与 SUMMARY renderer。移除确认帧cry：原 party Close(-2)→独立 Show callback→Setup→Run/PLAYCRY，inactive callback发normal/weak（蛋静音）后整帧return，次callback才处理输入。Info A有SE_SELECT并开始退出，B无SE，START不处理；MovesInfo B先放下拾取，再返回Moves，仍由单独页面处理。

上下按真实party索引不循环，Info含蛋，其余页跳蛋；接受同帧新priority0任务执行StopCryAndClear，随后按原member任务逐回调读取成员、上传header/body、重建画像并发新cry，Done前锁输入，不额外SE_SELECT。页内翻页继续使用已有renderer；完整Moves↔MovesInfo任务动画/全部window上传与画像动作仍待对齐，本次不将生命周期验收扩大为整体SUMMARY逐像素/逐帧完成。

退出从下一callback开始普通0→16 fade，link-delay场外空等callback后等待inactive，原destroy时条件stop/clear；独立Return callback→PartyLoad while常驻资源路径→-2淡入→首次Party Update创建最后浏览成员的动作popup（无需fade门、无SE）→Handler在inactive同callback接输入。popup光标重新0 SUMMARY；加载重建图标age0，首次Update age1，恢复输入不重复复位。Game外层SELECT仅在没有菜单时触发注册道具/OSD，不能在加载、淡入或摘要浏览中替换菜单。

原完整party/SUMMARY/task/palette函数在host C执行，资源/GPU/输入/cry playing叶桩范围详见 assets/recreation-field-summary-flow/oracle/audit.md。原CSV保留link-active Case4，本次只直接比较场外Case0及独立正常/蛋/无效保留slot Case1–3的180个callback_end；不称全部271行/联机完成。初版参考把BlendPalettes当noop，漏记ShowPartyMenu stage21全palette预黑，独立return的OBJ列只记录normalfade访问，不代表画面显示；已据原完整BlendPalettes修正参考，相关失败与撤销的继承bank试验保留，不能作为最终成功证据。

专项覆盖控制流参考、四种首cry/蛋输入门、成员跳蛋与边界/新cry、MovesInfo B、Game注册目标药剂输入保护。原生使用同一Linux构建和私有v57变体，从START/party实际进入，逐callback记录入口/黑屏/淡入/成员文字与画像/退出/最后成员popup并保存。截图为实际native进程framebuffer，非原ROM或宿主OS/GPU；鸣叫为SFX事件派发，非扬声器听感。原存档不改。最终测试/构建、源码及二进制hash和native结果见 assets/recreation-field-summary-flow/acceptance.json。

调试接口新增summary_page/summary_flow/detail/fade四个观测字段。旧golden_smoke只覆盖79条walking/root/dialogue记录，其中46条root菜单快照缺字段，导致全量2753 passed/1 failed；只追加Info/null/null/null，删除新增四键即与每条旧JSON严格相同，原帧号、状态、RNG、事件和fb hash保留，非菜单行逐字节未改，sight基线未改。原golden独立回归通过，再复检完整应用。第一次监督进程中途终止（工具终态143，未取得app测试return code），确认监督/cargo/test进程已消失后才继续，部分日志保留，不冒充成功或超时后盲目重启；重验只执行未完成/失败的app和Web，已通过且源码匹配的data/Linux/native记录保留。

四场Linux私有存档均通过限定流程，八次实际成员切换；普通/弱入口确认到首cry为74callback，蛋71callback且无cry。正常进入RATICATE一次normal、CHARIZARD92/180一次weak；Info普通→蛋→普通与Skills/Moves跳中间/末尾蛋、边界不循环、member上传区域及无SE均通过。退出CHARIZARD仍发声时poll-stop started=true，其余自然结束/蛋started=false只clear；返回slot0/3/3/4、popup cursor0、party_age15（loader归零后新动画钟）。实际driver exit0（217.21s）；四个game验收后主动SIGTERM实际-15/reaped，私有party元数据及bag保持，源存档SHA256 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未改。122张native画面通过九张不缩放联系图全目视，七张member commit原图另细看；Root也复核九张shared renderer合成图及全部九张联系图。

原生另明确发现egg-entry动作popup仍有SURF/ITEM；原ACTIONS_SWITCH只SUMMARY/SWITCH/CANCEL。已记录为后续修复，不认证一般动作菜单完整复刻。显式坏蛋视图下一项审计指出原名`Bad EGG`、强制egg/LongTime/DayCare，见bad-egg-next-audit.md，本轮未实现。完整故事、活动、其他游戏机制与平台验收继续，完整复刻未完成。

最终app 2754 passed / 0 failed / 11 ignored（测试267.83s，监督268.14s），data 511 / 0 / 0（3.38s）；Linux build监督11.39s、Web wasm check 7.84s，均实际exit0。50个生产源码/素材/夹具路径及test-only smoke golden的独立初末/当前hash一致，运行binary SHA256 107287b4798a9a8ac4f9b669d43b6669b5ecdee3ba822576d5174962c5ce9745保持。验收清单已生成，本次生命周期部分收尾，完整复刻目标继续。

后续getter审计进一步确认正常蛋名字也必须修：原CreateEgg/Daycare保存rawタマゴ和language1合理，GetBoxMonData MON_DATA_NICKNAME在语言分支前把正常egg输出覆盖为英文EGG；任意英文蛋昵称也一样。当前直接display_name未实现此覆盖，私有EGG昵称夹具掩盖真实gift/daycare显示缺口。下一SUMMARY adapter应bad→Bad EGG、egg→EGG、normal沿现名称，保留存档raw nickname/language，不把转译错误解决为改写存档。证据同bad-egg-next-audit.md，本轮仅审计、未实现。

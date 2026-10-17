# 双子岛真实入场、冲流脚本与森林中毒驱动修正

2026-10-11。范围与最终结果见 `assets/recreation-fresh-main-20261011/acceptance-seafoam-current.json`。

B3F→B4F 有普通楼梯，不能仅凭来源地图设置 `VAR_MAP_SCENE_SEAFOAM_ISLANDS_B4F=1`。原 `SeafoamIslands_B3F_EventScript_EnterByFalling` 才在冲流路线中设置该状态；删除切图强制写入。原 `FallWarpEffect_7` 在落地位置为双子岛水面时设置 `VAR_TEMP_1=1` 并请求冲浪，现接入已有落洞结束点。原 `ForcePlayerToStartSurfing` 请求冲浪状态；原 `SeafoamIslandsB4F_CurrentDumpsPlayerOnLand` 调用向北的 `CreateStopSurfingTask`，现共用已有跳跃/角色绘制/落地回调，并清除 saved music。角色地图初始化移到 OnWarp 回调之前，普通水面行走不再误用 Seafoam 初始 on-foot 规则取消已有冲浪。普通楼梯仍在陆地、scene0；真实 B2F 洞口进入 B3F，再经原脚本进入 B4F(27,21)、走三步到(27,18)并清scene。

两个 missing special 加入运行时和 extractor。隔离生成检查只改变 B4F_OnWarp / B4F_OnFrame 两个脚本的 runnable 状态；其他四个生成文件不变，最终 extractor --check 通过。九个专项覆盖普通楼梯、直接原冲流脚本、真实洞口完整触发链、B4F落洞后的上岸跳跃；最终 full app2420/0/11ignore、data494/0、Web通过。

Linux私有副本验收：楼梯输入到 B4F(15,9)保持 on-foot/scene0；真实 B2F hole 输入，800观察帧、20状态变化到 B4F(27,18)surf、API save scene0、START/B恢复；均不直接设置剧情变量或启动脚本。七张截图已查看，另含 prepared 场地中毒驱动回归。准备位置使用 debug warp，不能声称全新游戏自然走到双子岛。落洞动画仍是现有 fade 模型，原完整下降与晃屏任务、完整 raw Avatar/OBJ/OAM/调度及 Quest Log playback 均未证明或未完成。

森林连续驱动第一次实际到了 L10 和森林，随后 FieldPoison 弹出晕倒文本。`Game.settle_whiteout` 在 pending 分支只等待，没有按 A，形成卡住。保存 `forest-poison-stall.json` 与完整旧 protocol，明确确认原因后 SIGINT 已知 Python PID213849；旧 handle89097 exit130，未拿 timeout 当终止依据。修正 pending+dlg 的 A 确认，prepared one-HP poison/private-copy 回归正常回家由妈妈治疗，未 debug heal。新的真实主线从原 m05 存档重新运行，handle85383，输出 forest-brock-fixed-driver；验收尚未完成，不能宣称森林或小刚通过。

前一批开局证据保留原 source hash。新的主线启动源码/二进制/存档 hash 见 `forest-brock-fixed-driver-launch.json`。原 ROM/state/M36/readonly save 与 m05 原件保持。无提交、部署。下一步持续观察这一具体 handle，处理真实流程缺口；不得因等待时间重启驱动。

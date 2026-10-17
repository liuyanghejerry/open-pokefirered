# 动画任务优先级与共享 BG 调色写入

2026-10-12，证据 assets/recreation-animation-task-order/。原task.c InsertTask把较小priority放前，同priority按创建顺序追加；销毁后重用低task id不改变新任务插在同优先级尾部。RunTasks沿prev/next链执行。原Task_InitUpdateMonBg priority10，可能位于priority2/5调色之后、priority20调色之前。之前port忽略createvisualtask priority并在所有任务前拷贝BG palette，低priority数字任务的颜色会多滞后一callback，也无法正确处理同盘后写覆盖。

LiveTask记录priority/创建serial，MonBgCopy follow任务记录同一serial域；tick_tasks把两类节点按(priority,serial)一同执行。Frame传输仍先快照上一回调数据。BGcopy回调把源OBJ palette写入共享BG palette array，普通BG blend写入同一bank，最后写入者胜；下一copy可覆盖已经结束的调色任务最终颜色，不能用.or(copy.palette)把旧色粘住。MoveBattlerSpriteToBG初始用unfaded palette；正常任务下一callback才同步faded OBJ，static无同步任务。绘制使用共享BG bank，未改变HP/PP/RNG控制器。

4新tests：四actor的不同优先级与相同priority顺序12case；Green priority2→copy10→Red20保证OBJ红而BG先绿、下一copy变红；同priority的copy-before/after按创建顺序；BG Blue20覆盖copyGreen后下一callback被copy还原；initial unblended与static无同步任务。既有normal monbg palette滞后/64roles mapping测试仍通过。focused-monbg5通过0失败0.01s（含2旧tests），priority1通过0失败0.00s。

进一步直接编译原task.c和原task.h（未改源）到host探针，仅global.h用标量类型/COMMON_DATA/memset stub。8case核对priority逆序、顺序、equal、copy_between、copy_after/before_equal、BG overwrite、task id复用后AEF创建顺序；全部通过。保存源hash、results.csv、probe/global.h/compile.log和acceptance。该oracle验证原C链表执行语义；未运行ARM CPU、未证明GBA ABI/显示帧/任务容量。

尚未验收：PaletteFade单例每bank更新与task/sprite写入的真正覆盖时刻、全部Exclude/Particle颜色任务、native任务槽不足及回调创建/销毁其他任务、静态/Transform特殊资源、monbg priority变体与完整GPU图像。完整剧情/活动/所有Dotzuki平台goal未收缩，无提交/发布/原档修改。

完整监督1833211/子1833212 exit0：2620通过/0失败/11忽略195.30s（监督195.58s），九源码hash一致；Linux build16.43s/Web wasm check20.90s完成。

Native两份独立v57经正常Route14 Twins菜单：RolePlay705callbacks/144movie、39轮廓frames，全部PNG与上一验收阶段已目视PNG逐字节一致；SkillSwap788callbacks/191movie，两方向各12原orb生成，3段orb画面及success/cure/icon共6PNG实际查看。两场success/cure各65typed，HP177/47/partnerPP40保持、Burn只在取得WaterVeil且文字等待完成后发布图标清除。原checkpoint hash9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，binary d159217a0dc7c984ff4340fb73db50b44cd0a2edaf62c9bd254012c45457e99e，两driver/native均退出。受控队伍/能力/状态/速度非自然取得、非完整原CPU framebuffer证据。

原task.c/task.h bytes再次与reference逐字节核对，host oracle8cases已通过；4新增排序/写入测试及其原C语义证据已保存。原native task编号分配/资源不足/子callback动态task改变链表未覆盖；完整复刻目标仍继续。

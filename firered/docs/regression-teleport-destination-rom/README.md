# TELEPORT最后治疗点与倒下室内复归点

原SetLastHealLocationWarp(0x080554cc)按20行sHealLocations写城市/道路室外lastHealLocation。SetWarpDestinationToLastHealLocation(0x080554a4)直接复制它作为TELEPORT终点；白屏倒下另经Overworld_SetWhiteoutRespawnPoint(0x080554bc)映射室内护士/MOM位置。不能把两者混用。例如CERULEAN为城市(22,20)，whiteout为中心1F(7,4)；PALLET为镇(6,8)，whiteout为家1F(8,5)。

Game现使用独立持久的八字节native lastHealLocation，读取时不重算坐标；仅缺字段的legacy save在Continue时由已知center/outdoor身份迁移一次。详见[native last-heal storage](../regression-last-heal-warp-rom/README.md)。本20点fixture证明setter所写室外坐标与whiteout室内坐标的区别，不扩展为全部warp生命周期证明。

原CPU从同一Pallet outdoor state逐20 id恢复，调用SetLastHealLocationWarp -> SetWarpDestinationToLastHealLocation，记录map group/num/warpId/x/y，再调用whiteout setter记录其不同的室内终点。IRQ只在受控调用内屏蔽，不patch原ROM、不写源存档。20条trace.csv SHA2561496d2a3135fa6fff0763e19e7b44fe7300df4429058b2bafa36a58021e96d39；室外坐标另逐原decomp heal_locations.json核对。Rust比较20行室外/室内map数字身份与坐标，再执行40次两类legacy身份的实际field-move方法，检查pending choice终点、保留whiteout字段；继续读档/缺失身份专项与原完整菜单问句/YES/ShowMon回归检查真实landing city(22,20)。

verify_teleport_destination_rom.py从private-ROM复采，要求不可变fixture字节和源ROM/state保护哈希一致。原CPU仅证明上述受控warp setters，不是完整自然TELEPORT scheduler。

旋转/升空/音乐与淡出门控/隐藏/下降/恢复控制已接入Game，见[TELEPORT runtime task](../regression-teleport-task/README.md)。原phase3048与arrival初始化764组件已被实际任务使用；完整native scheduler、通用weather/music/Sprite生命周期、自然QuestLog和全剧情/全平台仍待。


截图另发现TELEPORT/DIG helper字符串的实际LF被GameText当作源空白，问句城市行被截掉。两个field-move ask适配器现转换为GameText的escaped native newline marker；不改其他ask。20点实际field-move断言生成两行，原完整DIG菜单案例也断言两行。问句/城市/YES选项最终PNG检查属于本范围，整段TELEPORT运行任务已另行接入，验收边界见runtime task文档。

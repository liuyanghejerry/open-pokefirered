# TELEPORT 原任务阶段的 scalar 对照

本模块提供原任务scalar算法。Game已接入party TELEPORT旋转/升空/等待/隐藏下降/恢复控制，运行范围与最终验证见[TELEPORT runtime task](../regression-teleport-task/README.md)。DIG与ESCAPE ROPE的不同原任务仍待；不能把scalar对照扩展为完整原scheduler等价。

## 原 ROM 函数与样本

原BPRE Task2 departure spin 0x08085bd0、Task3 departure rise 0x08085c60；arrival descent 0x08085e98、arrival finish spin 0x08085f9c。通过原ROM数组0x083cc0f8/0x083cc110和函数反汇编核对，不依赖重编译decomp地址。

受控原CPU输入：四个原朝向×四subsprite模式×departure/arrival，共32组。Departure用y=64/y2=0及Task1之后data；Arrival用y=64/y2=-160及Task1之后data。每次调用原函数，捕获全部16个signed16 task数据，以及朝向、y/y2、priority/subsprite、ground-move及task active。IRQ仅调用期间屏蔽；没有patch ROM、自然剧情或任务调度注入证明。

Departure每组57帧旋转+33帧升空，共16×90=1440条；Arrival共1608条。总3048条，先用独立Python按原源码算术审计，再固定不可变fixture并逐条Rust比较。CSV SHA256：6c8a670cfbefe3190d31dd27650bf424c9f1bdd897200217a1030802da4fb230。

原arrival finish比较task[14]（saved subspriteMode）与朝向，并非task[15] original facing。保留这个原规则。受控mode0在180次调用仍active，不声称这是正常地图玩家必然遇到的情况；mode3也是边界输入。

验证器每次从private ROM副本受控复采，检查原ROM/state保护哈希和fixture字节；最终复采与固定CSV一致。Rust比全部32任务字节及七个scalar输出，不把它扩展为所有ObjectEvent/Sprite字节或自然scheduler等价。

## 已实现与仍欠

PhaseState实现departure旋转/升空、arrival下降减速/地面恢复/结束旋转，并输出声音/淡出/恢复/结束信号。Game已接入Task1锁输入/冻结、ObjectEventTurn face动画、SUNNY weather状态与音乐/fade等待、map load和实际Sprite偏移及自然party流程；完整原CameraObject/Sprite生命周期、通用weather/music/native scheduler仍待，以及EscapeRope的另一套spin/held序列。不能用视觉隐藏推断ObjectEvent标志。

另修Game的Deoxys rock burst在第122帧写独立native invisible，保存/Continue和retired保持；这一修改是实际runtime，不与本TELEPORT scalar对照混称。


## 到达Task1和天气门控补充

新增arrival_waiting与step_arrival_initialization，实现原ROM0x08085e0c的scalar初始化。天气门控0x0807aa70仅检查weather palProcessingState != 1，与gPaletteFade.active独立。等待时不动data/y2，不发显露/音效信号；通过时y2=-(y-signed cornerY+cameraOffsetY)，写data0/1/2/14/15，发show_player/rise_sound。Game负责实际隐藏标志和音频，Game已使用本初始化kernel；普通20个治疗点SUNNY更新已接，通用天气仍待。

initialization.csv共764条：天气0..3×四朝向×四subsprite×八组signed几何512条，其他252天气字节各一条；含signed8 corner与signed16溢出边界。对照全部32task字节、y2、invisible与天气predicate。独立源码算术先审计，再冻结fixture；SHA256 63babd93f2bfd21ed25ec52e219dc7e912b3081d902bf19b1a7a69c9ac00ce18。verify_teleport_initialization_rom.py从private-ROM复采并检查不可变CSV/源ROM/state及独立算术。IRQ屏蔽的受控调用不证明自然天气进度、音效输出、相机任务或scheduler。

原BGMusicStopped由IsNotWaitingForBGMStop检查map music state是否5/6/7；不能拿music_playing作为切图条件，持续播放且没有过渡任务也可返回TRUE。Game已接state5停止等待；其他音乐状态及完整track/fanfare生命周期仍待。

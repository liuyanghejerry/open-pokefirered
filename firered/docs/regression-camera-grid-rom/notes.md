# 原版镜头网格受控 CPU 时间线

BPRE rev0 SHA1：41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc。
检查点 pallet_outdoor.ss1 SHA256：
c70a871c8444527dd7c01e77937b7691b37a0196427d34f6e3768a67b14bd00b。

探针加载检查点，识别唯一初始化的 gFieldCamera（0x03005050）；
原生 callback=0x0805AB31，隐形跟随精灵2、玩家精灵0、NPC精灵1。
冻结NPC的普通AI，并在每帧前改变被跟随精灵的主x/y坐标。第33/42
帧改变原生隐形跟随精灵的data[0]及请求data[1]=0，让未修改的原版
CameraObject_0在精灵回调阶段重建位置基线。之后原版CameraUpdate
读取data[2/3]，实际CPU执行网格与余数更新。

这是受控RAM/精灵像素流，不是普通按键走路、正常剧情相机生成、
原版special函数调用或全部Task/Sprite相位验证。ROM没有补丁；
原ROM、检查点及用户Flash均不修改，运行使用临时ROM副本。

时间线含初始帧及52个更新帧，共53行。固定CSV摘要：
fdfd44aa22a87206a6e2fefbd0adc01bbbe551aff96f126f2d230bd16f907272。

* 初始网格(6,8)。右1像素8帧再左8帧，网格返回(6,8)。
* 下1像素8帧再上8帧，网格变为(5,9)，不是(6,8)：原版Y余数
  返回边界的分支写deltaX。源码field_camera.c CameraUpdate中
  的这处行为由实际CPU记录确认；不可为了直觉上的正确而改成Y。
* 第33帧切换到偏移64/32像素的NPC，速度零、网格仍(5,9)。
* 第41帧网格(6,8)，余数(8,-8)。第42帧切回玩家仍保持这两项，
  不因新精灵相距较远而平移网格，也不清掉非零余数。
* 第46帧水平返回边界后网格(5,8)，余数(0,-8)；第50帧垂直
  返回边界再次改变X到(6,8)，余数归零；51/52帧静止无变化。

验证器检查ROM/检查点摘要、每帧请求与实际速度、独立边界期望、
所有53行固定样本一致；显式--record-fixture只初建且拒绝覆盖。

```sh
LD_LIBRARY_PATH=/tmp/pokefirered-rom-tools/unpack/usr/lib/x86_64-linux-gnu \
python3 tools/compare/verify_camera_grid_rom.py \
  --rom ../assets/recreation-oracle-resumed/rom.gba \
  --state ../assets/recreation-oracle-resumed/states/pallet_outdoor.ss1 \
  --output ../assets/recreation-camera-grid-native-verification
```

firered-data::field_camera::CameraGrid按原生主精灵短整型坐标采样，
保留独立短整型网格位置、signed i32余数、跟随基线；follow只重设
基线，set_position供地图连接换网格位置，二者不清余数。模型保留
原版Y返回边界写X的分支，以及C除法向零截断的负余数。Rust用例
逐行比较CPU的速度、网格、余数及tile delta，另查短整型回绕。

该模型尚未接入FireRedGame。接入时须在原生隐形helper的Sprite
采样阶段执行；新相机对象Sprite可能位于helper之后，不能直接把
整帧最终位置作为同帧读取结果。还须接独立渲染像素偏移、普通
玩家/相机跟随、地图连接坐标变换、SB1镜头位置和保存视窗；不能
用本模型测试通过代表运行时镜头已对齐或全部游戏已复刻。


## 原版对象移动中的精灵采样顺序（2026-10-09）

新增camera_follow_order_probe.lua从同一检查点仅设置VAR4050=2，
让原版OnFrame脚本真实创建博士并运行已有ScriptMovement和held
Sprite回调。对象槽3对应新精灵槽4，隐形helper在精灵槽2。
第3帧开始前请求helper初始化并跟随即将由原版创建的博士精灵。
没有注入动作字节、脚本、对象创建记录或修改ROM。

late案例保留精灵4。early案例在第3帧移动后将原版已存在的68字节
博士精灵完整迁到精灵槽1，令旧占用对象失活、原精灵槽4不再inUse，
更新博士spriteId和helper目标，保留helper已采样位置。此处是受控
RAM搬迁，不是原版分配/销毁函数调用或正常剧情状态；不重建博士
对象，也不改移动脚本、held动作或动画计数。

两组各248行（第3..250帧），验证器逐行确认博士的像素位置、
currentCoords及heldFinished仍与前轮原生博士时间线完全相同。
只有helper在Sprite pass中的相对位置改变：

* late：helper2读精灵4上一帧位置。第3帧博士已经左移1像素，
  helper仍读(248,224)，CameraUpdate速度0；第4帧速度(-1,0)。
* early：第4帧helper2读已经执行过回调的精灵1本帧位置；速度
  (-2,0)同时捕获尚未采样的第一像素及当前像素。
* 第51帧博士左移转为上移。late速度仍(-1,0)、网格(3,8)；
  early速度(0,-1)、网格(3,7)。不能总读整帧最终坐标，也不能
  给所有相机固定延迟一帧。
* 第210帧walk已经结束。late X余数仍-15，211帧才采到最后像素；
  early210帧余数已归零，211帧速度0。最终两者网格均(-2,3)。

固定样本摘要：

* late-sprite.csv：10ae9a2bea24585db6ce87a176eb8f968f78caf99632972af35056e5baf3a7ef
* early-sprite.csv：38c810b5b1207295bcc53a883a6fd8188ffcc35fd4af9903f31cf9eb06a9148f

```sh
LD_LIBRARY_PATH=/tmp/pokefirered-rom-tools/unpack/usr/lib/x86_64-linux-gnu \
python3 tools/compare/verify_camera_follow_order_rom.py \
  --rom ../assets/recreation-oracle-resumed/rom.gba \
  --state ../assets/recreation-oracle-resumed/states/pallet_outdoor.ss1 \
  --output ../assets/recreation-camera-order-native-verification
```

验证器同时比较固定CSV、原博士移动Oracle和独立转向/完成帧边界。
初建需显式--record-fixtures，拒绝覆盖已有样本。它验证受控跟随和
搬迁时原版实际回调的执行顺序，不证明正常流程选择这些跟随对象。

CameraGrid新增sample_sprite_pass：按真实64槽精灵ID选择对象回调
前/后坐标；helper前的目标读after，helper后的目标读before，然后
执行已验证的网格更新。新Rust用例逐帧对比两组CPU速度、signed
余数、网格及tile delta。不得拿16槽ObjectEvent ID、NPC Vec索引
或绘制顺序替代真实Sprite ID：AnimateSprites按0..63递增回调，
BuildOamBuffer后续另按显示优先级排序。

运行时还没有64槽精灵身份/生命周期及helper采样调度。此接口与
CPU记录尚不是FireRedGame接入证明；下一步需先区分16槽事件与
64槽精灵（包括helper/field effects），再接独立镜头网格、偏移、
地图连接与保存视窗。没有改变游戏运行时行为或golden。

# 原生完整 ObjectEvents 保存块（2026-10-09）

范围：BPRE rev0 的完整对象数组、原生菜单保存与冷启动Continue。不是复刻端完整
Save/Continue 验收，也不证明检查点来自完整正常通关。

原始布局依据 `/tmp/open-pokefirered-audit-reference/include/global.fieldmap.h`
的 `struct ObjectEvent`、`include/global.h` 的 SaveBlock1、
`src/load_save.c` 的 SaveObjectEvents/LoadObjectEvents。
每个对象 0x24 字节，共 16 个；SaveBlock1 偏移 0x6A0，结束 0x8E0。
实时数组地址 0x02036E38；SaveBlock1 指针地址 0x03005008。
实时数组地址还由已有 `docs/regression-m998/notes.md` 的探针实测支持。
坐标包含 MAP_OFFSET=7；本模块保持原始值，禁止暗中减 7。

ROM SHA1：`41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc`。
两个现有字段检查点的 SHA256：

* pallet_outdoor.ss1：`c70a871c8444527dd7c01e77937b7691b37a0196427d34f6e3768a67b14bd00b`
* route1_slice.ss1：`5b1761c97749045dc7a70aa66beb47314d5f0c129f4060d9b33c10433d18c7d1`

原版 ROM、状态文件均只读，mGBA 只打开独立临时目录中的 ROM 副本。
本探针没有写入 RAM；保存测试仅发送 START、DOWN、A 等真实键输入。
保存菜单适用于这个没有图鉴/队伍菜单项的 Pallet 检查点；截图中
玩家名为 AAAAAAA。该检查点不作为开局获得队伍或剧情正确性的证据。

## 二进制样本与独立观察

| 样本 | SHA256 | 观察 |
|---|---|---|
| pallet-live.bin | 6febb484066eb50f26e78b0cf8fefb67742b594d3829d9c9b7e16093b1c46175 | 活动槽 0、1、2；槽0玩家位置(13,15) |
| route1-live.bin | 1d6334b9f0b55f0e3238d30edcbd394143c908c35eba531843989d892455f5da | 活动槽0、1；槽1仍记录地图3.19 |
| pallet-saved.bin | 1a0295f4bf5986c5f74eca9153a6a4cb10b073a01a76ba4a457fd862c78966a4 | 两个检查点的保存数组均全零，与实时数组不同 |
| pallet-after-save.bin | ee3c6ebca1b9355b70dc15d32f4af79bfc92e27d7053d576e59b50d3c4321cd0 | 菜单保存后，实时/RAM保存/Flash三份576字节相同 |

原生保存产生 131072 字节 Flash 文件。物理扇区16为逻辑 section1，
signature=0x08012025，counter=1，3968字节数据的校验和为58467。
该扇区 0x6A0..0x8E0 的字节与 pallet-after-save.bin 完全一致。
校验和按原生规则：小端u32加和（32位回绕），高低16位相加截断。
截图 `assets/recreation-object-events/pallet-save-verification/save-result.png`
显示原生“saved the game”提示。

两个保存前实时样本的玩家 flag 包含 heldMovementActive 和
heldMovementFinished，说明动作结束后的 held 标志在原生实时数组中仍存在。
不据此推断所有头像动作或逐帧调度已实现。

## 冷启动 Continue / 原生精灵重建（2026-10-09）

`--continue` 先执行隔离菜单保存，再以同一独立Flash文件启动第二个
mGBA进程。该进程不加载模拟器状态，只从零售ROM冷启动，按键进入
CONTINUE，再用B跳过原生Quest Log回顾。保存前后的Flash文件完全相同。
截图包括Continue菜单、回顾和最终正常彩色字段画面。

跳过回顾后第38帧捕获首个精灵重建完成、回调尚未重新发动作的完整
实时数组：`pallet-reloaded.bin`，SHA256
`aea848a423c8dfb138cfa429fdde50b8a68ffd3bf23596bb12f29ae21c7ad937`。
该帧的保存数组与此前Flash完全一致。

源代码对应：save.c读取Flash后LoadSerializedGame，Quest Log退出会
重新进入已保存地图，UnfreezeObjectEvents之后
SpawnObjectEventsOnReturnToField逐一重建活动对象的精灵。
ResetObjectEventFldEffData清除singleMovementActive、heldActive/Finished、
shadow/reflection/短草/流水/沙堆/温泉标志，设置groundEffectsOnMove，
movementActionId=255；Unfreeze单独清除活动对象的Frozen位。
动画暂停备份位仍保留。对象位置、初始位置、身份、地图号、方向序号
和未使用槽的旧字节完全保留。

新建精灵池分配ID有变化：NPC槽2的spriteId由3变2，玩家warpArrow
由0x3D变0x3F。数据测试明确把这两个字段视为精灵池分配结果，
并不把它们当作持久状态重建算法。除spriteId与玩家warpArrow外，
576字节的原生首帧与上述源代码状态变换完全相同，13个未使用槽
保持全字节一致。数据模块新增reset_field_effect_data、reposition
及unfreeze_active表达这个对象数据变换，Sprite.data[1/2]和动画
备份回填仍须由运行时处理，数据模块不假装已经重建精灵。

脚本在回顾期间直接读取的数组与保存数组不同，这是原生压缩回顾
重建的结果；直到真实返回已保存字段的重建帧才用于完整保存恢复
比较。最终字段多等600帧后玩家重新持有Face动作，NPC可以恢复AI，
因此不能把任意较晚帧的动作标志清零作为验收条件。

```sh
python3 tools/compare/verify_object_events_rom.py \
  --rom ../assets/recreation-oracle-resumed/rom.gba \
  --state ../assets/recreation-oracle-resumed/states/pallet_outdoor.ss1 \
  --fixture pallet --continue \
  --output ../assets/recreation-object-events/continue-verification
```

## 复现

在 firered 目录执行：

```sh
python3 tools/compare/verify_object_events_rom.py \
  --rom ../assets/recreation-oracle-resumed/rom.gba \
  --state ../assets/recreation-oracle-resumed/states/pallet_outdoor.ss1 \
  --fixture pallet --save \
  --output ../assets/recreation-object-events/pallet-save-verification
python3 tools/compare/verify_object_events_rom.py \
  --rom ../assets/recreation-oracle-resumed/rom.gba \
  --state ../assets/recreation-oracle-resumed/states/route1_slice.ss1 \
  --fixture route1 --output ../assets/recreation-object-events/route1-verification
cargo test -p firered-data --lib
```

默认 runner 为 `/tmp/mgba-headless`（mGBA0.10）；可用 `--mgba` 指定。
脚本核对 ROM、状态摘要、完整数组、Flash校验和和样本，不刷新样本。

## 端口与剩余工作

`object_events.rs` 保留全部16槽、28个原生标志、剩余标志位、
三个有符号坐标对、全部字节字段、三个半字节对和末尾填充。
写入保存块只覆盖 0x6A0..0x8E0；过短输入报错且不产生部分写入。
测试覆盖原版快照、原生菜单保存样本、未使用槽的旧值、坐标边界、
填充/未知位保持及相邻队伍/模板数据完整。

目前它是完整字节模型。Game运行时仍使用逻辑NPC快照，尚未以这个
原生数组作为状态来源；原生所有动作字段同步、JSON存档集成、玩家/
相机/未使用槽恢复和复刻端与原生Continue对照尚待实施。禁止把数据模块通过
当作这些运行时需求已完成。


## 运行时玩家/相机逻辑存档与受控原生恢复（2026-10-09）

SaveState新增可缺省的auxiliary_objects：玩家invisible与相机的物理
槽位、出生地图、初始/当前坐标和朝向。旧JSON缺省None保持原先
可见玩家/无相机的重建路径。这个字段是运行时逻辑桥接，不是完整
36字节结构体或全部16槽的原生保存块。

脚本Walk/Jump的玩家与相机currentCoords在动作开始时就是终点，
保存不取中途像素；保存的玩家坐标和SavedMapView一起改用该终点。
相机Face/Walk现在更新其方向状态。Continue保留活动相机并恢复其
槽位、字段，清除执行队列与held状态，但镜头重新跟随玩家。
地图连接同时平移相机初始/当前/动作终点，出生map不变。普通warp
重建整个对象池时清掉旧相机，避免它混入新地图和继续占槽。

原生依据：field_specials.c的SpawnCameraObject（gfx YOUNGSTER=18，
movementType=8/FACE_DOWN，local127，elevation3，invisible=TRUE）；
overworld.c ReturnToFieldLocal重建活动对象后SetCameraToTrackPlayer；
event_object_movement.c重建函数保持invisible和方向等持久字段。

独立受控Oracle在正常原生菜单存档的副本中，设置玩家invisible，
并在槽3加入隐形相机：graphics18、movement8、local127、map3.0、
初始/当前/前一native坐标(19,20)、west面向，重新计算Flash
section1校验和。ROM没有补丁，第二个mGBA进程不注入RAM或加载
savestate，只冷启动、CONTINUE、B跳过回顾。
这验证原版恢复这些字段的行为，不表示正常剧情允许隐藏玩家时
使用菜单保存，也不表示样本是原生SpawnCameraObject函数调用结果。

* auxiliary-controlled-input.bin摘要：8f113bbd2b753d3bbe502d64b214cd5615bc0536f05d3ce1334a469332e69931
* auxiliary-controlled-reloaded.bin摘要：96e239c7fda847a01b208ab6e394a037175ee0b395300e99d90036c7d34cdf8e

原版重建帧保留玩家隐藏位，相机仍在槽3，原生坐标(19,20)/地图3.0/
west面向不变。相机spriteId从受控保存值4重新分配为3，actionId
保持NONE。返回画面没有玩家图像；Continue前后Flash不变。
最初实验样本误用graphics19，原生常量表校验发现并纠正为18，
上述样本已用正确常量重新生成并通过再运行固定样本校验。

```sh
python3 tools/compare/verify_auxiliary_objects_continue_rom.py \
  --rom ../assets/recreation-oracle-resumed/rom.gba \
  --flash ../assets/recreation-object-events/continue-verification/native-save.sav \
  --output ../assets/recreation-auxiliary-native-verification
```

JSON运行时回归涵盖中途保存玩家/相机终点、隐藏玩家、NPC留下的
槽洞、相机恢复后不继续pan、旧JSON兼容、连接身份/初始坐标平移、
warp清除。完整app2216通过，数据409通过，Web/Linux检查通过。
原生全部字节运行时同步、未使用槽旧值、完整相机动作/AI/冻结、
不同地图同时存在多个local127事件及原生图形/精灵池ID仍待补齐；
不能据此宣称完整ObjectEvents保存系统完成。


## 多地图相机对象及受控原版 Continue（2026-10-09）

运行时相机由单例改为带active、出生地图、initial/current、像素
位置及facing的实例列表，每个实例占共享16槽ObjectEvents之一。
物理槽的generation/epoch仍决定移动脚本重用行为；逻辑实例索引
不会让失活槽因另一处新相机分配而误变活跃。移动登记、selected
face、held清除、setobjectxy及更新时engine-held阻塞均按实例区分。
public camera_object只是当前跟随实例的视图，不再是全部相机状态。

连接平移所有活动相机initial/current/像素和脚本lerp端点，出生
地图不变。current在动作发出即写终点，与像素插值分开，保存与
视野卸载不再依赖当前movement Vec是否临时被update取走。
同127但不同地图可同时创建、移动、保存并恢复原物理槽。普通warp
仍清所有相机；Continue重建活动事件而镜头回到玩家。

auxiliary_objects保留camera字段，并以serde(default)的
additional_cameras保存其他活动相机，按物理槽排序；旧单相机
JSON没有新字段仍能读取。它仍是逻辑桥接，不是原生全576字节块。

原生GetAvailableObjectEventId只拒绝同localId/同地图的重复对象；
RemoveObjectEventsOutsideView遍历所有active非玩家对象，127也
适用current或initial任一坐标在范围即保留的规则。CameraUpdate
在跟随精灵进入一格时刷新对象，因此相机Walk也调用视野刷新，
不再仅依赖玩家到达。当前视野中心取跟随对象的逻辑坐标；原生
SaveBlock1.pos独立维护镜头网格及切换跟随时的残留像素/格偏移、
CameraMove绝对相位与相机推动的地图连接仍须专门接入，未声称
此部分已完全对齐。

新增受控Flash样本使用正常Pallet原生菜单存档的副本，在槽3/4
加入local127：地图3.0/3.19（Pallet/Route1）、gfx18、movement8、
隐形、elevation3，三组native坐标分别(19,20)/(18,20)，朝向west/
north。重算section1 checksum=49606。原ROM冷启动，仅普通按键
Continue并B跳过回顾；没有启动RAM注入、补丁ROM或加载savestate。
两个相机均在原槽重建，地图/坐标/方向/隐形位保持，saved数组及
Flash均未变；两份576字节固定样本再运行严格比对通过。

* multiple-cameras-controlled-input.bin SHA256：e72a4ed6fe587a19259fefcd206d1946f8831db458c67e9cf5ec3cc7b57fdade
* multiple-cameras-controlled-reloaded.bin SHA256：8926f192fdd6bfaad890135a8e110d648732cb8ddb04fffa24f910062b5ec674

```sh
LD_LIBRARY_PATH=/tmp/pokefirered-rom-tools/unpack/usr/lib/x86_64-linux-gnu \
python3 tools/compare/verify_multiple_cameras_continue_rom.py \
  --rom ../assets/recreation-oracle-resumed/rom.gba \
  --flash ../assets/recreation-object-events/pallet-save-verification/native-save.sav \
  --output ../assets/recreation-multiple-cameras-native-verification
```

初建固定样本需显式--record-fixtures，且工具拒绝覆盖已有样本。
这个原生Oracle证明受控状态的恢复；不证明正常剧情生成该状态，
不证明两个移动脚本的原版逐帧CPU对齐，也不证明全部相机指令/
AI/Freeze/field effects、原生完整字段及图形/精灵池已经实现。

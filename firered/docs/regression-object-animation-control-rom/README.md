# 独立 ObjectEvent 动画控制标志

BPRE v1.0，ROM SHA-1 `41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc`。
原 `UpdateObjectEventSpriteAnimPause` 地址 `0x080679ac`，
`TryEnableObjectEventAnim` 地址 `0x080679c8`。

`control.csv` 保存四种调用顺序 × 四种 disable/enable × 全256个原 Sprite byte0x2c，
共4096条CPU记录。其他30个ObjectEvent flag bits与Sprite其余七位都保留。
固定SHA-256：`7f28129af01092a1d63fb0e2b454623f0e0a363eee1d37a5ed8de66fb72b3a36`。
源算术独立审计并用私有ROM副本复采，不由Rust逻辑生成固定样本。

原普通callback顺序是Spawn→TryEnable→held/normal movement→Begin/Finish ground→
SpriteAnimPause→Visibility/Subpriority，之后AnimateSprites推进图片程序。
enable=true时解除Sprite动画暂停，同时清disable与enable；disable=true时仅置暂停。
disable=false不会解除暂停。inanimate、Frozen pause backups、affine pause与这两个位独立。
脚本DisableAnimation/RestoreAnimation仅操作inanimate，不能代替这两个原位。

Game保存16槽component：inactive保留、reuse清本槽、map reset全清，Continue在地图回调前恢复；
Sprite重建不清这两个原对象标志，第一实际callback才消费enable。
只读get_object_animation_control不推进状态。held player/NPC/camera及free callback接入，
RaiseHand原动画重启清disable；冰面强制滑行设置disable，强制移动结束设置enable，
普通player输入分派清disable。强制移动avatar标志和callback-start guard仍是瞬态重建数据。

本证据只证明组件/helpers及所列路径。完整PlayerAvatar/所有forced collision分类、
slide/special movement、QuestLog fishing/replay、ShakeHead等未覆盖路径、全native调度与
raw完整ObjectEvent快照仍须审查；不能据此宣称自然QuestLog或完整游戏验收。

```sh
python3 firered/tools/compare/verify_object_animation_control_rom.py \
  --rom assets/recreation-oracle-resumed/rom.gba \
  --state assets/recreation-oracle-resumed/states/pallet_outdoor.ss1 \
  --output /tmp/firered-animation-control-check
```

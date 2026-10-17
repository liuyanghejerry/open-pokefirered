# 独立 ObjectEvent.invisible 与 Sprite 显示状态

原对象 invisible 是持久flags bit13；Sprite的显示标志由实际 UpdateObjEventSpriteVisibility 生成：对象 invisible OR offScreen。两者不是同一字段。新组件保存全部16物理槽，包括 inactive/retired；reuse仅初始化本槽，正常切图清全槽；Continue在地图回调前恢复 raw flags，Sprite重建从false开始，实际回调再生成输出。

## 原证据

原 event_object_movement.c:7054-7067，SetInvisible/Visible只写ObjectEvent标志。7140-7190砍树/碎岩闪烁翻转ObjectEvent.invisible；8014-8020负责输出到Sprite。1276-1284坐标查找检查active和currentCoords，不因invisible移除对象。

已有不可变原CPU obstacle trace.csv 的 invisible 列就是 flags&8192，原probe没有从Sprite输出推断它。本轮Rust新增独立对象bank逐160记录比较，并继续比较原动画/图片/结束状态。private-ROM复采保持一致：SHA256 a30cd17ba3f832d24d172c433adb6a3529f1551a814a1c9465d5a1226c6c6911。受控CPU callback+AnimateSprite证据，不是自然全场景scheduler或像素对照。

先前24960 geometry/visibility原CPU样本已验证 signed clipping 和最终Sprite位；本轮仅新增对象flag所有权和显示派生，不重复宣称全部Sprite字节历史完成。

## 运行路径

- SetVisible覆盖player/NPC/camera，raw写入不直接改变Sprite。
- NPC隐藏指令保持active且不设置旧logical hidden，保留坐标交互。
- 砍树/碎岩每帧翻转raw flags，在callback阶段派生显示输出。
- Invisible movement type在第一次未冻结且没有held movement的normal callback初始化，Sprite重建后重新初始化；已完成Step0不重复覆盖held可见指令。
- Save严格16 bool，显式全false仍写入，防止可见override被旧模板默认覆盖。legacy absent只能从已知旧snapshot兼容迁移，未知inactive历史不推断。
- 新get_object_visibility增加invisible/sprite_invisible观察项，普通golden schema不变。
- 冲浪blob保持独立绘制；对象offscreen不把它和rider一起裁掉。新增field compositor级回归。

## Linux验收

私有m36存档转移到Cerulean，重置tree flag，实际A/YES使用现有CUT和徽章。记录58阶段，31交替blink，四动画图片；移除/保存后Continue保持16raw flags及树retired标志，Sprite输入前全false，首实际回调再生成active输出。七截图在assets/recreation-object-invisible-cli中。

## 范围边界

这是独立flag组件的证据，仍不能构造完整native Quest Log快照。旧logical hidden/synthetic cutscene writers、场景snapshot兼容字段和player特殊显示仍需整合到完整raw owner；camera变为visible后的实际绘图、所有特殊effect/Sprite layout历史和原scheduler尚待。TrackedByCamera、其他raw scalars/frozen held存档、自然QuestLog录制/Continue回顾、全新游戏所有主支线活动连续及全平台交付也未完成。

最终验收以assets/recreation-object-invisible-acceptance.json为准；运行中的回归不标通过。

最终结果：app2384通过/0失败/11忽略235.16s，data475通过，Web1.79s，Linux58阶段/七图通过；receipt已写入。

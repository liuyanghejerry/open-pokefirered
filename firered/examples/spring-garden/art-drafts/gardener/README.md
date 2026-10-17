# 春泉园丁 OW

以已保留的 ImageGen 园丁概念为外观参考，重新逐像素编排为16×32、10个不透明颜色的九帧素材。没有缩放或量化概念原图；最终角色像素由 `build_source.py` 中明确的轮廓和色块决定。

- `source.pixels.json`：九个独立逻辑帧，帧名及125ms预览时长。游戏内时序由移动系统决定。
- `sheet.pixels.json`：同一组姿势的144×32分层工程源。
- `artwork.aseprite`：27个命名图层的姿势表，每个朝向/步态分别保留帽子、头部、衣服与鞋；这是横向姿势表工程，不是九帧Aseprite时间轴。
- `artwork.png` / `preview.png`：原尺寸横向姿势表与6倍预览。
- 上一级 `gardener-indexed.json`：可在Studio像素编辑器逐帧修改的16色索引素材。独立源不绑定NPC，整合包生成器注册 `OBJ_EVENT_GFX_STUDIO_SPRING_GARDENER` 并更新园丁事件。
- `concept.png` / `concept-provenance.json`：先前真实图像生成的参考及来源。半透明光晕仅存在于概念图，未带入最终像素。

帧序遵循引擎 `facing_frames`：南/北/西静止，南迈步A/B，北迈步A/B，西迈步A/B；朝东由引擎镜像西向。角色没有需要保留左右差异的装备。所有帧脚底位于第31行，顶部第8行，帽沿宽14像素。

制作依据 manual-pixel-art 技能摘要：002轮廓阶梯、005色簇、006内外描边及094迈步接触姿势。正背面的衣服共享轮廓，背面用头发代替面部，西向突出鼻子与帽檐；两张接触姿势交替前后腿，帽子保持刚性。已检查原尺寸正面与放大九帧表；静态图检查不等同游戏内行走节奏验收。

后台Aseprite新工程经真实绘制处理器创建，重新打开工程导出的PNG与源逐像素一致，详情见 `verification.json`。不覆盖用户打开的文档，也不修改实际游戏资产。


## 游戏内姿势验收

独立场景通过正常A键与园丁交互，执行正式保存的 `applymovement` / `waitmovement` 四向慢踏步及静止停顿。每四帧记录一次实际NPC状态；轨迹检查确认九帧全部出现、朝东仅镜像西向、素材始终九帧可见、NPC与玩家格子未变，最后回到正面静帧。四向实际截图已检查。隔离构建及场景通过，报告确认源游戏资产未改变；该场景只验证原地踏步，不等同跨格行走/碰撞完整验收。

在仓库根目录复现（保持章节任务包不变）：

```sh
python3 firered/examples/spring-garden/build_movement_check.py
python3 firered/tools/check_studio_proposal_runtime.py --proposal firered/examples/spring-garden/proposal-movement-check.json --scenario firered/examples/spring-garden/playthrough-movement-check.json --output /tmp/gardener-pose-new
python3 firered/examples/spring-garden/build_movement_check.py --verify-trace /tmp/gardener-pose-new/scenario-trace.json
```

`proposal-movement-check.json` 是明确的测试变体，将园丁交互改成动作检查，不能作为正式章节包导入。生成器先走共享只读校验。首次连续动作采样未覆盖背面/侧面静帧，加入显式面向及短暂停顿后最终九帧全部通过；没有改动引擎动作语义。

# 春泉鸟背面像素草稿

64×64、透明背景，朝右上方的后三分之四视角。以现有正面图的双叶冠、绿色羽翼、浅色脸缘和橙色喙为造型依据，逐像素坐标编排，未缩放、量化或修改生成原图。

采用 manual-pixel-art 的 003 先轮廓后细节、005 连贯色簇、006 内外描边方法；主光从左上进入，背面保留较暗的头部右侧和羽翼下缘。

- `build_source.py`：六组明确坐标与色块，可重新生成源及 Studio 索引数据。
- `source.pixels.json`：六层可编辑像素源。
- `artwork.aseprite`：真实后台 Aseprite 工程；尾羽、躯干、头后部、叶冠、脸缘/喙和近侧翅膀分别成层。
- `artwork.png` / `preview.png`：原尺寸和六倍最近邻预览。
- 上一级 `finch-back-indexed.json`：可导入 Studio 像素编辑器的16色索引素材，源文件不自带绑定；章节生成器将它绑定为 `STUDIO_SPRING_FINCH` 的 `battle_back`。
- `verification.json`：真实工程重新打开导出，与源逐像素一致；Aseprite版本和绘制处理器提交保留。
- `runtime-back.png`、`runtime-check.json`、`runtime-trace.json`：隔离保存/构建，章节新物种存读档后通过园丁正常进入战斗的实际画面与报告。背面已替换原版占位，正面仍沿用已有 ImageGen 草稿。

这是供编辑器内精修的独立背面稿，不代表整套美术已经定稿。没有调用图像生成服务、覆盖正式游戏资产或修改玩家存档。

复现（仓库根目录，输出目录需不存在）：

```sh
python3 firered/examples/spring-garden/art-drafts/finch-back/build_source.py
python3 firered/examples/spring-garden/build_art_package.py --with-ui
python3 firered/tools/check_studio_proposal_runtime.py --proposal firered/examples/spring-garden/proposal-combined.json --scenario firered/examples/spring-garden/playthrough-back.json --output /tmp/spring-back-check-new
```

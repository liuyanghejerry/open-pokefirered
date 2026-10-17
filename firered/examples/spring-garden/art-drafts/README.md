# Spring Finch 正面精修草稿

本目录保留内置 ImageGen 生成的原图、一次针对性修改及完整提示词。它们是设计草稿，尚未绑定 `STUDIO_SPRING_FINCH` 或替换游戏内立绘。

- `finch-front-v1.png`：初版，叶冠、奶油色胸部、绿色翅膀。
- `finch-front-v2.png`：要求减少渐变和半透明像素后的版本；仍未完全满足硬边像素要求。
- `finch-front-provenance.json`：两次提示词、文件摘要、透明度检查及 Studio 草稿 ID。
- `finch-front-indexed.json`：通过 Studio 实际图片导入流程得到的 64×64、16 色可编辑素材集。透明色索引为 0，未附带游戏图片绑定。
- `finch-front-import.json`：重新导入原图的草稿说明。

在 Studio 的“像素素材”中选择“导入 JSON”，打开 `finch-front-indexed.json`，切换到“角色 / 战斗图 / 图标”即可精修。也可以从 Codex 助手的图像草稿库打开 **Spring Finch 正面 · ImageGen 精修草稿**，重新裁切或提取调色板。

建议重点检查眼睛高光、嘴部轮廓、脚趾、叶冠及翅膀的色块连接。当前颜色是自动提取结果。精修满意后再绑定“宝可梦正面”到 `STUDIO_SPRING_FINCH`，并与新物种放入同一内容事务校验；不要在目标物种尚未创建时单独保存悬空绑定。

浏览器已验证原图进入草稿库、索引像素导入、透明像素、逐像素修改和撤销/重做。测试中的最终保存被拦截，没有注册正式素材；本目录的索引草稿取自测试修改之前，不包含验证用的额外色点。原始图像始终保留。

这次使用的是 Codex 会话内置 ImageGen，再导入 Studio。它不等于网页服务已配置直接调用 ImageGen。

## 菜单图标与章节预览包

`finch-icon-v1.png` 是同一造型的菜单图标草稿；对应 `finch-icon-indexed.json` 是 Studio 导入得到的 32×32、16 色可编辑素材。`finch-icon-provenance.json` 保留提示词、来源和背面生成失败记录。背面请求被图像服务的输出审核拒绝，没有产物；章节仍使用原版背面占位。

上一级的 `chapter-art-draft.firered.json` 将正面和图标绑定到同批新建物种，包含基础章节的全部内容，共25项操作。它与基础包应二选一导入，不能叠加创建。其用途是一起预览、精修和检查引用，不表示美术已定稿；源索引JSON仍不带绑定。

从仓库根目录运行 `python3 firered/examples/spring-garden/build_art_package.py` 可依据当前基础提案和索引草稿重新导出。`playthrough-art-draft.json` 在原章节任务之外加入队伍图标查看步骤，供隔离工程验证。

## 后续：独立背面稿已接入

先前生成失败的记录保持。现已另用明确像素坐标制作[六层背面稿](finch-back/README.md)，并通过26项美术包/29项整合包绑定到实际玩家战斗；这是手工编排产物，不是重新请求图像服务。`finch-back-indexed.json` 可直接进入Studio像素编辑器精修。

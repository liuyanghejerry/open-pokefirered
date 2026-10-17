# Spring Tonic 图标

24×24透明图标，绿色玻璃瓶、软木塞、纸质叶片标签；主光从左上方进入。逐像素字符图编排，经 Aseprite headless 的真实绘制处理器生成，不使用 ImageGen 或自动量化。

- `source.pixels.json`：手写色板与五个命名图层，可复现、继续修改。
- `artwork.aseprite`：真实五层工程。
- `artwork.png`：原生24×24透明PNG。
- `preview.png`：12倍最近邻预览。
- `verification.json`：Aseprite版本、处理器提交、重新打开工程后的逐像素一致性检查。
- 上一级 `tonic-icon-indexed.json`：Studio素材集，16色索引（0透明），用于编辑器继续绘制。整合包生成器将其绑定到 `STUDIO_SPRING_TONIC` 的 `item_icon`，单独素材源不预先绑定游戏记录。

采用 manual-pixel-art 技能中教程002的轮廓阶梯、005的连贯色簇、006的内外描边分工；依据技能的已审阅教程摘要，没有重新宣称观看原帖。先检查瓶身结构，再添加纸签、叶片与玻璃高光。原尺寸与放大图均已目视检查；保留源文件供作者按喜好精修。

生成环境：Aseprite 1.3.18.6-dev，aseprite-ai-artist提交 `f51fe6908223ef9ac476de1568234c699594722d`。后台绘制新工程，没有操作或覆盖用户当前打开的文档。

# SUMMARY 蛋页面背景与文字（2026-10-14）

蛋页面原先沿用普通 Info 背景，显示 No/OT/ID/ITEM 标签，孵化文字从 x167 开始导致右侧被裁切，缺少蛋名称，并显示多个可用页签。现在使用原 PageEgg tilemap，显示 NAME/STATE、蛋名称及完整孵化文字；左上等级/昵称栏保持空白，页签仅一页。

原 PrintInfoPage 的右窗口原点为 (120,16)，孵化提示偏移 (7,45)，所以屏幕坐标 (127,61)，每行高14。虽然 FONT_NORMAL template 的 letterSpacing 是1，RenderText 默认 Latin 分支只加 glyph width；仅日文分支累加该参数。因此这里保留英文有效字距0。四档提示沿用原 ≤5 / ≤10 / ≤40 / >40 阈值与文案。蛋名称在 (167,35)，底部 DAY-CARE 来源文字在 (8,115)。

导入的 page_egg_map.bin 与 SHA1 为 41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc 的原 BPRE rev0 ROM 在 0x08E9BBCC 解压出的完整1280字节一致。单页页签按原 PokeSum_DrawPageProgressTiles 的图块选择：345+[17,48,2,2,2,2] / 345+[33,64,2,2,2,2]。现有转换器同步补上两个输出，临时目录运行完整 extract_summary 后两资产逐字节一致。

成员切换时，蛋背景与页签跟正文一起在 case10 提交；case9 先切换 CANCEL 控件，不把内存中已更新的背景提前显示。专项检查完整右窗、可见页签、四档边界预览及正常/蛋的窗口上传时机。初次专项因把被控件覆盖的两列页签也当可见像素比较而失败；保留日志，改成比较其实际可见区域。加1字距的早期预览仍裁切，发现 Latin 分支后已纠正；自身中止的那次全量测试保留在 before-latin-spacing，不计通过。

当前范围为普通 DAY-CARE 蛋的页面布局、孵化提示和切换显示；特殊来源/活动/交易 memo 元数据、坏蛋、画像动画及真实 ARM/DMA 时序仍待完善。原始函数、零售字节检查、渲染预览、构建与进程终态、私有存档实测存于 assets/recreation-summary-egg-page/，最终结果见 acceptance.json。

最终全量2748 passed / 0 failed / 11 ignored，测试监督进程 222.77s。data/Linux/Web/native 全部exit0，初末与当前源码hash及原生二进制一致。私有HORSEA egg夹具验证正常→蛋→正常、蛋静音且Right不能翻页，返回操作窗/换人、获胜、回到overworld保存成功，原存档SHA不变；最终队伍HP [['CHARIZARD', 0], ['ODDISH', 44], ['RATICATE', 44], ['PIDGEY', 20], ['HORSEA', 18]]。

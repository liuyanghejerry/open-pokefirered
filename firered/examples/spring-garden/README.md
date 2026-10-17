# 春泉章节制作样例

这是可导入 Studio 的章节草稿。建议使用下方的整合版 `chapter-combined.firered.json`；基础包包含 23 项关联内容操作：从真新镇步行进入的两张地图、园丁任务与训练师战斗、一次性奖励、新物种/招式/药剂、池塘遭遇，以及独立音乐和叫声。

## 在编辑器中打开

1. 打开本地 `/studio/`，进入内容创作，选择“导入内容包”。
2. 选择 `chapter-combined.firered.json`，查看整组差异和引用校验结果。
3. 点击“加入整组草稿”。可整组撤销/重做，不写游戏内容；刷新会恢复草稿数据及最近最多 60 步撤销/重做历史。
4. 检查地图、事件及关联资源，按需修改，再保存并构建试玩。

内容包保留导出时的项目文件签名。项目已变化或存在同名内容时，导入可能报告冲突；应检查差异，不要删除冲突保护或重复创建已有记录。

## 文件与复现

- `chapter.firered.json`：编辑器导入包。
- `proposal.json`：Codex 内容工具可读取、预览的整组提案。
- `playthrough.json`：隔离工程中的实际按键验收场景。
- `theme.wav`、`finch-call.wav`：原创合成的音乐与叫声草稿，供试听和替换。
- `manifest.json`：源提案摘要、操作数量和未完成美术清单。

从仓库根目录重新生成（只写本样例目录，不保存游戏资产）：

```bash
python3 firered/examples/spring-garden/build_package.py
python3 firered/tools/studio_content_tools.py package-preview \
  --input firered/examples/spring-garden/chapter.firered.json
```

生成器基于保留的 Codex 春泉提案及后续人工修正版本，添加独立音频和水域遭遇，并使用当前项目签名导出。重新生成不会自动解决源提案与当前项目的语义冲突，正式校验失败时应先调整提案。

隔离保存、构建和试玩（输出目录必须尚不存在）：

```bash
PYTHONPATH=firered/tools python3 firered/tools/check_studio_proposal_runtime.py \
  --proposal firered/examples/spring-garden/proposal.json \
  --scenario firered/examples/spring-garden/playthrough.json \
  --output /tmp/spring-garden-check
```

## 待完成

当前整合包已包含独立园丁、鸟正背面/图标及药剂图标，任务菜单已接入；图片仍为可精修草稿，最终地图美术尚未验收。音乐与叫声是可编辑草稿，数据校验不代表听感审核。本包不代表整个游戏编辑器已完成，也不会修改玩家存档或发布网页。

新物种的正面与菜单图标美术已有 [ImageGen 与索引精修草稿](art-drafts/README.md)，尚未替换章节包中的占位立绘。

可选的 `chapter-art-draft.firered.json` 包含正面与图标绑定，和基础包二选一导入；它仍为美术草稿版。实际运行截图见 `art-drafts/runtime-front.png` 与 `art-drafts/runtime-party.png`。

## 新招式与奖励药剂实际使用

`playthrough-items.json` 保留原章节往返、任务一次性奖励及读档检查，另让玩家首回合使用 GROWL，以普通战斗输入验证敌方春泉鸟发动 SPRING GUST。玩家 HP 实际从63降到57，随后使用新招式获胜、领取两瓶 SPRING TONIC，并通过 Start → 背包 → 指定药剂 → 队伍目标使用：HP恢复至63，药剂2→1，原POTION仍为3；JSON存读档保留这些结果。

```sh
PYTHONPATH=firered/tools python3 firered/tools/check_studio_proposal_runtime.py \
  --proposal firered/examples/spring-garden/proposal.json \
  --scenario firered/examples/spring-garden/playthrough-items.json \
  --output /tmp/spring-garden-items-check
```

正式工具隔离保存、引擎构建和实际游戏场景均通过，证据为 `items-runtime-check.json`、`items-runtime-trace.json` 及两张 `items-runtime-*.png`。原项目资产摘要保持不变。此验证使用既有占位美术，不作为章节最终美术验收。

## 带任务菜单的章节变体

`chapter-ui.firered.json` / `proposal-ui.json` 在基础章节上加入可编辑的任务菜单，共24项操作。与基础包、美术草稿包三选一导入，不能叠加创建同名内容。菜单集成本身为人工编排，共用编辑器和AI的内容工具，未宣称它是新的模型输出。

菜单标题、选项、任务说明、区域位置与颜色均可在“内容创作 → 自定义界面”编辑。CHALLENGE 在任务未完成时可用，TASK COMPLETE 在完成后可用，LEAVE 始终可用；取消和离开都会释放NPC交互锁，只有选择挑战才进入既有战斗及一次性奖励流程。

```sh
python3 firered/examples/spring-garden/build_ui_package.py
PYTHONPATH=firered/tools python3 firered/tools/check_studio_proposal_runtime.py \
  --proposal firered/examples/spring-garden/proposal-ui.json \
  --scenario firered/examples/spring-garden/playthrough-ui.json \
  --output /tmp/spring-garden-ui-check-new
```

生成器先执行正式整组只读校验，再导出当前签名的内容包，只写本样例目录。`playthrough-ui.json` 在药剂验收路线中加入战前取消和完成后菜单检查。章节仍使用占位美术，音乐和叫声仍是草稿。

24项内容包的真实浏览器导入、刷新恢复、整组撤销/重做，以及界面载入和完成条件模拟均已通过。隔离正式保存/构建后章节场景与动画两项测试通过：战前菜单取消无战斗/奖励，挑战进入既有任务，完成后重访菜单再进入完成对话，不重复发奖；敌方出招、药剂使用和读档结果保持。证据为 ui-runtime-check.json、ui-runtime-trace.json、ui-runtime-before.png、ui-runtime-completed.png；原项目资产摘要不变。

## 整合版：任务菜单与美术草稿共同试玩

`chapter-combined.firered.json` 包含28项操作，把任务菜单、鸟的生成正面与图标草稿、地图、剧情、新招式、奖励药剂及音频放入同一个内容包。选择此包时不要再叠加导入其他章节变体。原始模型提案和生成图片来源仍保留，组合工作由人工编排完成，不是新一次模型输出。

```sh
python3 firered/examples/spring-garden/build_art_package.py --with-ui
PYTHONPATH=firered/tools python3 firered/tools/check_studio_proposal_runtime.py \
  --proposal firered/examples/spring-garden/proposal-combined.json \
  --scenario firered/examples/spring-garden/playthrough-combined.json \
  --output /tmp/spring-garden-combined-check-new
```

生成时先重新生成并校验任务菜单版本，再加入图片绑定，经共享校验后导出；不会保存实际游戏资产。整合路线保留任务菜单版的全部战斗、取消、重复领奖保护、药剂菜单使用和读档断言，敌人使用生成的鸟正面。队伍图标的单独画面检查仍见美术草稿版路线。鸟背面仍是占位；园丁已使用独立九帧外观，药剂已使用独立叶片瓶图标；音乐和图片仍需制作验收。

整合版验收通过：浏览器真实导入28项、刷新恢复、整组撤销/重做及任务菜单条件模拟，无保存请求或页面异常；隔离正式保存/构建后实际章节路线和招式动画两项运行测试通过，源项目资产摘要不变。证据为 `combined-runtime-check.json`、`combined-runtime-trace.json`、两张 `combined-runtime-*.png` 和 `combined-editor-preview.png`。战斗与药剂运行截图已检查；这不代表最终美术或整款游戏验收完成。

整合版药剂图标来自 [逐像素编排源与五层工程](art-drafts/tonic/README.md)，可导入像素编辑器继续修改；没有改变药剂效果或替换基础包的占位素材。

27项版本已重新通过隔离正式构建和完整章节按键路线，新增实际背包截图 `combined-runtime-tonic-icon.png` 显示新药剂图标；继续使用药剂回复至63HP、数量2→1以及读档断言均通过。报告与轨迹已更新为当前提案/场景摘要。

28项版本加入 [园丁九帧外观](art-drafts/gardener/README.md)，实际地图截图 `combined-runtime-gardener.png` 已检查角色与玩家比例及脚底对齐；任务交互、战斗、药剂和读档路线仍通过，浏览器导入/刷新/撤销通过。报告/轨迹更新为当前28项版本。园丁目前保持原来的静止事件行为；九帧已逐帧看图，尚未完成游戏内完整行走节奏验收。

## 当前浏览器联合预览验收

`test_studio_spring_scene_browser.cjs` 通过真实内容包导入，验证同一未保存章节的实际 WASM 地图、任务菜单和 BGM；完整 PCM、采样率、循环与音量一致，并测得非零音频输出。取消和重置正常，草稿不变、没有保存请求。报告及截图见 `browser-scene-check.json` 与 `browser-scene-*.png`。本次重新校验导出了基础训练师指纹过期的样例包，并修复场景预览对 `TRUE/FALSE` 条件常量的遗漏。此测试不替代战斗全流程或美术、音乐听感验收。

浏览器联合路线已扩展至挑战获胜：独立预览队伍使用20级小火龙和自制 Spring Gust，正常输入进入战斗、消耗PP（35→34）、领取两瓶药剂并设置完成标记；原三瓶POTION保持。实际战斗叫声完整4000样本与草稿一致。截图见 `browser-scene-battle.png`、`browser-scene-reward.png`，41步记录见 `browser-scene-battle-trace.json`。此次未在浏览器测试用药、再次领奖或存读档；对应隔离运行证据仍见前文。

浏览器路线进一步覆盖实际园丁重访（挑战禁用、完成对话、奖励不重复）及 Start→背包→队伍使用药剂：HP42→45/45，药剂2→1，POTION仍3。新增 `browser-scene-return.png`、`browser-scene-tonic.png`、`browser-scene-healed.png`。菜单状态会显示在场景预览中；菜单打开时播放不再被“脚本已结束”提前停止。此路线仍不修改玩家存档或替代正式存读档验收。

## 当前29项整合包：补齐新物种背面

已加入[六层背面像素草稿](art-drafts/finch-back/README.md)，重新校验导出29项整合包及26项美术包。前文25/27/28项记录为历史阶段；当前不再使用原版鸟背面占位。

29项版本重新通过浏览器导入、实际草稿地图/菜单/声音、获胜、一次性奖励和用药完整路线；隔离正式保存/构建的章节路线与动画两项通过，`combined-runtime-check.json` / `combined-runtime-trace.json` 已更新为当前提案摘要。独立 `playthrough-back.json` 使用新鸟作为玩家队员，经过JSON存读档、正常园丁交互和任务菜单进入战斗；两项运行通过，背面实机截图见上述目录。原项目资产散列保持。

本轮未调用真实Codex或ImageGen；背面由明确像素坐标编排，保留Studio索引源和Aseprite工程。最终美术、音乐听感、历史存档全覆盖及整个编辑器目标仍未完成。

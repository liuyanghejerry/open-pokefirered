# 编辑器可编排图鉴证书

`proposal.json` 为开发者编写的共享工具方案，通过content.preview验证，未写入实际游戏内容。脚本以`specialvar VAR_RESULT, HasAllKantoMons`检查关都捕获完成度；满足条件后`special ShowDiploma`显示现有证书，玩家A/B关闭后继续。`HasAllMons`可查询全国完成度，证书标题沿用同一全国完成条件。完成度查询不修改图鉴或存档。

编辑器指令列表新增“查询场景状态”“等待场景服务结束”。当前草稿场景支持两种图鉴查询、ShowDiploma及waitstate；证书打开时不宣告脚本结束。原生设计师硬编码路径保持，未在本轮重新生成objects.json或宣称原生警告全部消除。

3项Rust测试通过：原生关都/全国证书，新草稿未完成不打开、完成显示关都/全国证书、关闭前不执行后续标记、B关闭后执行并解锁。完成图鉴由测试预设，未模拟捕获150/386只。初次测试暴露草稿白名单缺失，补齐；随后测试在场景构造已执行查询后才注入图鉴，加入明确10帧前置延迟再预设后通过。

不代表正式保存构建的自定义证书剧情或浏览器画面已验收。本轮无模型调用。

## 浏览器与保存构建后NPC交互

新增 `test_studio_diploma_browser.cjs`：从实际指令表单修改查询服务，WASM预览打开证书，验证diploma_open、等待/锁定/关闭后标记及解锁，编辑器存储保持，0正式保存/页面错误。截图发现正文压边后调整断行和行距，最终画面已检查；状态栏明确显示A/B关闭。

`visual-proposal.json` / `visual-playthrough.json`为开发者验收变体，无条件打开证书以检查服务，不作为完成图鉴才颁发的正式剧情。隔离保存并构建后，通过正常NPC对话打开/关闭，检查后续标记及JSON读档保留；source_assets_unchanged=true。报告见saved-runtime。该隔离构建发生在正文断行调整前，最终布局由随后浏览器和3项Rust回归验证。通用场景驱动新增只读diploma_open断言，idle排除证书占用。

```sh
python3 firered/tools/check_studio_proposal_runtime.py --proposal firered/examples/script-diploma/visual-proposal.json --scenario firered/examples/script-diploma/visual-playthrough.json --output /tmp/diploma-new
PLAYWRIGHT_MODULE=/tmp/firered-studio-browser/node_modules/playwright node firered/tools/test_studio_diploma_browser.cjs
```

无新模型调用，未读取或修改真实玩家存档。全国标题/完成条件已有Rust覆盖，本次浏览器只显示关都证书。

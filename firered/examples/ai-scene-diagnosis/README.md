# 真实 Codex 运行观测诊断验收

任务 `3089c80daff142269a7d5246bcc185c4` 使用编辑器实际捕获的 `scene_preview`，不是模拟模型响应。独立测试脚本在 `lockall` 和设置标记后等待6000帧；第60帧观测为锁定、剩余等待5940、未结束。它是刻意构造的验收场景，不是正式游戏剧情的已知缺陷。

Codex 返回仅修改该脚本的 `content.batch`，移除等待并插入 `releaseall`，保留原有标记。原始请求、任务结果、方案及共享校验提案均保存在此目录。

实际浏览器应用方案后重新运行WASM：锁定false、脚本结束true、原标记仍true；先转向再移动，玩家坐标从(128,128)变为(144,128)。`runtime.json` 与前后截图记录结果。正式保存请求被拦截，未改项目资产或玩家存档。

复验命令：

```sh
STUDIO_LIVE_CODEX=1 PLAYWRIGHT_MODULE=/tmp/firered-studio-browser/node_modules/playwright node firered/tools/test_studio_live_scene_diagnosis_browser.cjs
```

存在 `job-id.json` 时恢复同一任务，不重复调用模型。初版测试假设脚本直接结束会遗留锁，但引擎实际会清理，故改用多余等待；初次位移断言只按一次方向而停在转向，补入第二次方向输入后通过。

此证据覆盖一个当前观测的脚本诊断任务，不证明所有AI任务、过期观测诊断或全游戏编辑已经完成。

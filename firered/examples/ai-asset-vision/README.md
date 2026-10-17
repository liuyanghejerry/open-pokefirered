# 编辑器 Codex 素材视觉审阅

真实任务 `2effdda5818f4ae0a1fc4c281c40be85` 通过现有本地 Studio 服务完成，退出码0、共享提案校验通过。请求使用春泉背面像素稿的独立副本，将素材名称改成中性名称，要求只审阅当前图片、不产生修改。

`studio_assistant_visuals.prepare` 从当前未保存索引数据渲染选中帧，最近邻放大到512×512，并以棋盘格表示透明区。通过本机已核对的 `codex exec --image` 传入；[官方命令说明](https://learn.chatgpt.com/docs/developer-commands?surface=cli)记录图片附件选项。没有调用ImageGen。

- `request.json` / `asset.json`：实际输入与独立素材。
- `selected-asset.png`：按实际请求重新生成的附件，与任务记录中的SHA256一致。
- `job.json` / `proposal.json`：实际终态及原样模型输出；模型指出绿色鸟形、朝右、尖长头部突起与翅膀，并建议精修喙根；`operations=[]`。
- `browser-results.json` / `editor-review.png`：从任务历史恢复真实结果，显示提交时素材、帧号和尺寸，未发新模型请求、未保存素材，像素草稿保持。

附件目前针对像素编辑器当前选中的tile、metatile、prefab或精灵帧；不代表项目全部资产、其他动画帧、地图画布或运行场景已随任务附图。美术判断仍需用户复核，图像服务的网页连接配置仍是独立事项。

复现当前真实任务的浏览器恢复（无需再次调用模型）：

```sh
STUDIO_VISION_JOB_ID=2effdda5818f4ae0a1fc4c281c40be85 PLAYWRIGHT_MODULE=/tmp/firered-studio-browser/node_modules/playwright node firered/tools/test_studio_ai_asset_vision_browser.cjs
```

后续已接入[实际运行场景截图](../ai-scene-vision/README.md)；地图编辑画布和整组资产自动附图仍未覆盖。

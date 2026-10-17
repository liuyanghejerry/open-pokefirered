# 真实Codex通行属性提案

通过本地Studio assistant-start调用真实Codex，任务 `781c57d723f44ce993fca5f1b2f28888`。请求包含未保存26×26新地图及已有脚本。原始请求、任务回执、模型方案保留于本目录。模型返回map.attributes，仅将[2,2,3,3]四格碰撞设为3，保持高度与外观。

逐格核对全部676格，仅四格collision变化，原脚本完全相同。浏览器回放这份真实模型方案，重新走正式content-preview校验与应用界面，实际WASM方向输入后被阻挡；整组撤销和刷新后同样输入可前进一格。预览不改草稿存储，正式保存请求0、页面错误0。浏览器阶段拦截任务启动/查询以回放原始结果，没有再次调用模型。高度保持不变，排除了此前碰撞/高度同时修改的混合因素。

复现浏览器回放：

```sh
STUDIO_ATTRIBUTES_JOB_DIR=firered/examples/ai-map-attributes/real-codex PLAYWRIGHT_MODULE=/tmp/firered-studio-browser/node_modules/playwright node firered/tools/test_studio_map_attributes_browser.cjs
```

本轮真实模型调用1次，不包含正式保存构建、桥梁或冲浪验收。ImageGen本地服务仍未配置，不能视为全目标完成。

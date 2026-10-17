# AI地图属性草稿的实际行走验证

复现：

```sh
PLAYWRIGHT_MODULE=/tmp/firered-studio-browser/node_modules/playwright node firered/tools/test_studio_map_attributes_browser.cjs
```

固定AI方案通过真实content-preview服务与编辑器整组应用，修改新地图四格的碰撞和高度，再从脚本面板启动实际WASM场景。相同起点(1,2)、同样两次右向输入和100帧运行，应用后停在(1,2)，整组撤销并刷新后前进至(2,2)。预览前后编辑器存储相同，正式保存请求0、页面错误0。

本次没有模型调用。方案同时改变碰撞与高度，证明属性投影影响实际通行，但不单独归因某一种属性，也不覆盖桥梁或冲浪。截图为纯草地测试地图，不代表最终地图美术验收。

# 信纸素材编辑与 AI 验收

十二种信纸可在像素素材的“界面与开场素材”中选择，也可在原图素材库搜索“信纸”。复制为240×160的透明预制件层，精修、绑定完整组合、保存并构建后用于实际读信界面。解除绑定恢复原生图片，保留精修副本。

证据：

- `actual-ai/`：实际 Codex 生成36操作，十二份原图复制／指定调色板改色／绑定；方案原样保存在隔离项目，其他像素、层序和原项目资源不变。
- `runtime/`：同一真实模型方案编译为游戏；十二模板、两种性别、淡出0/8/16共72次全帧比较。正文、署名及珠子／梦幻信纸的宝可梦图标仍绘制，仅在原有窗口区域覆盖。PNG均为测试项目的真实渲染。
- `manual-ui/`：实际HTTP手工复制、改色、撤销重做、绑定、保存／刷新、保护层删除、解除／重新绑定；原项目资源未变。
- `catalog-ui/` 和 `catalog-backend.log`：全部原图预览／复制及搜索回归，目录当前168项，其中十二种信纸。
- `main-smoke.json`：本地8081只读复制和本机浏览器草稿绑定／解除，没有保存游戏资源。
- `native-regression.log`：14项原生邮件相关测试通过。
- `current-build/`：重新构建本地 WASM 后，编辑器内试玩键盘移动、刷新位置恢复、火红启动和FPS正常。构建来自 make debug，服务内的构建任务状态没有伪造。

复现真实 AI（消耗 Codex 额度）：

```bash
PYTHONPATH=firered/tools python3 firered/tools/check_studio_assistant_mail_art.py --output firered/examples/studio-mail-art/new-ai-run
PYTHONPATH=firered/tools python3 firered/tools/check_studio_mail_art_runtime.py --output firered/examples/studio-mail-art/new-runtime-run --plan firered/examples/studio-mail-art/new-ai-run/result.json
```

所有输出目录必须不存在。该项补齐信纸图片能力，不代表任意游戏机制或完整游戏制作已完成。

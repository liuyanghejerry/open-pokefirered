# 自定义宝可梦叫声验证

执行：`PYTHONPATH=firered/tools python3 firered/tools/check_studio_audio_runtime.py --output 新的输出目录`。

隔离复制数据和引擎后，通过真实内容工具导入立体声 PCM WAV，并同时绑定原生 PIKACHU 和新建 CUSTOM_CRY_RUNTIME。编译实际引擎，检查两个种族解析为同一导入音效 ID、采样率和 PCM，以及 cry 混音通路的左右声道与播放结束。测试确认源项目音频、地图音乐与种族关联资源未改变。

`editor-tests.log` 包含 20 项种族、资源及音频导入回归；其中叫声用例验证只读预览、非法资源拒绝、依赖顺序保存和晚期失败完整回滚。

浏览器编辑流程执行：`PLAYWRIGHT_MODULE=/path/to/playwright node firered/tools/test_studio_cries_browser.cjs`。临时项目中验证从原生宝可梦表单直接打开选择器、取消不改变绑定、过滤不适用音效、实际上传新 WAV 并选用、真实 WAV 试听结束、撤销与重做、刷新恢复草稿、保存及重开，并拒绝不存在的叫声。截图 `browser.png` 显示保存后的资源选择。

网页游戏端到端验证：`PLAYWRIGHT_MODULE=/path/to/playwright PYTHONPATH=firered/tools python3 firered/tools/check_studio_cry_web_runtime.py --output 新的输出目录`。

隔离项目通过实际 `audio.import` 和 `record.patch` 给 CHARIZARD 绑定已知伪随机立体声 PCM。构建真实 WASM，在画布获得焦点后按 Enter，触发标题状态机里的喷火龙叫声。浏览器 Web Audio 输出匹配 128/128 个采样特征，单声道分离分析支路也检测到输出；没有修改引擎播放逻辑或注入游戏函数。`web-title-cry.png` 是叫声触发后的标题动画帧；数值证据见 `web-pcm-evidence.json`，源项目资源未改变见 `web-runtime-report.json`。

该用例覆盖标题叫声的实际网页播放。战斗不同叫声模式由原生混音器测试覆盖，此浏览器用例不声称逐场景验收所有模式。通用网页游戏音频验证见 `../studio-web-audio/`。

# 地图生命周期绑定（进行中）

2026-10-14 新增共享 `map_settings.callbacks` 配置、六阶段引擎调度、事件预览依赖、地图属性表单和 AI schema。没有写正式游戏资源或玩家存档。

已验证：
- `test_studio_map_callbacks.MapCallbacks`：同批新建脚本/绑定、保存隔离、预览依赖、被引用脚本删除保护、无效结构/阶段/变量/比较值拒绝。
- 加上地图预览和离洞设置共13项 Python 测试通过。
- Rust `studio_map_callback_overrides_dispatch_and_disable`：四个立即阶段、两个条件阶段，实际脚本改变量和旗标；停用和未覆盖分离。此测试直接调用调度入口，不等同完整地图生命周期验收。
- 浏览器 `test_studio_map_callback_settings_browser.cjs`：表单配置进入脚本、停用载入、逐帧条件，加入草稿、刷新精确保留；0保存请求。截图 `settings.png` 已目视检查。草稿读写走统一存储接口，此小草稿可使用 localStorage，未宣称一定落在 IndexedDB。

待验证：WASM构建及预览初始化时机、真实 AI 生成方案、完整进出地图/读档/战斗返回、条件表首匹配和变量比较的实际场景、多阶段有等待指令的衔接。脚本/变量改名在不支持迁移时仍安全拒绝，尚未接入迁移。当前本地服务已重启加载后台，网页游戏WASM尚未重建。

## 后续实际链路验收

同日继续验证发现并修复两处问题：
1. `ScenePreview::new` 在进入地图之后才装入草稿脚本，新回调首次进图没有执行。现在先编译并装入草稿闭包；新增首次及重复进入断言由失败转为通过（initial-before/after.log）。
2. 浏览器链接器给外部脚本入口加命名空间，地图回调未同步映射。现在立即回调及条件行脚本均映射到实际链接入口；实际WASM验证见 `../ai-map-callbacks/`。

WASM已重建。扩大场景回归76项中75项通过；`native_lugia_draft_waits_for_intro_and_handles_player_loss` 的战败后script_lock断言失败，恢复本轮预览初始化顺序修改前也失败（lugia-baseline.log）。此失败尚未修复，不将该回归描述为全绿。

## 后续修正

洛奇亚失败已确定为测试在恢复后继续按A、重新与妈妈对话造成的误报。现在停止于恢复完成并验证实际走动；76项场景回归全通过，详见 `../scene-recovery-control/`。回调脚本及条件变量的重命名迁移已接入共享事务；保存后重命名、两侧变量、说明文本保留与引用保护测试通过，见 `../map-callback-migration/`。

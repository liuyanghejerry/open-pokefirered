# 本地网页试玩验证

已实际执行 `make -C firered/crates/firered-web debug`，日志和产物摘要随附；未部署远端。Playwright 使用独立浏览器上下文，不读取或改动用户浏览器的存档。

浏览器：从 Studio 打开城都试玩，方向键使角色由 (8,10) 移动到 (10,10)，刷新后保留坐标、朝向和昼夜；无 pageerror。目视检查 editor-play.png，试玩区域未被编辑器控件覆盖。火红标题显示正常，按 Enter 后进入 CONTROLS 教程（firered-after-start.png）。

构建完成通知在浏览器测试中模拟，仅用于验证成功后刷新 iframe；真正的 WASM 构建由前述 make 命令验证。构建脚本失败路径另由 test_web_build_atomic.py 验证：绑定生成失败、缺失文件和替换失败均保留／恢复旧试玩，成功则替换。未对整个游戏内容作完成声明。

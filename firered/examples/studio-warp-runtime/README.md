# Studio 双向出口实机验证

同一方案新建村庄和房间，在双方指定格绘制原生传送图块（元瓦片 169），追加互相指向的出口。真实引擎从村庄走上出口进入房间，再走上另一端出口返回村庄；最后经普通地图连接返回真新镇。

`report.json` 为隔离构建生成的报告，原项目资产哈希保持不变。`warped.png` 是抵达新房间后的实际引擎截图，已目视检查。测试使用 teleport 定位传送前的相邻格，跨地图传送使用走动输入；不会直接调用传送函数。

复现：

```sh
TMPDIR="$PWD/firered/target/studio-browser-tmp" PYTHONPATH=firered/tools \
  python3 firered/tools/check_studio_dialogue_runtime.py --connected-map \
  --output firered/target/studio-warps-check
```

输出目录必须不存在。后端 `test_new_maps_have_atomic_reciprocal_warps` 另外覆盖第二端失败回滚、旧编号保持、重复位置拒绝和同批新地图图块修改；`test_studio_map_scripts_browser.cjs` 覆盖表单预览、应用及双端保存。其他门/梯子/方向箭头的动画、碰撞与传送行为仍需按类型验证。

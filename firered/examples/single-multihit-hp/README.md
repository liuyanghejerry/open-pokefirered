# 单打连续攻击 HP 表现验收

浏览器通过 Studio 未保存项目草稿创建 TWIN KICK（DOUBLE_KICK 模板）、单打训练师及剧情，配置20级战舞郎，进入真实 WASM 战斗。目标卡比兽HP按220→209→198下降，两次动画各保持受击前HP，两个落点健康框像素不同，PP只扣一次。`hit-1.png` 与 `hit-2.png` 是实际画布截图，已目视检查；`browser-results.json` 为实测结果。回退0再回放到1350帧，状态和PNG完全一致。没有正式保存、localStorage改变或页面错误。

原生逐帧测试覆盖普通/自制动画、无专用动画回退、逐击回复、第一击破替身以及敌方攻击玩家；按动画播放/血条落点分别断言HP，敌方测试连续按A仍不能跳过。402项战斗回归通过、2项既有忽略；追加无动画回退和敌方专项各通过。49项真实场景回归、12项助手/指南回归通过。没有新模型请求；这是实际引擎与编辑器测试，不是AI生成内容的验收。

```sh
cargo test --manifest-path firered/Cargo.toml -p firered-app --lib --no-default-features --features audio single_multihit_hp_timeline -- --nocapture
cargo test --manifest-path firered/Cargo.toml -p firered-app --lib --no-default-features --features audio single_enemy_multihit_hp_timeline -- --nocapture
PLAYWRIGHT_MODULE=/tmp/firered-studio-browser/node_modules/playwright node firered/tools/test_studio_single_hp_browser.cjs
```

Step::StrikeHp/HealHp仅控制表现，不重写Mon或存档。`hp_display`是只读实际场景观测，区分已结算HP和当前显示HP。完整濒死/换人视觉、攻击者反伤、连击次数消息及原版所有时序仍需继续，single_battle_complete保持false。

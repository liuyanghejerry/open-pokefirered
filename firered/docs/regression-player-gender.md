# 存档性别对应战斗背面与背包

普通单打的训练家背面原先固定选择 red，背包也固定用男版。现在 Game 从存档恢复的 player_female 传入野生、游荡、训练家、训练家之塔及双打的战斗上下文；普通单打按此字段选择 red/leaf，场地、单打和双打背包共用性别选择。玩家名字即使是 RED 也不影响性别。老人教学仍使用老人背面及男版背包。

原作依据：src/battle_controller_player.c 的 playerGender 背面选择；src/data/trainer_graphics/back_pic_anims.h 中 Red/Leaf 共用帧时长；src/item_menu.c case2/3 按女性覆盖背景 bank0，按教学/性别选择背包图，两者共用背包精灵调色板。转换器从原始 bag_female.png 的 frame2 和 bag.pal 提取图像，背景使用原始 female override。之前的男版两个产物与旧转换器生成结果逐字节相同。没有声称整屏 ARM 调色板对照已完成。

两项专项测试验证：男女存档恢复后进入野生、训练家单打及双打均保留性别；实际 draw 的 red/leaf 静止背面以及男女背包的每个不透明素材像素符合来源，老人教学强制男版背包。第一轮测试暴露训练家单打单独设置上下文，未经过 stamp_battle_loss_context；补齐后两项通过。当前像素断言覆盖背面 frame0；投球动作共用既有帧选择，未独立逐帧对照所有投球画面。

Linux 原生验证使用 v57 私有存档副本，设置女性且保留名字 RED，通过真实 Route1 草丛触发野生战斗，查看 female-wild-intro.png 和 female-battle-bag.png，确认 Leaf 背面和女性背包实际显示。原存档 SHA256 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120 保持不变。当前二进制 SHA256 ba540c513b88e21576e8fb509fb221c84b629183b72f7f85308832e35e691dcd。

最终全量 2668 passed; 0 failed; 11 ignored，205.64s，监督终态 exit0 且源码哈希一致；Linux 构建9.89s、网页 wasm32 编译检查22.11s通过。

验证终态见 assets/recreation-player-gender/acceptance.json、test-job.json/test-terminal.json、focused-final.log、build-linux.log、check-web.log、native/result.json。代码差异及素材生成证据分别在 source.diff 和 asset-check.json。

双打本身尚未实现完整玩家背面入场流程，本轮只接通其背包性别。完整复刻、剧情/活动及所有平台验收继续推进。本轮未提交、合并、部署，未修改原存档。

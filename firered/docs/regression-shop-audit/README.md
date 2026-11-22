# 商店交易与场地菜单

| 游戏操作 | 已验证的行为 |
| --- | --- |
| BUY | 商品、数量、余额及背包空间共同决定能否购买。买成后打印收据，结束时扣款并写入背包，下一次 VBlank 发布金额。退出列表后回到店员询问。 |
| SELL | 不可出售的道具和 HM 保留在列表。取消数量或确认后物品与金钱不变。确认后等收据打印结束，再移除物品、加钱并播放商店音效。钱包上限为 999999。 |
| 背包及容器 | 普通 START 背包、道具出售、队伍 GIVE 和电脑存储各有相应入口，复用原生口袋导航。普通 TM CASE 和树果袋已有场地调用及返回处理。 |
| 退出商店 | 交易记录在退出买卖会话时写入 Quest Log，返回陆上场地后可继续交谈、移动和保存。 |

[商店场地回归](../../crates/firered-app/src/game/shop_field/tests.rs) · [普通背包入口](../../crates/firered-app/src/party_bag_field.rs) · [TM CASE](../../crates/firered-app/src/party_bag_field_tm.rs) · [树果袋回归](../../crates/firered-app/src/game/tests/berry_pouch_use_original.rs)

普通购买和出售已经过 Linux、Web 实玩。仍需逐帧对照的买卖切页、图标和箭头、调色板及恢复输入列在[场地回归待办](../RECREATION_TEST_TODO.md)。

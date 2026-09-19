# M813 — 清掉 `use_bag_item_on_mon` 里那几条"只剩测试在走"的老分支

## 缺口

M811 把这几个秘传技的**场地规则**搬到了队伍页那条路上（`field_move_from_party`），
但 `use_bag_item_on_mon` 里还留着早期的端口实现：FLASH / TELEPORT / DIG /
SWEET SCENT 各一段。它们在生产里已经走不到（那个函数是**背包道具**用的，调用方
只会拿道具名进来），"在跑"的只有按它们自己的写法写的单测——两套规则并存，早晚漂。

## 做了什么

- 删掉四段老分支：
  - SWEET SCENT（原来返回 "Nothing appeared..."，现在队伍页那条路把它放进 notice）；
  - TELEPORT（原来自己就直接 `enter_map`，没有问句）；
  - FLASH（原来的拒绝语是端口自己写的 "Can't use that here!" / "It's already lit in
    here!"，原作的句子是 `gText_CantUseHere` / `gText_InUseAlready_PM`）；
  - DIG：这一条与 **ESCAPE ROPE 道具**共用一个分支，只把 `|| name == "DIG"` 那半
    摘掉（道具那半照旧：`FieldUseFunc_EscapeRope` → 脱出点）。
- 三只被取代的单测删掉（`teleport_returns_to_heal_point`、
  `sweet_scent_forces_encounter`、`flash_lights_rock_tunnel`），但把其中**还有价值
  的断言搬进**了 M811 的那条用例：
  - "出洞清旗标、再进洞又是黑的"（overworld.c:803）→ FLASH 段；
  - "没有遭遇表的室内 → Nothing appeared..."、以及掷中时把物种记进 `dex_seen`
    → SWEET SCENT 段。
- 两只还在用老入口的单测改成走队伍页：`oaks_aides_hand_over_dex_rewards` 里
  "HM05 的招式点亮岩山隧道"那句、`cave_darkness_draws_mask` 的点灯，都改成
  `field_move_from_party("FLASH", 0)`（并按原作补上 `FLAG_BADGE01_GET` 这道徽章门）。

## 测试

- `cargo test -p firered-app --lib`：**1226 passed / 0 failed / 5 ignored**
  （1229 − 3 只被取代的单测）。
- 变的是"规则入口"，行为断言没有减少：FLASH 的两条拒绝语、出洞清旗标、SWEET SCENT
  的失败台词与掷中记录，现在都挂在队伍页那条用例上。

## 电池

| 套件 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1226 passed / 0 failed / 5 ignored** |
| `cargo test -p firered-data --lib` | **307 passed** |
| `scripts/content_regression.py` | **35/35** |
| `scripts/playthrough_frlg.py` | **13/13**（472.4 s，439 场战斗 / 12 次全灭重来） |
| `scripts/verify_script_coverage.py` | 0 problems；`--calibrate` 4/4 |

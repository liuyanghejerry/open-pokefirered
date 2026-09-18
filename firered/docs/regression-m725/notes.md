# M725 — 华蓝 4 号那位树果人交还语料（Wonder News 的"没有"分支）

华蓝 4 号的 NPC 走 `specialvar REWARD_TYPE, WonderNews_GetRewardInfo`，卡在这一个
special 上。Wonder News 是 **Wireless / Mystery Gift** 那一套（用 e-Reader 卡
或无线接收的新闻，按"收/发"给树果奖励）；端口的世界没有 Mystery Gift，也就没有
已保存的 Wonder News。

## 一、原作是什么

`src/wonder_news.c:68-100`：

```c
u16 WonderNews_GetRewardInfo(void)
{
    if (!IsMysteryGiftEnabled() || !ValidateSavedWonderNews())
        return NEWS_REWARD_NONE;          // ← 端口的世界永远走这一支
    ...
}
```

`NEWS_REWARD_*`（include/constants/mystery_gift.h:47-53）0-6 五种"收/发"档 +
`NONE`/`AT_MAX`。脚本按 `VAR_0x8004`（`REWARD_TYPE`）分支，`NONE` 落到
`…_NoNews`：

```
msgbox CeruleanCity_House4_Text_NothingEntertaining   @ "Sigh… Too much time, too little to do…"
release / end
```

## 二、这一轮做了什么

1. `specialvar WonderNews_GetRewardInfo` 落成 `NEWS_REWARD_NONE` —— 不是"空实现
   凑合"，而是照原作第一道闸门（没有 Mystery Gift → NONE）的**真实答案**；注释里
   写明这一点与端口的世界前提。
2. `token_value` 补上 `NEWS_REWARD_*` 七个常量（原来只有 `NONE = 0` 靠"未知标识符
   读成 0"侥幸对上）。
3. 抽取器 `SPECIALS` 加 `WonderNews_GetRewardInfo` → 对象脚本 1222 → **1223
   runnable**，那位树果人整段走语料。

## 三、测试

- 新增 `wonder_news_berry_man_answers_none`：面对他按 A → 得到 "Is nothing
  entertaining…" 那句、`VAR_0x0004`（`REWARD_TYPE`）是 `NEWS_REWARD_NONE`、
  脚本正常收场；
- special 审计表补上这个名字。

## 四、电池

- `cargo test -p firered-app --lib`：**1174 通过**、0 失败、5 ignored。
- `cargo test -p firered-data --lib`：**291 通过**。
- content regression：**23/23**。
- playthrough：**11/11 pass**，469 战、8 次白屏
  （`/tmp/pt-m725/first-clear-progress.json`）。
- `extract_object_scripts.py --check` 一致。

## 五、还没做的（下一轮候选）

- 华蓝 5 号的果粉商人：他需要 `LISTMENU_BERRY_POWDER`（12 个兑换项 + EXIT）与
  `DisplayBerryPowderVendorMenu`/`PrintPlayerBerryPowderAmount`/
  `Script_HasEnoughBerryPowder`/`Script_TakeBerryPowder` 一整套；果粉来自
  Berry Crush（也是无线），端口没有 —— 所以"0 果粉"是它的真实状态，但菜单与
  兑换判定要照原作搭出来（这一轮**没有**把它们加进白名单：假阳性比缺席更糟）；
- 训练家战开场过渡（表已选段，本体还没画）；
- 双打的 `trainerslidein` 训练家立绘。

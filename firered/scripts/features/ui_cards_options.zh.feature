功能: 图鉴、宝可梦摘要、训练家卡、设置与友好商店问卷（Pokédex, Summary, Trainer Card, Options & Questionnaire）验收
  校验火红 BPRE v1.0 关都/全国图鉴目录、摘要页招式与PP提升同步换位、训练家卡0至4星晋升、SHIFT/SET实战生效及神秘礼物口令。

  场景: 宝可梦摘要页交换招式槽位时同步交换当前PP与PP提升次数且锁定宝可梦蛋翻页
    假如 构造一份自定义存档
    而且 存档队伍加入 50 级 CHARIZARD 携带招式 FLAMETHROWER,SLASH 招式PP提升为 3,0
    而且 存档队伍加入 5 级 TOGEPI 作为剩余 10 周期的蛋
    而且 存档起始位置在 PalletTown 的 (6,8)
    当 从该存档启动游戏
    而且 玩家打开摘要页先确认蛋无法翻到技能页再将 CHARIZARD 第 0 槽与第 1 槽招式互换
    那么 CHARIZARD 招式变为 SLASH,FLAMETHROWER 且PP提升同步变为 0,3

  场景: 设置菜单切换战斗风格为SET后击败训练家首宠不再弹出换人询问并支持存档冷重启持久化
    假如 构造一份自定义存档
    而且 存档队伍加入 70 级 ZAPDOS 携带招式 THUNDERBOLT
    而且 存档队伍加入 50 级 LAPRAS 携带招式 SURF
    而且 存档起始位置在 Route3 的 (14,10)
    当 从该存档启动游戏
    而且 玩家在设置菜单将战斗风格改为 SET 文字速度改为 FAST 保存重启后击败训练家全部宝可梦
    那么 战斗全程未弹出 SHIFT 换人询问且冷重启后文字速度保持 FAST

  场景: 尼比市友好商店调查问卷输入神秘礼物口令解锁神秘礼物标志
    假如 构造一份自定义存档
    而且 存档队伍加入 25 级 PIKACHU
    而且 存档起始位置在 PewterCity_Mart 的 (3,4)
    当 从该存档启动游戏
    而且 玩家在友好商店柜台填写调查问卷依次尝试任意词组与 LINK TOGETHER WITH ALL 口令
    那么 任意词组未解锁标志而正确口令成功设置 FLAG_SYS_MYSTERY_GIFT_ENABLED

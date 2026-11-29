功能: 火红专属大地图系统（VS Seeker / Fame Checker / Teachy TV / Quest Log）验收
  校验火红 BPRE v1.0 对战搜寻器充电与重战升级、名声搜寻器线索与完结语、教学电视零状态污染、寻宝器脚下挖掘及前回提要回放。

  场景: 对战搜寻器在室内拒用且满100步充电后可触发二周目高等级重战
    假如 构造一份自定义存档
    而且 存档设置剧情标记 FLAG_GOT_VS_SEEKER
    而且 存档设置剧情标记 FLAG_SYS_GAME_CLEAR
    而且 存档标记已击败训练家 YOUNGSTER_BEN
    而且 存档队伍加入 80 级 ZAPDOS 携带招式 THUNDERBOLT,DRILL_PECK
    而且 存档背包持有 1 个 VS_SEEKER
    而且 存档起始位置在 PewterCity_Mart 的 (4,5)
    当 从该存档启动游戏
    而且 玩家先在室内尝试使用 VS_SEEKER 被拒再前往 Route3 蓄电触发阿奔重战并获胜
    那么 重战对手等级已升至二周目档位且玩家成功返回大地图

  场景: 教学电视携带招式机盒解锁全部6集节目且播放后不污染真实队伍与背包
    假如 构造一份自定义存档
    而且 存档队伍加入 25 级 PIKACHU 携带招式 THUNDERBOLT
    而且 存档背包持有 1 个 BICYCLE
    而且 存档起始位置在 PalletTown 的 (6,8)
    当 从该存档启动游戏
    而且 玩家将 BICYCLE 注册到 SELECT 后打开 TEACHY_TV 观看教学并按B退出
    那么 真实队伍、背包与 SELECT 注册道具均与观看前完全一致

  场景: 寻宝器站在卡比兽原位脚下直接挖出吃剩的东西并在再次探测时提示无反应
    假如 构造一份自定义存档
    而且 存档设置剧情标记 FLAG_HIDE_ROUTE_12_SNORLAX
    而且 存档队伍加入 30 级 PIKACHU
    而且 存档背包持有 1 个 ITEMFINDER
    而且 存档起始位置在 Route12 的 (14,70)
    当 从该存档启动游戏
    而且 玩家站在原地使用 ITEMFINDER 挖出脚下埋藏道具并再次使用 ITEMFINDER
    那么 背包中 LEFTOVERS 数量为 1 且第二次探测提示无反应

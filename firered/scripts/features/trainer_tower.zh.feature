功能: 七之岛训练家之塔（Trainer Tower）四赛制与屋顶奖品验收
  校验火红 BPRE v1.0 七之岛训练家之塔动态等级缩放、零经验零奖金、战败不黑屏扣钱退回大厅，以及屋顶社长奖品与背包满延后发放。

  场景: 训练家之塔单打一层按队伍最高非蛋等级动态缩放且获胜不给经验与金币
    假如 构造一份自定义存档
    而且 存档持有 50000 金币
    而且 存档队伍加入 80 级 MEWTWO 携带招式 PSYCHIC,ICE_BEAM,THUNDERBOLT,BRICK_BREAK
    而且 存档队伍加入 80 级 ZAPDOS 携带招式 THUNDERBOLT,DRILL_PECK
    而且 存档队伍加入 5 级 TOGEPI 作为剩余 10 周期的蛋
    而且 存档起始位置在 TrainerTower_Lobby 的 (9,8)
    当 从该存档启动游戏
    而且 玩家在训练家之塔报名 SINGLE 赛制并登上 1F 击败首层训练家
    那么 塔内通关层数变为 1 且队伍经验与玩家金币保持 50000 不变

  场景: 训练家之塔战斗落败不扣金币不计入全灭并自动回满HP送回大厅服务台
    假如 构造一份自定义存档
    而且 存档持有 50000 金币
    而且 存档队伍加入 5 级 MAGIKARP 携带招式 SPLASH,TACKLE
    而且 存档起始位置在 TrainerTower_Lobby 的 (9,8)
    当 从该存档启动游戏
    而且 玩家在训练家之塔报名 SINGLE 赛制并在 1F 对战中落败退场
    那么 玩家回到 TrainerTower_Lobby 且金币仍为 50000 全灭计数为 0

  场景: 训练家之塔屋顶通关领取升级数据奖品且乘电梯返回大厅
    假如 构造一份自定义存档
    而且 存档队伍加入 80 级 MEWTWO 携带招式 PSYCHIC
    而且 存档起始位置在 TrainerTower_Roof 的 (9,8)
    当 从已完成8层SINGLE挑战的存档启动并与屋顶社长对话领奖后乘电梯回B1F
    那么 背包中 UP_GRADE 数量为 1 且玩家抵达 TrainerTower_Lobby
